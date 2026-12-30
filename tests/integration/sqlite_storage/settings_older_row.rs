//! Two windows saving settings from a row written by an older version.

use oxysol::storage::SqliteStorage;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Settings, Storage};
use rusqlite::params;
use serde_json::{Value, json};

use crate::support::home::TempHome;

fn write_row(home: &TempHome, row: &Value) {
    home.connect()
        .execute(
            "INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)",
            params![serde_json::to_string(row).expect("row as text")],
        )
        .expect("write settings row");
}

fn read_row(home: &TempHome) -> Value {
    let text: String = home
        .connect()
        .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
            row.get(0)
        })
        .expect("settings row");
    serde_json::from_str(&text).expect("settings JSON")
}

fn home_with_row(row: &Value) -> TempHome {
    let home = TempHome::new();
    let _ = home.open();
    write_row(&home, row);
    home
}

fn loaded(home: &TempHome) -> Settings {
    home.open()
        .load_settings()
        .expect("load")
        .expect("stored settings")
}

fn two_windows(
    row: &Value,
) -> (
    TempHome,
    (SqliteStorage, Settings),
    (SqliteStorage, Settings),
) {
    let home = home_with_row(row);
    let first = home.open();
    let second = home.open();
    let first_loaded = first
        .load_settings()
        .expect("first load")
        .expect("stored settings");
    let second_loaded = second
        .load_settings()
        .expect("second load")
        .expect("stored settings");
    (home, (first, first_loaded), (second, second_loaded))
}

#[test]
fn a_change_to_a_key_missing_from_an_older_row_survives_another_window() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"guide_panel": true}));

    let mut first_wanted = first_loaded;
    first_wanted.undo_allowed = false;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.guide_panel = false;
    second.save_settings(&second_wanted).expect("second save");

    let result = loaded(&home);
    assert!(!result.undo_allowed);
    assert!(!result.guide_panel);
}

#[test]
fn a_change_to_a_missing_audio_key_survives_another_window() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"audio": {"master": 33}, "guide_panel": true}));
    assert_eq!(first_loaded.audio.master, 33);

    let mut first_wanted = first_loaded;
    first_wanted.audio.game_music.level = 44;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.guide_panel = false;
    second.save_settings(&second_wanted).expect("second save");

    let result = loaded(&home);
    assert_eq!(result.audio.master, 33);
    assert_eq!(result.audio.game_music.level, 44);
    assert!(!result.guide_panel);
}

#[test]
fn a_change_inside_a_whole_missing_object_survives_another_window() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"guide_panel": true}));

    let mut first_wanted = first_loaded;
    first_wanted.audio.master = 42;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.guide_panel = false;
    second.save_settings(&second_wanted).expect("second save");

    let result = loaded(&home);
    assert_eq!(result.audio.master, 42);
    assert!(!result.guide_panel);
    assert_eq!(read_row(&home)["audio"]["master"], json!(42));
}

#[test]
fn the_other_save_order_keeps_both_changes() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"guide_panel": true}));

    let mut first_wanted = first_loaded;
    first_wanted.undo_allowed = false;
    let mut second_wanted = second_loaded;
    second_wanted.guide_panel = false;

    second
        .save_settings(&second_wanted)
        .expect("second save first");
    first
        .save_settings(&first_wanted)
        .expect("first save second");

    let result = loaded(&home);
    assert!(!result.undo_allowed);
    assert!(!result.guide_panel);
}

#[test]
fn both_windows_changing_the_same_key_last_one_wins() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"guide_panel": true}));

    let mut first_wanted = first_loaded;
    first_wanted.audio.master = 40;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.audio.master = 90;
    second.save_settings(&second_wanted).expect("second save");

    assert_eq!(loaded(&home).audio.master, 90);
}

