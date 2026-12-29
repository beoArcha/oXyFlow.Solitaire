//! Diagnostics in `oxysol.log` and `oxysol.prev.log`: a plain-text `tracing` subscriber whose
//! writer keeps each of the two files within [`MAX_LOG_BYTES`].

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

use thiserror::Error;
use tracing::Level;
use tracing::subscriber::SetGlobalDefaultError;
use tracing_subscriber::fmt::MakeWriter;

use crate::paths::{AppPaths, PREV_LOG_FILE};

/// Environment variable that sets the log level: `error`, `warn`, `info`, `debug` or `trace`.
pub const LEVEL_VARIABLE: &str = "OXYSOL_LOG";

/// Environment variable that marks the child of a `--new-window` relaunch. Only [`RELAUNCH_VALUE`] counts.
pub const RELAUNCH_VARIABLE: &str = "OXYSOL_RELAUNCHED";

/// The value of [`RELAUNCH_VARIABLE`] that marks a relaunched child process.
pub const RELAUNCH_VALUE: &str = "1";

/// The size limit of each of `oxysol.log` and `oxysol.prev.log`, in bytes (512 KiB).
pub const MAX_LOG_BYTES: u64 = 512 * 1024;

/// The log could not be started. The application continues without it.
#[derive(Debug, Error)]
pub enum LoggingError {
    #[error("the log file cannot be opened")]
    Open(#[source] io::Error),
    #[error("a tracing subscriber is already installed")]
    Subscriber(#[source] SetGlobalDefaultError),
}

/// Whether this process was relaunched in a new window by the same run.
pub fn relaunched() -> bool {
    std::env::var(RELAUNCH_VARIABLE).is_ok_and(|value| value == RELAUNCH_VALUE)
}

/// The shared handle of the log writer for the subscriber and the panic hook.
#[derive(Clone)]
pub struct LogHandle {
    writer: Arc<Mutex<RotatingLogWriter>>,
    log_path: PathBuf,
}

impl LogHandle {
    fn new(writer: RotatingLogWriter, log_path: PathBuf) -> Self {
        Self {
            writer: Arc::new(Mutex::new(writer)),
            log_path,
        }
    }

    fn lock(&self) -> MutexGuard<'_, RotatingLogWriter> {
        self.writer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Writes one panic record without blocking if a thread already holds the writer.
    pub fn write_panic(&self, line: &str) {
        match self.writer.try_lock() {
            Ok(mut writer) => best_effort(&mut *writer, line),
            Err(TryLockError::Poisoned(poisoned)) => {
                let mut writer = poisoned.into_inner();
                best_effort(&mut *writer, line);
            }
            Err(TryLockError::WouldBlock) => append_directly(&self.log_path, line),
        }
    }
}

impl Write for LogHandle {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.lock().write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.lock().flush()
    }
}

/// The writer handle a `tracing` event holds while it formats one line.
pub struct LogWriterGuard<'a> {
    writer: MutexGuard<'a, RotatingLogWriter>,
}

impl Write for LogWriterGuard<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writer.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.writer.write_all(buf)
    }
}

impl<'a> MakeWriter<'a> for LogHandle {
    type Writer = LogWriterGuard<'a>;

    fn make_writer(&'a self) -> Self::Writer {
        LogWriterGuard {
            writer: self.lock(),
        }
    }
}

struct RotatingLogWriter {
    log_path: PathBuf,
    prev_path: PathBuf,
    file: Option<File>,
    written: u64,
    rotation_failed: bool,
}

impl RotatingLogWriter {
    fn open(log_path: PathBuf, prev_path: PathBuf) -> io::Result<Self> {
        let file = open_append(&log_path)?;
        let written = file.metadata()?.len();
        Ok(Self {
            log_path,
            prev_path,
            file: Some(file),
            written,
            rotation_failed: false,
        })
    }

