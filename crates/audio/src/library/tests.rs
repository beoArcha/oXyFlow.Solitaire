use std::error::Error;

use super::*;
use crate::Rule;
use crate::test_support::{RATE, TestBundle, kit_toml, load_bundle, note_midi, settings_with};

const fn assert_copy<T: Copy>() {}

#[test]
fn mix_tag_sound_key_and_rule_are_copy() {
    assert_copy::<Mix>();
    assert_copy::<Tag>();
    assert_copy::<SoundKey>();
    assert_copy::<Rule>();
}

#[test]
fn loads_valid_bundle_with_styles_and_automatic_kind_tags() {
    let bundle = TestBundle::new();
    let lib = load_bundle(&bundle);

    assert_eq!(lib.sample_rate(), RATE);
    assert_eq!(
        lib.styles(),
        &[
            StyleInfo {
                id: "default".to_owned(),
                name: "Default".to_owned(),
            },
            StyleInfo {
                id: "retro".to_owned(),
                name: "Retro".to_owned(),
            },
        ]
    );
    assert!(lib.kit("default").is_some());
    assert!(lib.kit("retro").is_some());
    assert!(lib.kit("unknown").is_none());

    for tag in [
        "music",
        "win",
        "effect",
        "in-game",
        "main-menu",
        "jazz",
        "calm",
        "pop",
        "drums",
        "board",
        "interface",
        "move",
        "notice",
    ] {
        assert!(lib.tag(tag).is_some(), "missing tag {tag}");
    }
    assert!(lib.tag("unknown-tag").is_none());
    let key = lib.sound("card_pick").expect("card_pick exists");
    assert_eq!(lib.title(key), Some("Card Pick"));
}

#[test]
fn missing_or_blank_style_name_falls_back_to_id() {
    let unnamed = kit_toml(None, "", false);
    let styles = [StyleAsset {
        id: "custom",
        toml: &unnamed,
    }];
    let assets = Assets {
        manifest: "version = 1\n",
        styles: &styles,
        files: &[],
    };
    let lib = Library::load(&assets, RATE).expect("unnamed style loads");
    assert_eq!(
        lib.styles(),
        &[StyleInfo {
            id: "custom".to_owned(),
            name: "custom".to_owned(),
        }]
    );
}

#[test]
fn tag_rules_and_levels_combine_across_automatic_and_explicit_tags() {
    let bundle = TestBundle::new();
    let lib = load_bundle(&bundle);

    let default_mix = lib.mix(&Settings::default());
    let jazz_entry = lib.shared_entry(lib.sound("jazz_1").unwrap()).unwrap();
    let pick_entry = lib
        .effect_entry(lib.sound("card_pick").unwrap(), 0)
        .unwrap();
    let select_entry = lib
        .effect_entry(lib.sound("menu_select").unwrap(), 0)
        .unwrap();
    let win_entry = lib.shared_entry(lib.sound("drum_roll_1").unwrap()).unwrap();

    assert!(default_mix.is_on(jazz_entry));
    assert_eq!(default_mix.gain(jazz_entry), 1.0);
    assert!(default_mix.is_on(pick_entry));
    assert_eq!(default_mix.gain(pick_entry), 1.0);

    let ruled = settings_with(
        "retro",
        80,
        false,
        &[
            ("music", true, 50),
            ("jazz", true, 50),
            ("calm", false, 100),
            ("board", true, 60),
            ("move", true, 50),
            ("interface", false, 100),
            ("win", true, 255),
        ],
    );
    let mix = lib.mix(&ruled);
    assert_eq!(mix.style(), Some(1));
    assert!(!mix.fades_on_win());
    assert!((mix.master() - 0.8).abs() < 1e-6);

    assert!(mix.is_on(jazz_entry));
    assert!((mix.gain(jazz_entry) - 0.25).abs() < 1e-6);

    let calm_entry = lib.shared_entry(lib.sound("calm_1").unwrap()).unwrap();
    assert!(!mix.is_on(calm_entry));
    assert_eq!(mix.gain(calm_entry), 0.0);

    assert!(mix.is_on(pick_entry));
    assert!((mix.gain(pick_entry) - 0.30).abs() < 1e-6);

    assert!(!mix.is_on(select_entry));
    assert_eq!(mix.gain(select_entry), 0.0);

    assert!(mix.is_on(win_entry));
    assert!((mix.gain(win_entry) - 1.0).abs() < 1e-6);
}

