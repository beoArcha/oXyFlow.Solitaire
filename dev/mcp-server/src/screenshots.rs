//! Temporary screenshot and film-strip files for the capture tools.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;
use tempfile::TempDir;

use crate::answers::{bridge_result, error_response, error_result, response_is_ok};

/// The only screenshot format the tools support.
pub(crate) const PNG_FORMAT: &str = "png";

/// Prefix of the random screenshot folder name created by `tempfile`.
const SCREENSHOT_FOLDER_PREFIX: &str = "oxysol-mcp-";

/// The MIME type of a captured PNG.
const PNG_MIME_TYPE: &str = "image/png";

#[derive(Clone)]
pub(crate) struct Screenshots {
    counter: Rc<Cell<usize>>,
    folder: Rc<RefCell<Option<TempDir>>>,
}

impl Screenshots {
    pub(crate) fn new() -> Self {
        Self {
            counter: Rc::new(Cell::new(0)),
            folder: Rc::new(RefCell::new(None)),
        }
    }

    pub(crate) fn folder(&self) -> Rc<RefCell<Option<TempDir>>> {
        Rc::clone(&self.folder)
    }

    pub(crate) fn next_screenshot_path(&self) -> Result<PathBuf, String> {
        let folder = self.ensure_folder()?;
        let number = self.counter.get() + 1;
        self.counter.set(number);
        Ok(folder.join(format!("screenshot-{number}.png")))
    }

    pub(crate) fn next_strip_paths(&self) -> Result<(PathBuf, PathBuf), String> {
        let folder = self.ensure_folder()?;
        let number = self.counter.get() + 1;
        self.counter.set(number);
        Ok((
            folder.join(format!("win-strip-{number}.svg")),
            folder.join(format!("win-strip-{number}.png")),
        ))
    }

    pub(crate) fn png_image_result(
        &self,
        response: Value,
        fallback_path: PathBuf,
    ) -> CallToolResult {
        if !response_is_ok(&response) {
            return error_result(response);
        }
        let written = response
            .get("images")
            .and_then(Value::as_array)
            .and_then(|images| {
                images
                    .iter()
                    .find(|img| img.get("format").and_then(Value::as_str) == Some(PNG_FORMAT))
                    .or_else(|| images.first())
            })
            .and_then(|image| image.get("path"))
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or(fallback_path);
        let png_bytes = match std::fs::read(&written) {
            Ok(bytes) => bytes,
            Err(err) => {
                return error_result(error_response(&format!(
                    "cannot read the captured PNG at {}: {err}",
                    written.display()
                )));
            }
        };
        let mut result = bridge_result(response);
        result.content.push(ContentBlock::image(
            BASE64_STANDARD.encode(png_bytes),
            PNG_MIME_TYPE,
        ));
        result
    }

    fn ensure_folder(&self) -> Result<PathBuf, String> {
        let mut slot = self.folder.borrow_mut();
        if slot.is_none() {
            let created = tempfile::Builder::new()
                .prefix(SCREENSHOT_FOLDER_PREFIX)
                .tempdir()
                .map_err(|err| format!("cannot create a screenshot folder: {err}"))?;
            *slot = Some(created);
        }
        match slot.as_ref() {
            Some(dir) => Ok(dir.path().to_path_buf()),
            None => Err("cannot create a screenshot folder in the temp directory".to_owned()),
        }
    }
}
