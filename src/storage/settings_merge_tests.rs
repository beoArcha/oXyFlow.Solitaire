use std::path::Path;

use oxysol_tui::{Settings, Storage};
use rusqlite::{Connection, params};
use serde_json::{Value, json};

use super::{merge, merged_json};
use crate::storage::SqliteStorage;

fn settings_json(settings: &Settings) -> Value {
    serde_json::to_value(settings).expect("settings serialize")
}

fn open(file: &Path, settings: &Settings) -> SqliteStorage {
    let mut storage = SqliteStorage::open_file(file).expect("open database");
    let loaded = storage.load_settings().expect("load settings");
    assert!(loaded.is_none(), "a fresh database has no settings");
    storage.save_settings(settings).expect("first save");
    storage
}

fn stored_json(file: &Path) -> Value {
    let conn = Connection::open(file).expect("open database file");
    let text: String = conn
        .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
            row.get(0)
        })
        .expect("settings row");
    serde_json::from_str(&text).expect("stored JSON")
}

fn write_stored_json(file: &Path, value: &Value) {
    let conn = Connection::open(file).expect("open database file");
    conn.execute(
        "INSERT OR REPLACE INTO settings (id, json) VALUES (1, ?1)",
        params![serde_json::to_string(value).expect("stored JSON text")],
    )
    .expect("write settings row");
}

#[test]
fn two_windows_keep_each_others_changed_settings() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let base = Settings::default();
    let mut first = open(&file, &base);
    let mut second = SqliteStorage::open_file(&file).expect("open second window");
    assert_eq!(
        second.load_settings().expect("second load"),
        Some(base.clone())
    );

    let mut first_wanted = base.clone();
    first_wanted.guide_panel = false;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = base.clone();
    second_wanted.undo_allowed = false;
    second.save_settings(&second_wanted).expect("second save");

    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    let loaded = fresh
        .load_settings()
        .expect("fresh load")
        .expect("stored settings");
    assert!(!loaded.guide_panel, "the first window's change survived");
    assert!(!loaded.undo_allowed, "the second window's change survived");
}

#[test]
fn the_last_writer_wins_one_key() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let base = Settings::default();
    let mut first = open(&file, &base);
    let mut second = SqliteStorage::open_file(&file).expect("open second window");
    second.load_settings().expect("second load");

    let mut first_wanted = base.clone();
    first_wanted.help_dock = oxysol_tui::settings::DockSide::Right;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = base.clone();
    second_wanted.help_dock = oxysol_tui::settings::DockSide::Left;
    second.save_settings(&second_wanted).expect("second save");

    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    let loaded = fresh
        .load_settings()
        .expect("fresh load")
        .expect("stored settings");
    assert_eq!(loaded.help_dock, oxysol_tui::settings::DockSide::Left);
}

#[test]
fn an_unknown_key_of_a_newer_version_survives_a_save() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let mut storage = open(&file, &Settings::default());
    let mut stored = stored_json(&file);
    stored["from_a_newer_version"] = json!(1);
    write_stored_json(&file, &stored);

    let wanted = Settings {
        guide_panel: false,
        ..Settings::default()
    };
    storage.save_settings(&wanted).expect("save");

    assert_eq!(stored_json(&file)["from_a_newer_version"], json!(1));
    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    assert_eq!(fresh.load_settings().expect("fresh load"), Some(wanted));
}

#[test]
fn the_first_save_into_an_empty_database_loads_back() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let wanted = Settings {
        guide_panel: false,
        ..Settings::default()
    };
    open(&file, &wanted);

    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    assert_eq!(
        fresh.load_settings().expect("fresh load"),
        Some(wanted.clone())
    );
    assert_eq!(stored_json(&file), settings_json(&wanted));
}

#[test]
fn merge_walks_nested_objects_key_by_key() {
    let stored = json!({"audio": {"enabled": 9, "master": 2, "music": 3}, "theme": "Dark"});
    let kept = json!({"audio": {"enabled": 1, "master": 2, "music": 3}, "theme": "Dark"});
    let new = json!({"audio": {"enabled": 1, "master": 9, "music": 3}, "theme": "Dark"});
    assert_eq!(
        merge(&stored, &kept, &new),
        json!({"audio": {"enabled": 9, "master": 9, "music": 3}, "theme": "Dark"})
    );
}