#[test]
fn unknown_style_in_settings_produces_none_style_in_mix() {
    let bundle = TestBundle::new();
    let lib = load_bundle(&bundle);
    let mix = lib.mix(&settings_with("missing", 100, true, &[]));
    assert_eq!(mix.style(), None);
}

#[test]
fn broken_or_missing_assets_return_library_error_with_sources() {
    let bundle = TestBundle::new();
    let styles = bundle.styles();
    let files = bundle.files();

    let zero_rate = Library::load(
        &Assets {
            manifest: "version = 1\n",
            styles: &styles,
            files: &files,
        },
        0,
    );
    assert!(matches!(zero_rate, Err(LibraryError::ZeroSampleRate)));

    let no_styles = Library::load(
        &Assets {
            manifest: "version = 1\n",
            styles: &[],
            files: &files,
        },
        RATE,
    );
    assert!(matches!(no_styles, Err(LibraryError::NoStyles)));

    let bad_toml = Library::load(
        &Assets {
            manifest: "version = [",
            styles: &styles,
            files: &files,
        },
        RATE,
    )
    .unwrap_err();
    assert!(matches!(bad_toml, LibraryError::ManifestParse(_)));
    assert!(bad_toml.source().is_some());

    let bad_version = Library::load(
        &Assets {
            manifest: "version = 2\n",
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        bad_version,
        Err(LibraryError::UnsupportedVersion { version: 2 })
    ));

    let bad_style = [StyleAsset {
        id: "broken",
        toml: "[role.lead]\n",
    }];
    let style_err = Library::load(
        &Assets {
            manifest: "version = 1\n",
            styles: &bad_style,
            files: &files,
        },
        RATE,
    )
    .unwrap_err();
    assert!(matches!(style_err, LibraryError::StyleParse { .. }));
    assert!(style_err.source().is_some());

    let missing_file = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"a\"\nkind = \"music\"\ntitle = \"A\"\n",
                "tags = [\"in-game\", \"jazz\"]\nfile = \"music/missing.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(
        missing_file,
        Err(LibraryError::MissingFile { ref id, .. }) if id == "a"
    ));

    let bad_midi_files = [FileAsset {
        path: "music/bad.mid",
        bytes: b"not a midi file",
    }];
    let midi_err = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"a\"\nkind = \"music\"\ntitle = \"A\"\n",
                "tags = [\"in-game\", \"jazz\"]\nfile = \"music/bad.mid\"\n",
            ),
            styles: &styles,
            files: &bad_midi_files,
        },
        RATE,
    )
    .unwrap_err();
    assert!(matches!(midi_err, LibraryError::Midi { .. }));
    assert!(midi_err.source().is_some());

    let unsafe_path = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"a\"\nkind = \"music\"\ntitle = \"A\"\n",
                "tags = [\"in-game\", \"jazz\"]\nfile = \"../a.mid\"\n",
            ),
            styles: &styles,
            files: &files,
        },
        RATE,
    );
    assert!(matches!(unsafe_path, Err(LibraryError::InvalidFile { .. })));

    let dummy_mid = note_midi(60, 240);
    let dummy_files = [FileAsset {
        path: "a.mid",
        bytes: &dummy_mid,
    }];
    let effect_no_style = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"a\"\nkind = \"effect\"\ntitle = \"A\"\n",
                "tags = [\"board\"]\nfile = \"a.mid\"\n",
            ),
            styles: &styles,
            files: &dummy_files,
        },
        RATE,
    );
    assert!(matches!(
        effect_no_style,
        Err(LibraryError::MissingEffectStyle { .. })
    ));

    let music_with_style = Library::load(
        &Assets {
            manifest: concat!(
                "version = 1\n",
                "[[sound]]\nid = \"a\"\nstyle = \"default\"\nkind = \"music\"\ntitle = \"A\"\n",
                "tags = [\"in-game\"]\nfile = \"a.mid\"\n",
            ),
            styles: &styles,
            files: &dummy_files,
        },
        RATE,
    );
    assert!(matches!(
        music_with_style,
        Err(LibraryError::UnexpectedStyle { .. })
    ));
}
