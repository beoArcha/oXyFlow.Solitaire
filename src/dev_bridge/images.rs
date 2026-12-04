//! SVG and PNG images of a bridge frame. The PNG is rasterized by `resvg` with the embedded font
//! only, so the same frame gives the same pixels on every system.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use oxysol_tui::Headless;
use oxysol_tui::headless::svg::{CELL_HEIGHT, CELL_WIDTH, Options, render};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, fontdb};
use thiserror::Error;

/// Largest integer scale accepted for PNG output.
pub const MAX_SCALE: u32 = 4;

/// Largest number of pixels (width times height) of one PNG; a larger frame is refused before
/// its pixel buffer is allocated.
pub const MAX_PIXELS: u64 = 100_000_000;

const FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/oXySolMono-Regular.ttf");
const FONT_FAMILY: &str = "oXySol Mono";
const TEMP_PREFIX: &str = ".";
const TEMP_SUFFIX: &str = ".tmp";
const UNKNOWN_FILE_STEM: &str = "image";

static FONT_DATABASE: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Error while rendering or writing a frame image.
#[derive(Debug, Error)]
pub enum ImageError {
    #[error("cannot parse the SVG of the frame")]
    Svg(#[source] usvg::Error),
    #[error("a {width}x{height} pixel image is too large (at most {max} pixels)", max = MAX_PIXELS)]
    Canvas { width: u32, height: u32 },
    #[error("`{path}` has no file name")]
    NoFileName { path: PathBuf },
    #[error("the folder of `{path}` does not exist")]
    MissingFolder { path: PathBuf },
    #[error("cannot encode the PNG")]
    Encode(#[source] io::Error),
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// A rasterized frame: encoded PNG bytes and the pixel size of the image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Png {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// SVG of the current frame, drawn with the theme and colors of the session.
pub fn svg_of(headless: &Headless) -> String {
    let options = Options::default().with_theme(headless.theme());
    render(headless.buffer(), &options)
}

/// Pixel size of the SVG of the current frame (its `viewBox`): cell size times grid size.
pub fn svg_size(headless: &Headless) -> (u32, u32) {
    let area = headless.buffer().area;
    (
        u32::from(area.width) * CELL_WIDTH,
        u32::from(area.height) * CELL_HEIGHT,
    )
}

/// Rasterizes `svg` at an integer `scale` (1 to [`MAX_SCALE`]) into a PNG.
pub fn png_of(svg: &str, scale: u32) -> Result<Png, ImageError> {
    let options = usvg::Options {
        font_family: FONT_FAMILY.to_owned(),
        fontdb: font_database(),
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_str(svg, &options).map_err(ImageError::Svg)?;
    let size = tree.size();
    let width = scaled_pixels(size.width(), scale);
    let height = scaled_pixels(size.height(), scale);
    check_canvas(width, height)?;
    let mut pixmap = Pixmap::new(width, height).ok_or(ImageError::Canvas { width, height })?;
    let zoom = scale as f32;
    resvg::render(
        &tree,
        Transform::from_scale(zoom, zoom),
        &mut pixmap.as_mut(),
    );
    let bytes = pixmap
        .encode_png()
        .map_err(|source| ImageError::Encode(io::Error::other(source)))?;
    Ok(Png {
        bytes,
        width,
        height,
    })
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

fn font_database() -> Arc<fontdb::Database> {
    Arc::clone(FONT_DATABASE.get_or_init(|| {
        let mut database = fontdb::Database::new();
        database.load_font_data(FONT_BYTES.to_vec());
        database.set_serif_family(FONT_FAMILY);
        database.set_sans_serif_family(FONT_FAMILY);
        database.set_monospace_family(FONT_FAMILY);
        Arc::new(database)
    }))
}

fn scaled_pixels(value: f32, scale: u32) -> u32 {
    (value * scale as f32).round() as u32
}

pub(super) fn check_canvas(width: u32, height: u32) -> Result<(), ImageError> {
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        Err(ImageError::Canvas { width, height })
    } else {
        Ok(())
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
        tracing::warn!(path = %temp.display(), error = %source, "cannot remove temporary image file");
    }
}

fn write_error(path: &Path, source: io::Error) -> ImageError {
    ImageError::Write {
        path: path.to_path_buf(),
        source,
    }
}