#[test]
fn a_nested_object_missing_from_the_stored_json_is_written_whole() {
    let stored = json!({"theme": "Dark"});
    let kept = json!({"audio": {"enabled": 1, "master": 2}, "theme": "Dark"});
    let new = json!({"audio": {"enabled": 1, "master": 9}, "theme": "Dark"});
    assert_eq!(
        merge(&stored, &kept, &new),
        json!({"audio": {"enabled": 1, "master": 9}, "theme": "Dark"})
    );
}

#[test]
fn an_object_new_in_two_windows_keeps_what_each_of_them_wrote() {
    let stored = json!({"seasons": {"winter": {"on": true, "turn": 1}}});
    let kept = json!({"seasons": {}});
    let new = json!({"seasons": {"winter": {"start": "off"}}});
    assert_eq!(
        merge(&stored, &kept, &new),
        json!({"seasons": {"winter": {"on": true, "turn": 1, "start": "off"}}})
    );
}

#[test]
fn merge_replaces_a_list_as_a_whole() {
    let stored = json!({"favourites": ["one"]});
    let kept = json!({"favourites": ["one", "two"]});
    let new = json!({"favourites": ["three"]});
    assert_eq!(
        merge(&stored, &kept, &new),
        json!({"favourites": ["three"]})
    );
}

#[test]
fn merge_keeps_a_stored_only_key_and_writes_a_key_new_in_new() {
    let stored = json!({"from_a_newer_version": 1});
    let kept = json!({});
    let new = json!({"theme": "Light"});
    assert_eq!(
        merge(&stored, &kept, &new),
        json!({"from_a_newer_version": 1, "theme": "Light"})
    );
}

#[test]
fn merge_inserts_an_unchanged_key_when_the_stored_row_lacks_it() {
    let stored = json!({"guide_panel": true});
    let kept = json!({"guide_panel": true, "undo_allowed": true});
    let new = json!({"guide_panel": true, "undo_allowed": true});
    assert_eq!(
        merge(&stored, &kept, &new),
        json!({"guide_panel": true, "undo_allowed": true})
    );
}

fn base_settings() -> Settings {
    Settings {
        guide_panel: false,
        audio: oxysol_tui::audio::AudioOptions {
            master: 33,
            game_music: oxysol_tui::audio::ChannelSettings {
                enabled: true,
                level: 44,
            },
            fades_on_win: false,
            ..oxysol_tui::audio::AudioOptions::default()
        },
        ..Settings::default()
    }
}

fn write_bad_row(file: &Path, base: &Settings) {
    let mut stored = settings_json(base);
    stored["theme"] = json!("from_a_newer_version");
    stored["locale"] = json!("xx-YY");
    stored["audio"]["master"] = json!("loud");
    write_stored_json(file, &stored);
}

fn loaded_after_fallbacks(base: &Settings) -> Settings {
    Settings {
        theme: oxysol_tui::theme::ThemeId::Dark,
        locale: oxysol_tui::i18n::Locale::EnUs,
        audio: oxysol_tui::audio::AudioOptions {
            master: 70,
            ..base.audio
        },
        ..base.clone()
    }
}

#[test]
fn a_bad_theme_language_and_audio_value_keep_every_other_setting() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let base = base_settings();
    let storage = open(&file, &base);
    write_bad_row(&file, &base);

    let loaded = storage
        .load_settings()
        .expect("tolerant load")
        .expect("stored settings");
    assert_eq!(loaded, loaded_after_fallbacks(&base));
}

#[test]
fn saving_another_setting_leaves_the_bad_values_in_the_row() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let base = base_settings();
    let mut storage = open(&file, &base);
    write_bad_row(&file, &base);
    let loaded = storage
        .load_settings()
        .expect("tolerant load")
        .expect("stored settings");

    let mut wanted = loaded;
    wanted.guide_panel = true;
    storage.save_settings(&wanted).expect("save");

    let stored = stored_json(&file);
    assert_eq!(stored["theme"], json!("from_a_newer_version"));
    assert_eq!(stored["locale"], json!("xx-YY"));
    assert_eq!(stored["audio"]["master"], json!("loud"));
    assert_eq!(stored["audio"]["game_music"]["level"], json!(44));
    assert_eq!(stored["guide_panel"], json!(true));
}