#[test]
fn a_missing_key_with_an_unreadable_sibling_keeps_the_bad_value_and_both_changes() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"audio": {"enabled": "future", "master": 0}}));
    assert!(!first_loaded.audio.enabled);
    assert_eq!(first_loaded.audio.master, 70);

    let mut first_wanted = first_loaded;
    first_wanted.undo_allowed = false;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.guide_panel = false;
    second.save_settings(&second_wanted).expect("second save");

    let result = loaded(&home);
    assert!(!result.undo_allowed);
    assert!(!result.guide_panel);
    let row = read_row(&home);
    assert_eq!(row["audio"]["enabled"], json!("future"));
    assert_eq!(row["audio"]["master"], json!(0));
}

#[test]
fn changing_the_unreadable_sibling_keeps_another_windows_missing_key_change() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"audio": {"enabled": "future", "master": 0}}));

    let mut first_wanted = first_loaded;
    first_wanted.undo_allowed = false;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.audio.master = 80;
    second.save_settings(&second_wanted).expect("second save");

    let result = loaded(&home);
    assert!(!result.undo_allowed);
    assert_eq!(result.audio.master, 80);
    let row = read_row(&home);
    assert_eq!(row["audio"]["enabled"], json!("future"));
    assert_eq!(row["audio"]["master"], json!(80));
}

#[test]
fn the_first_save_fills_missing_keys_with_loaded_values() {
    let home = home_with_row(&json!({"guide_panel": true}));
    let mut storage = home.open();
    let current = storage
        .load_settings()
        .expect("load")
        .expect("stored settings");
    storage.save_settings(&current).expect("first save");
    assert_eq!(
        read_row(&home),
        serde_json::to_value(&current).expect("settings JSON")
    );
}

#[test]
fn a_window_that_changed_nothing_keeps_another_windows_value() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) =
        two_windows(&json!({"guide_panel": true}));

    let mut first_wanted = first_loaded;
    first_wanted.undo_allowed = false;
    first.save_settings(&first_wanted).expect("first save");
    second.save_settings(&second_loaded).expect("second save");

    assert!(!loaded(&home).undo_allowed);
}

#[test]
fn legacy_derived_audio_values_survive_another_window() {
    let (home, (mut first, first_loaded), (mut second, second_loaded)) = two_windows(&json!({
        "volume": 30,
        "cues": false,
        "music": true,
        "theme": "light"
    }));
    assert_eq!(first_loaded.audio.master, 30);
    assert!(!first_loaded.audio.effects.enabled);
    assert!(first_loaded.audio.game_music.enabled);
    assert_eq!(first_loaded.theme, ThemeId::Light);

    let mut first_wanted = first_loaded;
    first_wanted.undo_allowed = false;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.guide_panel = false;
    second.save_settings(&second_wanted).expect("second save");

    let result = loaded(&home);
    assert_eq!(result.audio.master, 30);
    assert!(!result.audio.effects.enabled);
    assert!(result.audio.game_music.enabled);
    assert_eq!(result.theme, ThemeId::Light);
    assert!(!result.undo_allowed);
    assert!(!result.guide_panel);
}

#[test]
fn a_save_by_one_window_alone_gives_the_same_row_as_before() {
    let home = home_with_row(&json!({"guide_panel": true}));
    let mut storage = home.open();
    let mut wanted = storage
        .load_settings()
        .expect("load")
        .expect("stored settings");
    wanted.theme = ThemeId::Nord;
    storage.save_settings(&wanted).expect("save");
    assert_eq!(
        read_row(&home),
        serde_json::to_value(&wanted).expect("settings JSON")
    );
}

#[test]
fn a_single_window_save_around_bad_values_gives_the_same_row_as_before() {
    let home = home_with_row(&json!({"audio": {"enabled": "future", "master": 0}}));
    let mut storage = home.open();
    let mut wanted = storage
        .load_settings()
        .expect("load")
        .expect("stored settings");
    wanted.guide_panel = false;
    storage.save_settings(&wanted).expect("save");

    let mut expected = serde_json::to_value(&wanted).expect("settings JSON");
    expected["audio"] = json!({"enabled": "future", "master": 0});
    assert_eq!(read_row(&home), expected);
}
