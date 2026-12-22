use oxysol_core::StockPasses;
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::{
    CardBack, CardFaceTint, ColorVision, GlyphMode, TableColour, TableFeel,
};
use oxysol_tui::theme::ThemeId;
use serde_json::{Value, json};

use super::{read, sanitized};

fn good_row() -> Value {
    json!({
        "locale": "pl-PL",
        "theme": "light",
        "guide_panel": false,
        "undo_allowed": false,
        "help_dock": "right",
        "sound_style": "retro",
        "favourites": [{"klondike": "one"}],
        "audio": {
            "enabled": true,
            "master": 33,
            "music": {"enabled": true, "level": 44},
            "game": {"enabled": false, "level": 55},
            "win": {"enabled": true, "level": 66},
            "menu": {"enabled": true, "level": 77},
            "genres": {"jazz": true, "pop": false, "electro": true, "calm": true},
            "music_place": "everywhere",
            "fades_on_win": false
        },
        "celebrations": {"drum_roll": true, "trumpets": false},
        "game_options": {"klondike_passes": "one", "golf_wrap": true}
    })
}

fn bad_row() -> Value {
    let mut row = good_row();
    row["theme"] = json!("from_a_newer_version");
    row["locale"] = json!("xx-YY");
    row["audio"]["master"] = json!("loud");
    row
}

#[test]
fn unreadable_values_fall_back_for_their_own_key_only() {
    let (settings, bad) = read(&bad_row()).expect("the row reads with fallbacks");
    assert_eq!(bad, ["audio.master", "locale", "theme"]);
    assert_eq!(settings.theme, ThemeId::Dark);
    assert_eq!(settings.locale, Locale::EnUs);
    assert_eq!(settings.audio.master, 70);
    assert!(!settings.guide_panel);
    assert!(!settings.undo_allowed);
    assert_eq!(settings.help_dock, oxysol_tui::settings::DockSide::Right);
    assert_eq!(settings.sound_style, "retro");
    assert!(settings.audio.music.enabled);
    assert_eq!(settings.audio.music.level, 44);
    assert_eq!(settings.audio.game.level, 55);
    assert!(!settings.audio.fades_on_win);
    assert_eq!(settings.favourites.len(), 1);
    assert!(settings.celebrations.drum_roll);
    assert!(!settings.celebrations.trumpets);
    assert_eq!(settings.game_options.klondike_passes, StockPasses::One);
    assert!(settings.game_options.golf_wrap);
}

#[test]
fn sanitized_kept_carries_the_loaded_value_at_bad_paths_only() {
    let stored = bad_row();
    let (settings, bad) = read(&stored).expect("the row reads with fallbacks");
    let kept = sanitized(&stored, &settings, &bad);
    assert_eq!(kept["theme"], json!("dark"));
    assert_eq!(kept["locale"], json!("en-US"));
    assert_eq!(kept["audio"]["master"], json!(70));
    assert_eq!(kept["audio"]["music"], stored["audio"]["music"]);
    assert_eq!(kept["guide_panel"], json!(false));
}

#[test]
fn a_bad_leaf_inside_a_channel_falls_back_alone() {
    let mut row = good_row();
    row["audio"]["music"]["level"] = json!("high");
    let (settings, bad) = read(&row).expect("the row reads with fallbacks");
    assert_eq!(bad, ["audio.music.level"]);
    assert_eq!(settings.audio.master, 33);
    assert!(settings.audio.music.enabled);
    assert_eq!(settings.audio.music.level, 100);
}

#[test]
fn a_clean_legacy_row_has_no_bad_paths_and_keeps_its_values() {
    let stored = json!({
        "theme": "light",
        "volume": 30,
        "cues": false,
        "music": true,
        "sound_style": "retro",
        "guide_panel": false
    });
    let (settings, bad) = read(&stored).expect("the legacy row reads");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(settings.theme, ThemeId::Light);
    assert_eq!(settings.audio.master, 30);
    assert!(!settings.audio.game.enabled);
    assert!(settings.audio.music.enabled);
    assert!(!settings.guide_panel);
    assert_eq!(sanitized(&stored, &settings, &bad), stored);
}

#[test]
fn a_bad_legacy_volume_counts_as_missing_and_leaves_the_kept_row() {
    let stored = json!({"volume": "loud", "guide_panel": false});
    let (settings, bad) = read(&stored).expect("the row reads with a fallback");
    assert_eq!(bad, ["volume"]);
    assert_eq!(settings.audio.master, 70);
    assert!(!settings.guide_panel);
    let kept = sanitized(&stored, &settings, &bad);
    assert!(kept.get("volume").is_none(), "{kept}");
    assert_eq!(kept["guide_panel"], json!(false));
}

#[test]
fn an_unknown_top_level_key_is_not_a_bad_path() {
    let mut row = good_row();
    row["from_a_newer_version"] = json!(1);
    let (settings, bad) = read(&row).expect("the row reads");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(settings.audio.master, 33);
    assert_eq!(
        sanitized(&row, &settings, &bad)["from_a_newer_version"],
        json!(1)
    );
}

#[test]
fn every_visual_choice_keeps_the_saved_names_it_had() {
    let stored = json!({
        "glyph_mode": "ascii",
        "card_back": "dracula",
        "card_face": "ivory",
        "color_vision": "deuteranopia",
        "table_colour": "blue",
        "table_feel": "lined"
    });
    let (settings, bad) = read(&stored).expect("the saved row reads");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(settings.glyph_mode, GlyphMode::Ascii);
    assert_eq!(settings.card_back, CardBack::Dracula);
    assert_eq!(settings.card_face, CardFaceTint::Ivory);
    assert_eq!(settings.color_vision, ColorVision::Deuteranopia);
    assert_eq!(settings.table_colour, TableColour::Blue);
    assert_eq!(settings.table_feel, TableFeel::Lined);
    let written = serde_json::to_value(&settings).expect("the settings are written again");
    assert_eq!(written["glyph_mode"], json!("ascii"));
    assert_eq!(written["card_back"], json!("dracula"));
    assert_eq!(written["card_face"], json!("ivory"));
    assert_eq!(written["color_vision"], json!("deuteranopia"));
    assert_eq!(written["table_colour"], json!("blue"));
    assert_eq!(written["table_feel"], json!("lined"));
    let (back, bad) = read(&written).expect("the written row reads");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(back, settings);
    let (fallback, bad) =
        read(&json!({"table_colour": "nope"})).expect("an unknown choice falls back alone");
    assert_eq!(bad, ["table_colour"]);
    assert_eq!(fallback.table_colour, TableColour::Theme);
}

#[test]
fn a_row_that_is_no_json_object_behaves_as_before() {
    let (settings, bad) = read(&json!([])).expect("an empty array read as defaults before");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(settings, oxysol_tui::Settings::default());
    assert!(read(&json!("settings")).is_err());
    assert!(read(&json!(42)).is_err());
}