#[test]
fn changing_a_bad_setting_replaces_only_that_value() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let base = base_settings();
    let mut storage = open(&file, &base);
    write_bad_row(&file, &base);
    let loaded = storage
        .load_settings()
        .expect("tolerant load")
        .expect("stored settings");

    let mut wanted = loaded.clone();
    wanted.theme = oxysol_tui::theme::ThemeId::Light;
    storage.save_settings(&wanted).expect("theme save");
    let stored = stored_json(&file);
    assert_eq!(stored["theme"], json!("light"));
    assert_eq!(stored["locale"], json!("xx-YY"));
    assert_eq!(stored["audio"]["master"], json!("loud"));

    let mut second = SqliteStorage::open_file(&file).expect("second window");
    let reloaded = second
        .load_settings()
        .expect("second tolerant load")
        .expect("stored settings");
    assert_eq!(reloaded.theme, oxysol_tui::theme::ThemeId::Light);
    let mut wanted = reloaded;
    wanted.audio.master = 80;
    second.save_settings(&wanted).expect("master save");
    let stored = stored_json(&file);
    assert_eq!(stored["theme"], json!("light"));
    assert_eq!(stored["locale"], json!("xx-YY"));
    assert_eq!(stored["audio"]["master"], json!(80));
    assert_eq!(
        stored["audio"]["game_music"],
        json!({"enabled": true, "level": 44})
    );
}

#[test]
fn two_windows_still_merge_around_a_bad_value() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let base = base_settings();
    let mut first = open(&file, &base);
    write_bad_row(&file, &base);
    let mut second = SqliteStorage::open_file(&file).expect("second window");
    let first_loaded = first
        .load_settings()
        .expect("first tolerant load")
        .expect("stored settings");
    let second_loaded = second
        .load_settings()
        .expect("second tolerant load")
        .expect("stored settings");

    let mut first_wanted = first_loaded;
    first_wanted.guide_panel = true;
    first.save_settings(&first_wanted).expect("first save");

    let mut second_wanted = second_loaded;
    second_wanted.undo_allowed = false;
    second.save_settings(&second_wanted).expect("second save");

    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    let loaded = fresh
        .load_settings()
        .expect("fresh load")
        .expect("stored settings");
    let mut expected = loaded_after_fallbacks(&base);
    expected.guide_panel = true;
    expected.undo_allowed = false;
    assert_eq!(loaded, expected);
    assert_eq!(stored_json(&file)["theme"], json!("from_a_newer_version"));
}

#[test]
fn an_unreadable_sound_switch_keeps_the_master_level_it_loaded_with() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let mut storage = open(&file, &Settings::default());
    write_stored_json(&file, &json!({"audio": {"enabled": "future", "master": 0}}));

    let loaded = storage
        .load_settings()
        .expect("tolerant load")
        .expect("stored settings");
    assert!(!loaded.audio.enabled);
    assert_eq!(loaded.audio.master, 70);

    let mut wanted = loaded;
    wanted.guide_panel = false;
    storage.save_settings(&wanted).expect("unrelated save");

    let stored = stored_json(&file);
    assert_eq!(stored["audio"]["enabled"], json!("future"));
    assert_eq!(stored["audio"]["master"], json!(0));
    assert_eq!(stored["guide_panel"], json!(false));

    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    let reloaded = fresh
        .load_settings()
        .expect("fresh load")
        .expect("stored settings");
    assert!(!reloaded.audio.enabled, "sound is still off");
}

#[test]
fn a_row_that_is_no_json_object_behaves_as_before() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let mut storage = open(&file, &Settings::default());
    write_stored_json(&file, &json!([]));

    let loaded = storage.load_settings().expect("load");
    let nothing_named = serde_json::from_value::<Settings>(json!({}));
    assert_eq!(loaded, Some(nothing_named.expect("an empty object reads")));
    storage.save_settings(&Settings::default()).expect("save");
    assert_eq!(stored_json(&file), settings_json(&Settings::default()));

    write_stored_json(&file, &json!("not an object"));
    let refused = storage.load_settings();
    assert!(
        matches!(refused, Err(oxysol_tui::StorageError::Corrupt { .. })),
        "{refused:?}"
    );
}