    fn write_bytes(&mut self, buf: &[u8]) -> io::Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        let max = usize::try_from(MAX_LOG_BYTES).unwrap_or(usize::MAX);
        let limited = if buf.len() > max { &buf[..max] } else { buf };
        let length = limited.len() as u64;
        if self.written > 0 && self.written.saturating_add(length) > MAX_LOG_BYTES {
            self.rotate_before_write()?;
        }
        let file = self.present_file()?;
        file.write_all(limited)?;
        self.written = self.written.saturating_add(length);
        Ok(())
    }

    fn rotate_before_write(&mut self) -> io::Result<()> {
        if self.rotation_failed {
            return Ok(());
        }
        match self.rotate() {
            Ok(()) => Ok(()),
            Err(error) => {
                self.rotation_failed = true;
                let note = rotation_failure_line(&error);
                let file = self.present_file()?;
                file.write_all(note.as_bytes())?;
                self.written = self.written.saturating_add(note.len() as u64);
                Ok(())
            }
        }
    }

    fn rotate(&mut self) -> io::Result<()> {
        if let Some(file) = self.file.as_mut() {
            file.flush()?;
        }
        drop(self.file.take());
        match std::fs::rename(&self.log_path, &self.prev_path) {
            Ok(()) => {
                self.written = 0;
                self.file = Some(open_append(&self.log_path)?);
                Ok(())
            }
            Err(error) => match open_append(&self.log_path) {
                Ok(file) => {
                    self.file = Some(file);
                    Err(error)
                }
                Err(reopen_error) => {
                    self.file = None;
                    Err(io::Error::new(
                        error.kind(),
                        format!("{error}; the present log cannot be reopened: {reopen_error}"),
                    ))
                }
            },
        }
    }

    fn present_file(&mut self) -> io::Result<&mut File> {
        if self.file.is_none() {
            self.file = Some(open_append(&self.log_path)?);
        }
        self.file
            .as_mut()
            .ok_or_else(|| io::Error::other("the log file is not open"))
    }
}

impl Write for RotatingLogWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_bytes(buf)?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.file.as_mut() {
            Some(file) => file.flush(),
            None => Ok(()),
        }
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.write_bytes(buf)
    }
}

/// The UTC timestamp in the shape the `tracing` lines carry.
pub(crate) fn utc_timestamp() -> String {
    let now = time::OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
        now.microsecond()
    )
}

fn rotation_failure_line(error: &io::Error) -> String {
    format!(
        "{}  WARN oxysol::logging: the log cannot be moved to {PREV_LOG_FILE}: {error}\n",
        utc_timestamp()
    )
}

/// Opens the log of `paths` and installs the subscriber at `requested` (default `info`). With
/// `rotate`, a non-empty `oxysol.log` moves to `oxysol.prev.log` first.
pub fn start(
    paths: &AppPaths,
    requested: Option<&str>,
    rotate: bool,
) -> Result<LogHandle, LoggingError> {
    let log_path = paths.log_file();
    let prev_path = paths.prev_log_file();
    if let Some(dir) = log_path.parent() {
        std::fs::create_dir_all(dir).map_err(LoggingError::Open)?;
    }
    let rotation_error = if rotate {
        rotate_existing(&log_path, &prev_path).err()
    } else {
        None
    };
    let writer =
        RotatingLogWriter::open(log_path.clone(), prev_path).map_err(LoggingError::Open)?;
    let handle = LogHandle::new(writer, log_path);
    install(handle.clone(), requested)?;
    if let Some(error) = rotation_error {
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "the previous log cannot be moved aside; appending to the present log"
        );
    }
    Ok(handle)
}

fn rotate_existing(log_path: &Path, prev_path: &Path) -> io::Result<()> {
    match std::fs::metadata(log_path) {
        Ok(metadata) if metadata.len() > 0 => std::fs::rename(log_path, prev_path),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn open_append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

fn install(handle: LogHandle, requested: Option<&str>) -> Result<(), LoggingError> {
    let level = requested
        .and_then(|text| text.parse::<Level>().ok())
        .unwrap_or(Level::INFO);
    let subscriber = tracing_subscriber::fmt()
        .with_writer(handle)
        .with_ansi(false)
        .with_max_level(level)
        .finish();
    tracing::subscriber::set_global_default(subscriber).map_err(LoggingError::Subscriber)?;
    let rejected = requested.filter(|text| !text.is_empty() && text.parse::<Level>().is_err());
    if let Some(text) = rejected {
        tracing::warn!(value = text, "OXYSOL_LOG is not a log level, using info");
    }
    Ok(())
}

#[allow(
    clippy::let_underscore_must_use,
    reason = "a panic hook cannot report a failed write and must not panic again"
)]
fn best_effort(out: &mut impl Write, line: &str) {
    let _ = out.write_all(line.as_bytes());
}

