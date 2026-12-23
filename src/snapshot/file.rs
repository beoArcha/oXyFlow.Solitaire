//! The export as a file (P8-40): the exporter the game uses, the name from the game, the date and
//! the time, and a new file for every export, so an earlier one is never overwritten. The date and
//! the time are the wall clock in the zone the binary read at startup: the TUI has no clock but the
//! game's one.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use oxysol_tui::{ExportError, ExportFormat, ExportRequest, Exporter, Zone};
use time::{OffsetDateTime, UtcOffset};

use super::export;
/// The folder of the exports, beside the database.
const FOLDER: &str = "snapshots";

/// How many names of one second are tried before the export gives up.
const NAME_ATTEMPTS: u32 = 100;

/// The seconds of one minute, for the zone offset of the name.
const SECONDS_PER_MINUTE: i32 = 60;

/// The exporter the game uses: the pure export written into `snapshots/` beside the database.
pub struct FileExporter {
    folder: PathBuf,
    zone: Zone,
}

impl FileExporter {
    /// An exporter that writes into `snapshots` under `data_dir`, in the zone of the history.
    pub fn new(data_dir: &Path, zone: Zone) -> Self {
        Self {
            folder: data_dir.join(FOLDER),
            zone,
        }
    }
}

impl Exporter for FileExporter {
    fn export(&mut self, request: ExportRequest<'_>) -> Result<String, ExportError> {
        let text = export(
            request.session,
            request.view,
            request.format,
            request.elapsed_seconds,
        )
        .map_err(|error| ExportError::Io(std::io::Error::other(error)))?;
        let game = request.session.variant().spec().name;
        write(
            &self.folder,
            game,
            now(self.zone),
            extension(request.format),
            &text,
        )
    }
}

/// The file extension of a format.
const fn extension(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Json => "json",
        ExportFormat::Toml => "toml",
    }
}

/// The moment of the name: UTC from the system clock, shown in the zone of the history.
fn now(zone: Zone) -> OffsetDateTime {
    let seconds = zone.minutes().saturating_mul(SECONDS_PER_MINUTE);
    let offset = UtcOffset::from_whole_seconds(seconds).unwrap_or(UtcOffset::UTC);
    OffsetDateTime::now_utc().to_offset(offset)
}

/// The name of an export: `<game>-<YYYYMMDD>-<HHMMSS>.<extension>`, or the same with `-2`, `-3`, …
/// before the extension when the plain name is taken.
fn file_name(game: &str, at: OffsetDateTime, extension: &str) -> String {
    format!(
        "{game}-{:04}{:02}{:02}-{:02}{:02}{:02}.{extension}",
        at.year(),
        u8::from(at.month()),
        at.day(),
        at.hour(),
        at.minute(),
        at.second()
    )
}

/// Writes `text` as a new file of `game` in `folder` and returns the name written. A file that
/// already exists is never touched; a file this call created and could not finish is removed.
fn write(
    folder: &Path,
    game: &str,
    at: OffsetDateTime,
    extension: &str,
    text: &str,
) -> Result<String, ExportError> {
    fs::create_dir_all(folder)?;
    let plain = file_name(game, at, extension);
    for attempt in 1..=NAME_ATTEMPTS {
        let name = match attempt {
            1 => plain.clone(),
            _ => numbered(&plain, attempt),
        };
        let path = folder.join(&name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return finish(file, path, text).map(|()| name),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(ExportError::Io(error)),
        }
    }
    Err(ExportError::NoFreeName)
}

/// `name` with `-<attempt>` before its extension.
fn numbered(name: &str, attempt: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, extension)) => format!("{stem}-{attempt}.{extension}"),
        None => format!("{name}-{attempt}"),
    }
}

/// Writes the text into the file just created. A failure removes that file, so no broken export
/// stays beside the good ones, and logs a removal that fails too.
fn finish(mut file: File, path: PathBuf, text: &str) -> Result<(), ExportError> {
    if let Err(error) = file.write_all(text.as_bytes()) {
        drop(file);
        remove_leftover(&path);
        return Err(ExportError::Io(error));
    }
    Ok(())
}

fn remove_leftover(path: &Path) {
    if let Err(source) = fs::remove_file(path)
        && source.kind() != ErrorKind::NotFound
    {
        tracing::warn!(
            path = %crate::paths::file_name(path),
            error = &source as &dyn std::error::Error,
            "cannot remove a broken export"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-12 10:15:30 UTC.
    const AT_SECONDS: i64 = 1_797_070_530;

    fn at() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(AT_SECONDS).expect("the test moment is valid")
    }

    fn temp() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("temporary folder");
        let folder = dir.path().join(FOLDER);
        (dir, folder)
    }

    #[test]
    fn the_name_is_the_game_the_date_and_the_time() {
        assert_eq!(
            file_name("klondike_one", at(), "json"),
            "klondike_one-20261212-101530.json"
        );
        assert_eq!(
            file_name("scorpion_three_blind_mice", at(), "toml"),
            "scorpion_three_blind_mice-20261212-101530.toml"
        );
    }

    #[test]
    fn the_local_zone_moves_the_name_but_never_the_game() {
        let zone = Zone::Local { minutes: 60 };
        let local = now(zone);
        assert_eq!(local.offset().whole_minutes(), 60);
        assert!(file_name("golf", local, "json").starts_with("golf-"));
    }

    #[test]
    fn an_export_writes_its_text_into_a_fresh_file_of_its_folder() {
        let (_dir, folder) = temp();
        let name = write(&folder, "golf", at(), "json", "{\n}\n").expect("written");
        assert_eq!(name, "golf-20261212-101530.json");
        let path = folder.join(&name);
        assert_eq!(fs::read_to_string(&path).expect("read"), "{\n}\n");
    }

    #[test]
    fn a_second_export_in_the_same_second_never_overwrites_the_first() {
        let (_dir, folder) = temp();
        let first = write(&folder, "golf", at(), "json", "one").expect("first");
        let second = write(&folder, "golf", at(), "json", "two").expect("second");
        assert_ne!(first, second);
        assert_eq!(second, "golf-20261212-101530-2.json");
        assert_eq!(
            fs::read_to_string(folder.join(&first)).expect("first kept"),
            "one"
        );
        assert_eq!(
            fs::read_to_string(folder.join(&second)).expect("second"),
            "two"
        );
    }

    #[test]
    fn every_name_of_a_second_is_used_once_and_then_the_export_gives_up() {
        let (_dir, folder) = temp();
        for attempt in 1..=NAME_ATTEMPTS {
            let name = write(&folder, "golf", at(), "json", "x").expect("a free name");
            let expected = if attempt == 1 {
                "golf-20261212-101530.json".to_owned()
            } else {
                numbered("golf-20261212-101530.json", attempt)
            };
            assert_eq!(name, expected);
        }
        assert!(matches!(
            write(&folder, "golf", at(), "json", "x"),
            Err(ExportError::NoFreeName)
        ));
    }

    #[test]
    fn a_folder_that_cannot_be_created_is_an_error_and_changes_nothing() {
        let dir = tempfile::tempdir().expect("temporary folder");
        let blocker = dir.path().join(FOLDER);
        fs::write(&blocker, "a file where the folder should be").expect("blocker");
        let result = write(&blocker, "golf", at(), "json", "{}");
        assert!(matches!(result, Err(ExportError::Io(_))), "{result:?}");
        assert_eq!(
            fs::read_to_string(&blocker).expect("blocker kept"),
            "a file where the folder should be"
        );
    }
}
