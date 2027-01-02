use super::*;
use crate::Rule;
use crate::test_support::{
    RATE, TestBundle, kit_toml, load_bundle, load_with_manifest, note_midi, settings_with,
};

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
        "trumpets",
        "board",
        "interface",
        "move",
        "notice",
    ] {
        assert!(lib.tag(tag).is_some(), "missing tag {tag}");
    }
    assert!(lib.tag("unknown-tag").is_none());
    assert!(lib.sound("card_pick").is_some());
    assert!(lib.resolves("card_pick", "default"));
    assert!(!lib.resolves("menu_select", "retro"));
    assert!(lib.resolves("jazz_001", "retro"));
}

#[test]
fn lists_every_music_and_win_piece_with_its_title_tags_and_length() {
    let bundle = TestBundle::new();
    let lib = load_bundle(&bundle);
    let ids: Vec<&str> = lib.pieces().iter().map(|piece| piece.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "jazz_001",
            "calm_001",
            "pop_001",
            "electro_001",
            "menu_001",
            "menu_002",
            "drum_roll_1",
            "trumpets_1",
        ]
    );
    let expected: [(&str, &str, &[&str]); 8] = [
        ("jazz_001", "Jazz One", &["music", "in-game", "jazz"]),
        ("calm_001", "Calm One", &["music", "in-game", "calm"]),
        ("pop_001", "Pop One", &["music", "in-game", "pop"]),
        (
            "electro_001",
            "Electro One",
            &["music", "in-game", "electro"],
        ),
        ("menu_001", "Menu One", &["music", "main-menu"]),
        ("menu_002", "Menu Two", &["music", "main-menu"]),
        ("drum_roll_1", "Drum Roll", &["win", "drums"]),
        ("trumpets_1", "Trumpets", &["win", "trumpets"]),
    ];
    for (piece, (id, title, tags)) in lib.pieces().iter().zip(expected) {
        assert_eq!(piece.id, id);
        assert_eq!(piece.title, title);
        let actual: Vec<&str> = piece.tags.iter().map(String::as_str).collect();
        assert_eq!(actual.as_slice(), tags, "{id}");
    }
    for piece in lib.pieces() {
        assert!(!piece.title.trim().is_empty(), "{}", piece.id);
        assert!(!piece.length.is_zero(), "{} has no length", piece.id);
    }
}

#[test]
fn missing_or_blank_style_name_falls_back_to_id() {
    let unnamed = kit_toml(None, "");
    let styles = [StyleAsset {
        id: "custom",
        toml: &unnamed,
    }];
    let lib = load_with_manifest("version = 1\n", &styles, &[], RATE).expect("unnamed style loads");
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
    let jazz_entry = lib.shared_entry(lib.sound("jazz_001").unwrap()).unwrap();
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
            ("calm", false, 60),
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

    let calm_entry = lib.shared_entry(lib.sound("calm_001").unwrap()).unwrap();
    assert!(!mix.is_on(calm_entry));
    assert!((mix.gain(calm_entry) - 0.30).abs() < 1e-6);

    assert!(mix.is_on(pick_entry));
    assert!((mix.gain(pick_entry) - 0.30).abs() < 1e-6);

    assert!(!mix.is_on(select_entry));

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
fn accepts_max_sounds_and_max_tags_and_rejects_one_more() {
    let bundle = TestBundle::new();
    let styles = bundle.styles();
    let mid = note_midi(60, 120);
    let files = [FileAsset {
        path: "a.mid",
        bytes: &mid,
    }];

    let make_sounds = |count: usize| {
        let mut manifest = String::from("version = 1\n");
        for i in 0..count {
            manifest.push_str(&format!(
                "[[sound]]\nid = \"s{i}\"\nkind = \"win\"\ntitle = \"S\"\ntags = [\"drums\"]\nfile = \"a.mid\"\n"
            ));
        }
        manifest
    };
    assert!(load_with_manifest(&make_sounds(MAX_SOUNDS), &styles, &files, RATE).is_ok());
    let over_sounds = load_with_manifest(&make_sounds(MAX_SOUNDS + 1), &styles, &files, RATE);
    assert!(matches!(
        over_sounds,
        Err(LibraryError::TooManySounds {
            count,
            max: MAX_SOUNDS
        }) if count == MAX_SOUNDS + 1
    ));

    let make_tags = |extra_tags: usize| {
        let mut tags = String::new();
        for i in 0..extra_tags {
            if i > 0 {
                tags.push_str(", ");
            }
            tags.push_str(&format!("\"t{i}\""));
        }
        format!(
            "version = 1\n[[sound]]\nid = \"s0\"\nkind = \"win\"\ntitle = \"S\"\ntags = [{tags}]\nfile = \"a.mid\"\n"
        )
    };
    assert!(load_with_manifest(&make_tags(MAX_TAGS - 1), &styles, &files, RATE).is_ok());
    let over_tags = load_with_manifest(&make_tags(MAX_TAGS), &styles, &files, RATE);
    assert!(matches!(
        over_tags,
        Err(LibraryError::TooManyTags {
            count,
            max: MAX_TAGS
        }) if count == MAX_TAGS + 1
    ));
}