#[allow(
    clippy::let_underscore_must_use,
    reason = "a panic hook cannot report a failed write and must not panic again"
)]
fn append_directly(path: &Path, line: &str) {
    let _ = open_append(path).and_then(|mut file| file.write_all(line.as_bytes()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_record_does_not_wait_for_a_writer_this_thread_holds() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let log = dir.path().join("oxysol.log");
        let writer = RotatingLogWriter::open(log.clone(), dir.path().join("oxysol.prev.log"))
            .expect("the log opens");
        let handle = LogHandle::new(writer, log.clone());
        let held = handle.lock();
        handle.write_panic("the record\n");
        drop(held);
        assert_eq!(
            std::fs::read_to_string(&log).expect("the log reads"),
            "the record\n"
        );
    }

    #[test]
    fn a_non_empty_log_moves_to_prev_at_start() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let log = dir.path().join("oxysol.log");
        let prev = dir.path().join("oxysol.prev.log");
        std::fs::write(&log, b"previous run\n").expect("the old log");
        std::fs::write(&prev, b"older run\n").expect("the older log");

        rotate_existing(&log, &prev).expect("the log rotates at start");

        assert!(!log.exists(), "the old log moved away");
        assert_eq!(
            std::fs::read(&prev).expect("the previous log reads"),
            b"previous run\n"
        );
    }

    #[test]
    fn an_empty_log_does_not_replace_the_previous_log() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let log = dir.path().join("oxysol.log");
        let prev = dir.path().join("oxysol.prev.log");
        std::fs::write(&log, b"").expect("the empty log");
        std::fs::write(&prev, b"older run\n").expect("the older log");

        rotate_existing(&log, &prev).expect("an empty log is left alone");

        assert_eq!(
            std::fs::read(&prev).expect("the previous log reads"),
            b"older run\n"
        );
        assert_eq!(
            std::fs::metadata(&log).expect("the empty log stays").len(),
            0
        );
    }

    #[test]
    fn writing_more_than_the_limit_keeps_each_file_within_the_limit() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let log = dir.path().join("oxysol.log");
        let prev = dir.path().join("oxysol.prev.log");
        let mut writer = RotatingLogWriter::open(log.clone(), prev.clone()).expect("the log opens");
        let line = vec![b'x'; 1000];
        for _ in 0..1100 {
            writer.write_all(&line).expect("the line writes");
        }

        let current = std::fs::metadata(&log).expect("the current log").len();
        let previous = std::fs::metadata(&prev).expect("the previous log").len();
        assert!(current <= MAX_LOG_BYTES, "current log was {current} bytes");
        assert!(
            previous <= MAX_LOG_BYTES,
            "previous log was {previous} bytes"
        );
        assert!(
            current + previous <= 2 * MAX_LOG_BYTES,
            "logs were {current} and {previous} bytes"
        );
    }

    #[test]
    fn a_single_long_line_is_cut_at_the_limit() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let log = dir.path().join("oxysol.log");
        let prev = dir.path().join("oxysol.prev.log");
        let mut writer = RotatingLogWriter::open(log.clone(), prev).expect("the log opens");
        let line = vec![b'y'; usize::try_from(MAX_LOG_BYTES).expect("the limit fits") + 100];
        writer.write_all(&line).expect("the long line writes");

        assert_eq!(
            std::fs::metadata(&log).expect("the current log").len(),
            MAX_LOG_BYTES
        );
    }

    #[test]
    fn a_failed_rotation_keeps_writing_to_the_present_log() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let log = dir.path().join("oxysol.log");
        let prev = dir.path().join("oxysol.prev.log");
        std::fs::create_dir(&prev).expect("a directory blocks the rename");
        let mut writer = RotatingLogWriter::open(log.clone(), prev.clone()).expect("the log opens");
        let first = vec![b'a'; usize::try_from(MAX_LOG_BYTES).expect("the limit fits") - 4];
        writer.write_all(&first).expect("the first block writes");
        writer
            .write_all(b"last line\n")
            .expect("the next line writes");

        let current = std::fs::read_to_string(&log).expect("the present log reads");
        assert!(
            current.contains("the log cannot be moved to oxysol.prev.log"),
            "log had {} bytes",
            current.len()
        );
        assert!(
            current.ends_with("last line\n"),
            "log had {} bytes",
            current.len()
        );
        assert!(
            prev.is_dir(),
            "the failed move left the previous path alone"
        );
    }
}
