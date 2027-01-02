//! Writes the frame of a command to the image files named in its `capture` fields.

use std::path::{Path, PathBuf, absolute};

use oxysol_tui::Headless;

use serde::Serialize;

use crate::snapshot::View;

use super::ProtocolError;
use super::export;
use super::images::{self, ImageError, MAX_SCALE};
use super::protocol::CaptureArgs;

const DEFAULT_SCALE: u32 = 1;
const MIN_SCALE: u32 = 1;

/// Format of an image file written by `capture` or `snapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ImageFormat {
    Svg,
    Png,
}

/// One image file written for the current frame; `width` and `height` are in pixels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImageInfo {
    pub path: String,
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
}

/// The game export to write beside the pictures of the current frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonRequest {
    pub path: String,
    pub view: View,
}

/// The files written for the current frame: its pictures and, when asked, its export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenFrame {
    pub images: Vec<ImageInfo>,
    pub json: Option<String>,
}

/// Refuses a scale outside `1..=MAX_SCALE` before the command runs.
pub fn validate(capture: Option<&CaptureArgs>) -> Result<(), ProtocolError> {
    validate_scale(capture.and_then(|args| args.scale))
}

/// Refuses a PNG scale outside `1..=MAX_SCALE`; a missing scale is the default.
pub fn validate_scale(scale: Option<u32>) -> Result<(), ProtocolError> {
    let Some(scale) = scale else {
        return Ok(());
    };
    if (MIN_SCALE..=MAX_SCALE).contains(&scale) {
        Ok(())
    } else {
        Err(ProtocolError::InvalidScale { scale })
    }
}

/// Writes the current frame to every file `capture` names, then the export `json`
/// asks for, and describes the files written. Two outputs in one file and an export
/// without a game are refused before any file is written; a failed later write
/// leaves the files written before it.
pub fn write_frame(
    headless: &Headless,
    capture: Option<&CaptureArgs>,
    json: Option<&JsonRequest>,
    pointer: Option<(u16, u16)>,
) -> Result<WrittenFrame, ProtocolError> {
    let mut written = WrittenFrame {
        images: Vec::new(),
        json: None,
    };
    refuse_shared_file(capture, json)?;
    let export_text = match json {
        Some(request) => Some(export::text(headless, request.view)?),
        None => None,
    };
    if let Some(capture) = capture
        && (capture.svg_path.is_some() || capture.png_path.is_some())
    {
        let mark = capture.pointer.then_some(pointer).flatten();
        let svg = images::svg_of(headless, mark);
        let (svg_width, svg_height) = images::svg_size(headless);
        if let Some(path) = &capture.svg_path {
            let path = resolve(path)?;
            images::write_atomic(&path, svg.as_bytes())?;
            written
                .images
                .push(info(&path, ImageFormat::Svg, svg_width, svg_height));
        }
        if let Some(path) = &capture.png_path {
            let scale = capture.scale.unwrap_or(DEFAULT_SCALE);
            let png = images::png_of(&svg, scale)?;
            let path = resolve(path)?;
            images::write_atomic(&path, &png.bytes)?;
            written
                .images
                .push(info(&path, ImageFormat::Png, png.width, png.height));
        }
    }
    if let (Some(request), Some(text)) = (json, export_text) {
        let path = resolve(&request.path)?;
        images::write_atomic(&path, text.as_bytes())?;
        written.json = Some(path.to_string_lossy().into_owned());
    }
    Ok(written)
}

/// Writes an arbitrary buffer as SVG and/or PNG using `colors` (`(fg, bg)`).
pub fn write_buffer(
    buffer: &oxysol_snapshot::Buffer,
    colors: ([u8; 3], [u8; 3]),
    svg_path: Option<&str>,
    png_path: Option<&str>,
    scale: Option<u32>,
) -> Result<Vec<ImageInfo>, ProtocolError> {
    let capture = CaptureArgs {
        svg_path: svg_path.map(str::to_owned),
        png_path: png_path.map(str::to_owned),
        scale,
        pointer: false,
    };
    refuse_shared_file(Some(&capture), None)?;
    let mut written = Vec::new();
    let svg = images::svg_of_buffer(buffer, colors.0, colors.1);
    let (svg_width, svg_height) = images::svg_size_of(buffer);
    if let Some(path) = svg_path {
        let path = resolve(path)?;
        images::write_atomic(&path, svg.as_bytes())?;
        written.push(info(&path, ImageFormat::Svg, svg_width, svg_height));
    }
    if let Some(path) = png_path {
        let scale = scale.unwrap_or(DEFAULT_SCALE);
        let png = images::png_of(&svg, scale)?;
        let path = resolve(path)?;
        images::write_atomic(&path, &png.bytes)?;
        written.push(info(&path, ImageFormat::Png, png.width, png.height));
    }
    Ok(written)
}

/// Two outputs in one file would leave only the last of them, so they are refused.
fn refuse_shared_file(
    capture: Option<&CaptureArgs>,
    json: Option<&JsonRequest>,
) -> Result<(), ProtocolError> {
    let pictures = capture
        .into_iter()
        .flat_map(|args| [args.svg_path.as_deref(), args.png_path.as_deref()]);
    let export = json.map(|request| request.path.as_str());
    let mut seen = Vec::new();
    for path in pictures.chain([export]).flatten() {
        let path = resolve(path)?;
        if seen.contains(&path) {
            return Err(ProtocolError::SameOutputFile(path.display().to_string()));
        }
        seen.push(path);
    }
    Ok(())
}

fn resolve(path: &str) -> Result<PathBuf, ProtocolError> {
    absolute(path).map_err(|source| {
        ProtocolError::Image(ImageError::Write {
            path: PathBuf::from(path),
            source,
        })
    })
}

fn info(path: &Path, format: ImageFormat, width: u32, height: u32) -> ImageInfo {
    ImageInfo {
        path: path.to_string_lossy().into_owned(),
        format,
        width,
        height,
    }
}
