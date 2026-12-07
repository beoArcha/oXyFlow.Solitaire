//! The key-by-key merge of one window's settings into the stored JSON (O-152). It is pure so the
//! rules are tested without a database.

use serde_json::{Map, Value};

/// The settings to write: `new` wins for the keys it changed against `kept`, and every other key
/// keeps its `stored` value.
pub(super) fn merge(stored: &Value, kept: &Value, new: &Value) -> Value {
    let (Value::Object(new_map), Value::Object(kept_map)) = (new, kept) else {
        return new.clone();
    };
    let mut merged = match stored {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };
    for (key, new_value) in new_map {
        let kept_value = kept_map.get(key);
        match kept_value {
            Some(kept_value) if kept_value == new_value => {}
            Some(kept_value @ Value::Object(_)) if new_value.is_object() => {
                let nested = match merged.get(key) {
                    Some(stored_value @ Value::Object(_)) => {
                        merge(stored_value, kept_value, new_value)
                    }
                    _ => new_value.clone(),
                };
                merged.insert(key.clone(), nested);
            }
            _ => {
                merged.insert(key.clone(), new_value.clone());
            }
        }
    }
    Value::Object(merged)
}

/// The JSON a save writes: `stored` is merged when it parses as an object and this window kept
/// one, and `new` replaces it otherwise.
pub(super) fn merged_json(stored: &str, kept: Option<&Value>, new: &Value) -> Value {
    let Ok(stored) = serde_json::from_str::<Value>(stored) else {
        return new.clone();
    };
    match kept {
        Some(kept) if stored.is_object() && kept.is_object() => merge(&stored, kept, new),
        _ => new.clone(),
    }
}

#[cfg(test)]
mod tests {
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
    fn unreadable_stored_json_is_replaced() {
        let new = json!({"theme": "Light"});
        assert_eq!(merged_json("not json", None, &new), new);
        assert_eq!(merged_json("[]", Some(&json!({})), &new), new);
    }
}
