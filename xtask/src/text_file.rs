//! Line-ending-preserving comparison for generated text files.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

/// Reads `path` and returns the bytes to write for `fresh` when the file is missing or differs
/// apart from line endings, keeping CRLF if the existing file uses CRLF.
/// Returns `Ok(None)` when the existing text already matches `fresh`.
pub(crate) fn text_bytes_to_write(path: &Path, fresh: &str) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(existing) => Ok(changed_text_bytes(&existing, fresh)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Some(fresh.as_bytes().to_vec())),
        Err(err) => Err(err),
    }
}

fn changed_text_bytes(existing: &[u8], fresh: &str) -> Option<Vec<u8>> {
    let Ok(existing_text) = std::str::from_utf8(existing) else {
        return Some(fresh.as_bytes().to_vec());
    };
    let normalized_existing = existing_text.replace("\r\n", "\n");
    let normalized_fresh = fresh.replace("\r\n", "\n");
    if normalized_existing == normalized_fresh {
        return None;
    }
    if existing_text.contains("\r\n") {
        Some(normalized_fresh.replace('\n', "\r\n").into_bytes())
    } else {
        Some(normalized_fresh.into_bytes())
    }
}
