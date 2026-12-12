//! Deterministic SVG rasterization with `resvg` and the embedded `oXySol Mono` font.

use std::io;
use std::sync::{Arc, OnceLock};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, FontdbResolver, fontdb};
use thiserror::Error;

/// Largest integer scale accepted for PNG output.
pub const MAX_SCALE: u32 = 4;

/// Largest number of pixels (width times height) of one PNG; a larger frame is refused before
/// its pixel buffer is allocated.
pub const MAX_PIXELS: u64 = 100_000_000;

const FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/oXySolMono-Regular.ttf");
const FONT_FAMILY: &str = "oXySol Mono";

static FONT_RESOLVER: OnceLock<FontdbResolver> = OnceLock::new();

/// Error while parsing an SVG or rasterizing it to pixels or PNG.
#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error("cannot parse the SVG of the frame")]
    Svg(#[source] usvg::Error),
    #[error("a {width}x{height} pixel image is too large (at most {max} pixels)", max = MAX_PIXELS)]
    Canvas { width: u32, height: u32 },
    #[error("cannot encode the PNG")]
    Encode(#[source] io::Error),
    #[error("cannot decode the PNG")]
    Decode(#[source] io::Error),
}

/// A rasterized frame: encoded PNG bytes and the pixel size of the image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Png {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// A premultiplied RGBA8 pixel canvas.
#[derive(Debug, Clone, PartialEq)]
pub struct Canvas(Pixmap);

impl Canvas {
    /// Width of the canvas in pixels.
    pub fn width(&self) -> u32 {
        self.0.width()
    }

    /// Height of the canvas in pixels.
    pub fn height(&self) -> u32 {
        self.0.height()
    }

    /// Raw premultiplied RGBA8 pixel bytes.
    pub fn data(&self) -> &[u8] {
        self.0.data()
    }

    /// Mutable access to raw premultiplied RGBA8 pixel bytes.
    pub fn data_mut(&mut self) -> &mut [u8] {
        self.0.data_mut()
    }

    /// Reads the RGBA channels of the pixel at `(x, y)`.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let index = (y * self.width() + x) as usize;
        let color = self.0.pixels()[index];
        [color.red(), color.green(), color.blue(), color.alpha()]
    }

    /// Encodes the canvas as PNG bytes.
    pub fn encode_png(&self) -> Result<Vec<u8>, SnapshotError> {
        self.0
            .encode_png()
            .map_err(|source| SnapshotError::Encode(io::Error::other(source)))
    }

    /// Decodes PNG bytes into a canvas.
    pub fn decode_png(bytes: &[u8]) -> Result<Self, SnapshotError> {
        Pixmap::decode_png(bytes)
            .map(Self)
            .map_err(|source| SnapshotError::Decode(io::Error::other(source)))
    }
}

/// A parsed SVG tree ready for deterministic rasterization.
pub struct SvgTree(usvg::Tree);

impl SvgTree {
    /// Parses an SVG string with the embedded font database.
    pub fn parse(svg: &str) -> Result<Self, SnapshotError> {
        usvg::Tree::from_str(svg, &usvg_options(), &usvg_resolvers())
            .map(Self)
            .map_err(SnapshotError::Svg)
    }

    /// Parses raw SVG bytes with the embedded font database.
    pub fn from_bytes(data: &[u8]) -> Result<Self, SnapshotError> {
        usvg::Tree::from_data(data, &usvg_options(), &usvg_resolvers())
            .map(Self)
            .map_err(SnapshotError::Svg)
    }

    /// Width and height of the parsed SVG canvas in SVG units.
    pub fn size(&self) -> (f32, f32) {
        let size = self.0.size();
        (size.width(), size.height())
    }

    /// Rasterizes the SVG scaled by an integer factor into a [`Canvas`].
    pub fn render_scaled(&self, scale: u32) -> Result<Canvas, SnapshotError> {
        let size = self.0.size();
        let width = scaled_pixels(size.width(), scale);
        let height = scaled_pixels(size.height(), scale);
        let zoom = scale as f32;
        render_with_transform(&self.0, width, height, Transform::from_scale(zoom, zoom))
    }

    /// Rasterizes the SVG stretched to an exact `width × height` pixel [`Canvas`].
    pub fn render_size(&self, width: u32, height: u32) -> Result<Canvas, SnapshotError> {
        let size = self.0.size();
        let transform =
            Transform::from_scale(width as f32 / size.width(), height as f32 / size.height());
        render_with_transform(&self.0, width, height, transform)
    }
}

/// Rasterizes `svg` at an integer `scale` (1 to [`MAX_SCALE`]) into a PNG.
pub fn png_of(svg: &str, scale: u32) -> Result<Png, SnapshotError> {
    let canvas = SvgTree::parse(svg)?.render_scaled(scale)?;
    let bytes = canvas.encode_png()?;
    Ok(Png {
        bytes,
        width: canvas.width(),
        height: canvas.height(),
    })
}

/// Rejects canvas dimensions that exceed [`MAX_PIXELS`] before allocating pixel memory.
pub fn check_canvas(width: u32, height: u32) -> Result<(), SnapshotError> {
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        Err(SnapshotError::Canvas { width, height })
    } else {
        Ok(())
    }
}

fn render_with_transform(
    tree: &usvg::Tree,
    width: u32,
    height: u32,
    transform: Transform,
) -> Result<Canvas, SnapshotError> {
    check_canvas(width, height)?;
    let mut pixmap = Pixmap::new(width, height).ok_or(SnapshotError::Canvas { width, height })?;
    resvg::render(tree, transform, &mut pixmap.as_mut());
    Ok(Canvas(pixmap))
}

fn usvg_options() -> usvg::Options {
    usvg::Options {
        font_family: FONT_FAMILY.to_owned(),
        ..usvg::Options::default()
    }
}

fn usvg_resolvers() -> usvg::Resolvers<'static> {
    usvg::Resolvers {
        font: font_resolver(),
        ..usvg::Resolvers::default()
    }
}

fn font_resolver() -> &'static FontdbResolver {
    FONT_RESOLVER.get_or_init(|| FontdbResolver::new(font_database))
}

fn font_database() -> Arc<fontdb::Database> {
    let mut database = fontdb::Database::new();
    database.load_font_data(FONT_BYTES.to_vec());
    database.set_serif_family(FONT_FAMILY);
    database.set_sans_serif_family(FONT_FAMILY);
    database.set_monospace_family(FONT_FAMILY);
    Arc::new(database)
}

fn scaled_pixels(value: f32, scale: u32) -> u32 {
    (value * scale as f32).round() as u32
}
