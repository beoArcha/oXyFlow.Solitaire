//! The one settings row: read, write and the stored locale for startup messages.

use std::path::Path;
use std::sync::LazyLock;

use oxysol_tui::Settings;
use oxysol_tui::settings::seasons::Seasons;
use rusqlite::{Connection, OptionalExtension, params};

use super::error::Fault;
use super::schema::names::{COL_ID, COL_JSON, TABLE_SETTINGS};
use super::{SqliteStorage, schema, settings_merge, settings_read};

/// The key of the locale id in the stored settings JSON.
const LOCALE_KEY: &str = "locale";
/// The key of the seasons in the stored settings JSON.
const SEASONS_KEY: &str = "seasons";

static SELECT_JSON_SQL: LazyLock<String> =
    LazyLock::new(|| format!("SELECT {COL_JSON} FROM {TABLE_SETTINGS} WHERE {COL_ID} = 1"));

static WRITE_JSON_SQL: LazyLock<String> = LazyLock::new(|| {
    format!("INSERT OR REPLACE INTO {TABLE_SETTINGS} ({COL_ID}, {COL_JSON}) VALUES (1, ?1)")
});

/// The locale id saved in the settings at `file`, if any. Opens the database read-only and
/// never creates the file, for the messages printed before the game starts. A file of a newer
/// schema version is not opened at all, so nothing beside it is touched either.
pub fn saved_locale_id(file: &Path) -> Option<String> {
    if !file.is_file() {
        return None;
    }
    if schema::user_version_in_header(file).is_some_and(|found| found > schema::supported_version())
    {
        return None;
    }
    let conn =
        Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    let stored: Option<String> = stored_json(&conn).ok()?;
    serde_json::from_str::<serde_json::Value>(stored?.as_str())
        .ok()?
        .get(LOCALE_KEY)?
        .as_str()
        .map(str::to_owned)
}

fn stored_json(conn: &Connection) -> Result<Option<String>, Fault> {
    Ok(conn
        .query_row(&SELECT_JSON_SQL, [], |row| row.get(0))
        .optional()?)
}

pub(super) fn read(storage: &SqliteStorage) -> Result<Option<Settings>, Fault> {
    let Some(text) = stored_json(&storage.conn)? else {
        return Ok(None);
    };
    let value: serde_json::Value = serde_json::from_str(&text)?;
    let (settings, bad) = settings_read::read(&value)?;
    for key in &bad {
        tracing::warn!(key = %key, "stored setting could not be read; using its default");
    }
    let kept = settings_read::completed(&value, &settings, &bad);
    storage.kept_settings.replace(Some(kept));
    Ok(Some(settings))
}

/// The seasons in the row now. The window takes them over, so they become its part `seasons` for the
/// merge of its next save, and what another window answers after that is not undone. Every other
/// setting stays as this window knew it.
pub(super) fn read_seasons(storage: &SqliteStorage) -> Result<Option<Seasons>, Fault> {
    let Some(text) = stored_json(&storage.conn)? else {
        return Ok(None);
    };
    let value: serde_json::Value = serde_json::from_str(&text)?;
    let (settings, _) = settings_read::read(&value)?;
    if let Some(serde_json::Value::Object(kept)) = storage.kept_settings.borrow_mut().as_mut() {
        kept.insert(
            SEASONS_KEY.to_owned(),
            serde_json::to_value(&settings.seasons)?,
        );
    }
    Ok(Some(settings.seasons))
}

pub(super) fn write(storage: &mut SqliteStorage, settings: &Settings) -> Result<(), Fault> {
    let new_json = serde_json::to_value(settings)?;
    let tx = storage.conn.transaction()?;
    let json = match stored_json(&tx)? {
        Some(text) => {
            let kept = storage.kept_settings.borrow();
            settings_merge::merged_json(&text, kept.as_ref(), &new_json)
        }
        None => new_json.clone(),
    };
    tx.execute(&WRITE_JSON_SQL, params![serde_json::to_string(&json)?])?;
    tx.commit()?;
    storage.kept_settings.replace(Some(new_json));
    Ok(())
}
