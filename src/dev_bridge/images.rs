//! SVG and PNG images of a bridge frame, delegating rendering and rasterization to
//! `oxysol-snapshot` and writing each file atomically.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use oxysol_snapshot::{CELL_HEIGHT, CELL_WIDTH, Options, SnapshotError, render};
use oxysol_tui::Headless;
use thiserror::Error;

pub use oxysol_snapshot::{MAX_SCALE, Png};

const TEMP_PREFIX: &str = ".";
const TEMP_SUFFIX: &str = ".tmp";
const UNKNOWN_FILE_STEM: &str = "image";

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Error while rendering or writing a frame image.
#[derive(Debug, Error)]
pub enum ImageError {
    #[error(transparent)]
    Snapshot(#[from] SnapshotError),
    #[error("`{path}` has no file name")]
    NoFileName { path: PathBuf },
    #[error("the folder of `{path}` does not exist")]
    MissingFolder { path: PathBuf },
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// SVG of the current frame, drawn with the theme and colors of the session, with an optional
/// pointer outline on `(column, row)`.
/// A cell outside the frame draws no outline.
pub fn svg_of(headless: &Headless, pointer: Option<(u16, u16)>) -> String {
    let (fg, bg) = headless.theme().default_rgb();
    let options = Options::default().with_colors(fg, bg).with_pointer(pointer);
    render(headless.buffer(), &options)
}

/// SVG of an arbitrary Ratatui buffer using explicit default foreground and background colors.
pub fn svg_of_buffer(buffer: &oxysol_snapshot::Buffer, fg: [u8; 3], bg: [u8; 3]) -> String {
    let options = Options::default().with_colors(fg, bg);
    render(buffer, &options)
}

/// Pixel size of the SVG of the current frame (its `viewBox`): cell size times grid size.
pub fn svg_size(headless: &Headless) -> (u32, u32) {
    svg_size_of(headless.buffer())
}

/// Pixel size of the SVG of `buffer` (its `viewBox`): cell size times grid size.
pub fn svg_size_of(buffer: &oxysol_snapshot::Buffer) -> (u32, u32) {
    let area = buffer.area;
    (
        u32::from(area.width) * CELL_WIDTH,
        u32::from(area.height) * CELL_HEIGHT,
    )
}

/// Rasterizes `svg` at an integer `scale` (1 to [`MAX_SCALE`]) into a PNG.
pub fn png_of(svg: &str, scale: u32) -> Result<Png, ImageError> {
    Ok(oxysol_snapshot::png_of(svg, scale)?)
}

/// Writes `bytes` to `path` through a temporary file in the same folder, then renames it over
/// `path`. The path must name a file in an existing folder, which is checked before anything is
/// written; on failure no temporary file is left behind.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), ImageError> {
    if path.file_name().is_none() {
        return Err(ImageError::NoFileName {
            path: path.to_path_buf(),
        });
    }
    if !folder_of(path).is_dir() {
        return Err(ImageError::MissingFolder {
            path: path.to_path_buf(),
        });
    }
    let temp = temp_path_for(path);
    let mut file = create_new(&temp).map_err(|source| write_error(path, source))?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let renamed = written.and_then(|()| fs::rename(&temp, path));
    match renamed {
        Ok(()) => Ok(()),
        Err(source) => {
            remove_leftover(&temp);
            Err(write_error(path, source))
        }
    }
}

fn folder_of(path: &Path) -> &Path {
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    }
}

fn temp_path_for(path: &Path) -> PathBuf {
    let stem = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(UNKNOWN_FILE_STEM);
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let name = format!(
        "{TEMP_PREFIX}{stem}.{}.{sequence}{TEMP_SUFFIX}",
        std::process::id()
    );
    path.with_file_name(name)
}

fn create_new(path: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

fn remove_leftover(temp: &Path) {
    if let Err(source) = fs::remove_file(temp)
        && source.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(
            path = %crate::paths::file_name(temp),
            error = &source as &dyn std::error::Error,
            "cannot remove temporary image file"
        );
    }
}

fn write_error(path: &Path, source: io::Error) -> ImageError {
    ImageError::Write {
        path: path.to_path_buf(),
        source,
    }
}
