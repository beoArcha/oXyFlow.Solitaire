use oxysol_core::StockPasses;
use oxysol_tui::i18n::Locale;
use oxysol_tui::settings::{
    CardBack, CardFaceTint, ColorVision, GlyphMode, TableColour, TableFeel,
};
use oxysol_tui::theme::ThemeId;
use serde_json::{Value, json};

use super::{completed, read, sanitized};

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
    assert!(settings.audio.game_music.enabled);
    assert_eq!(settings.audio.game_music.level, 44);
    assert_eq!(settings.audio.effects.level, 55);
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
    assert_eq!(kept["audio"]["game_music"], stored["audio"]["music"]);
    assert_eq!(kept["guide_panel"], json!(false));
}

#[test]
fn a_bad_leaf_inside_a_channel_falls_back_alone() {
    let mut row = good_row();
    row["audio"]["music"]["level"] = json!("high");
    let (settings, bad) = read(&row).expect("the row reads with fallbacks");
    assert_eq!(bad, ["audio.music.level"]);
    assert_eq!(settings.audio.master, 33);
    assert!(settings.audio.game_music.enabled);
    assert_eq!(settings.audio.game_music.level, 100);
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
    assert!(!settings.audio.effects.enabled);
    assert!(settings.audio.game_music.enabled);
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
    let (nothing_named, _) = read(&json!({})).expect("a row that names nothing reads");
    assert_eq!(settings, nothing_named);
    assert!(read(&json!("settings")).is_err());
    assert!(read(&json!(42)).is_err());
}

/// The row version 0.8.140 wrote for a player who changed nothing but the language.
fn row_of_the_last_release() -> Value {
    let mut row = serde_json::from_str::<Value>(
        r#"{
    "locale": "pl-PL",
    "theme": "dark",
    "front_style": "international",
    "back_style": "lattice",
    "glyph_mode": "unicode",
    "font_confirmed": false,
    "console_font": false,
    "console_face": "default",
    "console_font_size": 0,
    "color_mode": "auto",
    "sound_style": "default",
    "audio": {
        "enabled": true,
        "master": 70,
        "music": {"enabled": false, "level": 100},
        "game": {"enabled": true, "level": 100},
        "win": {"enabled": true, "level": 100},
        "menu": {"enabled": true, "level": 100},
        "genres": {"jazz": true, "pop": true, "electro": true, "calm": true, "holiday": false},
        "music_place": "in_game_only",
        "fades_on_win": true
    },
    "celebrations": {"drum_roll": true, "trumpets": true, "winter_holidays": false},
    "reduced_motion": false,
    "guide_panel": true,
    "moves_panel": true,
    "help_dock": "centre",
    "undo_allowed": true,
    "winnable_only": false,
    "auto_finish": true,
    "quick_move": true,
    "waste_key": "automatic",
    "no_moves_dialog": true,
    "hint_mode": "player",
    "stock_memory": 3,
    "best_move": true,
    "export_view": "player",
    "export_format": "json",
    "aura": "full",
    "target_marks": true,
    "full_screen": "auto",
    "window_size": "small",
    "card_back": "theme",
    "card_face": "theme",
    "color_vision": "normal",
    "four_color_deck": false,
    "table_colour": "theme",
    "table_feel": "plain",
    "card_size": "auto",
    "interface_size": "m",
    "aura_colour": "theme",
    "aura_style": "halo",
    "aura_size": "thin",
    "process_priority": "normal",
    "low_vision": false,
    "low_vision_offered": false,
    "low_vision_saved": null,
    "favourites": [],
    "folded_families": []
}"#,
    )
    .expect("the row is JSON");
    row["game_options"] = serde_json::to_value(oxysol_core::GameOptions::DEFAULT)
        .expect("the rule options are written");
    row
}

#[test]
fn a_row_of_the_last_release_keeps_every_value() {
    let stored = row_of_the_last_release();
    let (settings, bad) = read(&stored).expect("the row of the last release reads");
    assert!(bad.is_empty(), "{bad:?}");
    let audio = settings.audio;
    assert_eq!(audio.master, 70);
    assert!(!audio.game_music.enabled);
    assert!(!audio.menu_music.enabled);
    assert!(audio.win_music.enabled);
    assert!(audio.effects.enabled);
    let written = serde_json::to_value(&settings).expect("the settings are written again");
    let (reloaded, reloaded_bad) = read(&written).expect("the rewritten row reads");
    assert!(reloaded_bad.is_empty(), "{reloaded_bad:?}");
    assert_eq!(reloaded, settings);
    assert_eq!(
        written["seasons"],
        json!({}),
        "no season is on in an old save"
    );
    assert_eq!(written["seasons_asked"], json!("local"));
}

#[test]
fn a_row_that_names_only_the_language_loads_like_the_last_release() {
    let (settings, _) = read(&json!({"locale": "pl-PL"})).expect("a short row reads");
    let (released, _) = read(&row_of_the_last_release()).expect("the released row reads");
    assert_eq!(settings, released);
}

#[test]
fn completed_fills_missing_paths_with_the_loaded_values() {
    let stored = json!({"guide_panel": true, "audio": {"master": 33}});
    let (settings, bad) = read(&stored).expect("the row reads");
    assert!(bad.is_empty(), "{bad:?}");
    let kept = completed(&stored, &settings, &bad);
    assert_eq!(
        kept,
        serde_json::to_value(&settings).expect("the settings are written again")
    );
    assert_eq!(kept["guide_panel"], json!(true));
    assert_eq!(kept["audio"]["master"], json!(33));
}

#[test]
fn completed_keeps_unknown_keys_and_carries_loaded_values_at_bad_paths() {
    let mut stored = bad_row();
    stored["from_a_newer_version"] = json!(1);
    let (settings, bad) = read(&stored).expect("the row reads with fallbacks");
    let kept = completed(&stored, &settings, &bad);
    assert_eq!(kept["from_a_newer_version"], json!(1));
    assert_eq!(kept["theme"], json!("dark"));
    assert_eq!(kept["locale"], json!("en-US"));
    assert_eq!(kept["audio"]["master"], json!(70));
    assert_eq!(
        kept["guide_panel"],
        serde_json::to_value(&settings).expect("the settings are written again")["guide_panel"]
    );
}
