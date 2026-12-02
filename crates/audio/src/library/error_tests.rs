use std::error::Error;

use super::*;
use crate::test_support::{RATE, TestBundle, load_with_manifest, note_midi};

#[test]
fn broken_or_missing_assets_return_library_error_with_sources() {
    let bundle = TestBundle::new();
    let styles = bundle.styles();
    let files = bundle.files();

    let load = |manifest: &str, rate: u32| load_with_manifest(manifest, &styles, &files, rate);

    assert!(matches!(
        load("version = 1\n", 0),
        Err(LibraryError::ZeroSampleRate)
    ));
    assert!(matches!(
        load_with_manifest("version = 1\n", &[], &files, RATE),
        Err(LibraryError::NoStyles)
    ));

    let bad_toml = load("version = [", RATE).unwrap_err();
    assert!(matches!(bad_toml, LibraryError::ManifestParse(_)));
    assert!(bad_toml.source().is_some());

    assert!(matches!(load("", RATE), Err(LibraryError::MissingVersion)));
    assert!(matches!(
        load("version = 2\n", RATE),
        Err(LibraryError::UnsupportedVersion { version: 2 })
    ));

    let bad_style = [StyleAsset {
        id: "broken",
        toml: "[role.lead]\n",
    }];
    let style_err = load_with_manifest("version = 1\n", &bad_style, &files, RATE).unwrap_err();
    assert!(matches!(style_err, LibraryError::StyleParse { .. }));
    assert!(style_err.source().is_some());

    let missing = load(
        "version = 1\n[[sound]]\nid = \"a\"\nkind = \"music\"\ntitle = \"A\"\ntags = [\"in-game\"]\nfile = \"../missing.mid\"\n",
        RATE,
    );
    assert!(matches!(
        missing,
        Err(LibraryError::MissingFile { ref id, .. }) if id == "a"
    ));

    let bad_midi_files = [FileAsset {
        path: "music/bad.mid",
        bytes: b"not a midi file",
    }];
    let midi_err = load_with_manifest(
        "version = 1\n[[sound]]\nid = \"a\"\nkind = \"music\"\ntitle = \"A\"\ntags = [\"in-game\"]\nfile = \"music/bad.mid\"\n",
        &styles,
        &bad_midi_files,
        RATE,
    )
    .unwrap_err();
    assert!(matches!(midi_err, LibraryError::Midi { .. }));
    assert!(midi_err.source().is_some());
}

#[test]
fn rejects_duplicate_and_conflicting_entries() {
    let bundle = TestBundle::new();
    let styles = bundle.styles();
    let mid = note_midi(60, 240);
    let files = [
        FileAsset {
            path: "a.mid",
            bytes: &mid,
        },
        FileAsset {
            path: "b.mid",
            bytes: &mid,
        },
    ];
    let load = |manifest: &str| load_with_manifest(manifest, &styles, &files, RATE);

    assert!(matches!(
        load_with_manifest(
            "version = 1\n",
            &[StyleAsset {
                id: " ",
                toml: &bundle.default_style,
            }],
            &files,
            RATE,
        ),
        Err(LibraryError::EmptyStyleId)
    ));
    assert!(matches!(
        load_with_manifest(
            "version = 1\n",
            &[
                StyleAsset {
                    id: "default",
                    toml: &bundle.default_style,
                },
                StyleAsset {
                    id: "default",
                    toml: &bundle.default_style,
                },
            ],
            &files,
            RATE,
        ),
        Err(LibraryError::DuplicateStyle { .. })
    ));

    type ErrorCase = (&'static str, fn(&LibraryError) -> bool);
    let cases: [ErrorCase; 8] = [
        (
            "version = 1\n[[sound]]\nid = \" \"\nkind = \"music\"\ntitle = \"A\"\ntags = [\"in-game\"]\nfile = \"a.mid\"\n",
            |e| matches!(e, LibraryError::EmptySoundId { index: 0 }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nkind = \"voice\"\ntitle = \"X\"\ntags = [\"in-game\"]\nfile = \"a.mid\"\n",
            |e| matches!(e, LibraryError::UnknownKind { .. }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nkind = \"effect\"\ntitle = \"X\"\ntags = [\"board\"]\nfile = \"a.mid\"\n",
            |e| matches!(e, LibraryError::MissingEffectStyle { .. }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"music\"\ntitle = \"X\"\ntags = [\"in-game\"]\nfile = \"a.mid\"\n",
            |e| matches!(e, LibraryError::UnexpectedStyle { .. }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nstyle = \"nope\"\nkind = \"effect\"\ntitle = \"X\"\ntags = [\"board\"]\nfile = \"a.mid\"\n",
            |e| matches!(e, LibraryError::UnknownEffectStyle { .. }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X\"\ntags = [\"drums\"]\nfile = \"a.mid\"\n[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X2\"\ntags = [\"drums\"]\nfile = \"b.mid\"\n",
            |e| matches!(e, LibraryError::DuplicateSound { .. }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"X\"\ntags = [\"board\"]\nfile = \"a.mid\"\n[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"X2\"\ntags = [\"board\"]\nfile = \"b.mid\"\n",
            |e| matches!(e, LibraryError::DuplicateEffect { .. }),
        ),
        (
            "version = 1\n[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X\"\ntags = [\"drums\"]\nfile = \"a.mid\"\n[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"X2\"\ntags = [\"board\"]\nfile = \"b.mid\"\n",
            |e| matches!(e, LibraryError::ConflictingKind { .. }),
        ),
    ];
    for (manifest, check) in cases {
        let err = load(manifest).unwrap_err();
        assert!(check(&err), "unexpected error for {manifest}: {err:?}");
    }
    assert!(matches!(
        load(
            "version = 1\n[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X\"\ntags = [\"\"]\nfile = \"a.mid\"\n"
        ),
        Err(LibraryError::EmptyTag { .. })
    ));
}