#[test]
fn unreadable_stored_json_is_replaced() {
    let new = json!({"theme": "Light"});
    assert_eq!(merged_json("not json", None, &new), new);
    assert_eq!(merged_json("[]", Some(&json!({})), &new), new);
}

#[test]
fn turning_off_the_last_season_overwrites_season_win_across_windows() {
    use oxysol_tui::settings::SeasonWin;
    use oxysol_tui::settings::seasons::SEASONS;

    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let winter = &SEASONS[0];
    let mut base = Settings::default().with_season(winter, true);
    base.season_win = SeasonWin::DrumRoll;
    let mut first = open(&file, &base);
    let mut second = SqliteStorage::open_file(&file).expect("open second window");
    assert_eq!(
        second.load_settings().expect("second load"),
        Some(base.clone())
    );

    let off = base.with_season(winter, false);
    assert_eq!(off.season_win, SeasonWin::Season);
    first.save_settings(&off).expect("first turns season off");
    assert_eq!(stored_json(&file)["season_win"], json!("season"));

    let mut second_wanted = base;
    second_wanted.guide_panel = false;
    second
        .save_settings(&second_wanted)
        .expect("second unrelated save");

    let fresh = SqliteStorage::open_file(&file).expect("fresh window");
    let loaded = fresh
        .load_settings()
        .expect("fresh load")
        .expect("stored settings");
    assert!(!loaded.seasons.is_on(winter));
    assert_eq!(loaded.season_win, SeasonWin::Season);
    assert!(!loaded.guide_panel);
}

#[test]
fn stale_window_turning_off_season_resets_season_win_when_turned_on_again() {
    use oxysol_tui::settings::SeasonWin;
    use oxysol_tui::settings::seasons::SEASONS;

    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let winter = &SEASONS[0];
    let base = Settings::default().with_season(winter, true);
    let mut first = open(&file, &base);
    let mut second = SqliteStorage::open_file(&file).expect("open second window");
    second.load_settings().expect("second load");

    let mut first_wanted = base.clone();
    first_wanted.season_win = SeasonWin::Trumpets;
    first
        .save_settings(&first_wanted)
        .expect("first sets trumpets");

    let second_off = base.with_season(winter, false);
    second
        .save_settings(&second_off)
        .expect("second turns season off");
    assert_eq!(stored_json(&file)["season_win"], json!("trumpets"));

    let mut third = SqliteStorage::open_file(&file).expect("open third window");
    let loaded = third
        .load_settings()
        .expect("third load")
        .expect("stored settings");
    assert!(!loaded.seasons.is_on(winter));
    let on_again = loaded.with_season(winter, true);
    assert_eq!(on_again.season_win, SeasonWin::Season);
    third
        .save_settings(&on_again)
        .expect("third turns season on");
    assert_eq!(stored_json(&file)["season_win"], json!("season"));
}

#[test]
fn old_season_win_choice_and_changed_note_migrate_on_load() {
    let dir = tempfile::tempdir().expect("temporary folder");
    let file = dir.path().join("oxysol.db");
    let storage = open(&file, &Settings::default());
    write_stored_json(
        &file,
        &json!({
            "celebrations": {"drum_roll": false, "trumpets": false, "winter_holidays": true},
            "seasons": {
                "winter_holidays": {
                    "on": true,
                    "turn": 2,
                    "changed": {"celebrations": 2}
                }
            }
        }),
    );

    let loaded = storage
        .load_settings()
        .expect("migration load")
        .expect("stored settings");
    assert_eq!(
        loaded.celebrations,
        oxysol_tui::settings::CelebrationFamilies::CLASSIC
    );
    assert_eq!(loaded.season_win, oxysol_tui::settings::SeasonWin::Season);
    assert_eq!(
        loaded.win_families(),
        oxysol_tui::settings::CelebrationFamilies {
            winter_holidays: true,
            ..oxysol_tui::settings::CelebrationFamilies::NONE
        }
    );
    let off = loaded.with_season(&oxysol_tui::settings::seasons::SEASONS[0], false);
    assert_eq!(
        off.win_families(),
        oxysol_tui::settings::CelebrationFamilies::CLASSIC
    );
}
