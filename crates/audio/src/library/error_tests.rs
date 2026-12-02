use super::*;
use crate::test_support::{RATE, TestBundle, note_midi};

#[test]
fn rejects_duplicate_and_conflicting_entries_and_missing_version() {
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

    let missing_ver = Library::load(
        &Assets {
            manifest: "",
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(missing_ver, Err(LibraryError::MissingVersion)));

    let empty_style = Library::load(
        &Assets {
            manifest: "version = 1\n",
            styles: &[StyleAsset {
                id: " ",
                toml: &bundle.default_style,
            }],
            files: &files,
        },
        RATE,
    );
    assert!(matches!(empty_style, Err(LibraryError::EmptyStyleId)));

    let dup_style = Library::load(
        &Assets {
            manifest: "version = 1\n",
            styles: &[
                StyleAsset {
                    id: "default",
                    toml: &bundle.default_style,
                },
                StyleAsset {
                    id: "default",
                    toml: &bundle.default_style,
                },
            ],
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        dup_style,
        Err(LibraryError::DuplicateStyle { .. })
    ));

    let empty_id = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \" \"\nkind = \"music\"\ntitle = \"A\"\n",
                "tags = [\"in-game\"]\nfile = \"a.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        empty_id,
        Err(LibraryError::EmptySoundId { index: 0 })
    ));

    let unknown_kind = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"x\"\nkind = \"voice\"\ntitle = \"X\"\n",
                "tags = [\"in-game\"]\nfile = \"a.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        unknown_kind,
        Err(LibraryError::UnknownKind { .. })
    ));

    let unknown_effect_style = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"x\"\nstyle = \"nope\"\nkind = \"effect\"\ntitle = \"X\"\n",
                "tags = [\"board\"]\nfile = \"a.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        unknown_effect_style,
        Err(LibraryError::UnknownEffectStyle { .. })
    ));

    let dup_sound = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X\"\n",
                "tags = [\"drums\"]\nfile = \"a.mid\"\n",
                "[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X2\"\n",
                "tags = [\"drums\"]\nfile = \"b.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        dup_sound,
        Err(LibraryError::DuplicateSound { .. })
    ));

    let dup_effect = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"X\"\n",
                "tags = [\"board\"]\nfile = \"a.mid\"\n",
                "[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"X2\"\n",
                "tags = [\"board\"]\nfile = \"b.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        dup_effect,
        Err(LibraryError::DuplicateEffect { .. })
    ));

    let conflicting_kind = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X\"\n",
                "tags = [\"drums\"]\nfile = \"a.mid\"\n",
                "[[sound]]\nid = \"x\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"X2\"\n",
                "tags = [\"board\"]\nfile = \"b.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        conflicting_kind,
        Err(LibraryError::ConflictingKind { .. })
    ));

    let empty_tag = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"x\"\nkind = \"win\"\ntitle = \"X\"\n",
                "tags = [\"\"]\nfile = \"a.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(empty_tag, Err(LibraryError::EmptyTag { .. })));
}
