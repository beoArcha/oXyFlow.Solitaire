//! Deterministic `SHA256SUMS` generation for release directories.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::{ReleaseError, ensure_parent_dir, io_error};

pub const SUMS_FILE_NAME: &str = "SHA256SUMS";
const READ_BUFFER_BYTES: usize = 64 * 1024;

pub fn write_sums(dir: &Path, out: Option<&Path>) -> Result<PathBuf, ReleaseError> {
    let out_path = out
        .map(Path::to_path_buf)
        .unwrap_or_else(|| dir.join(SUMS_FILE_NAME));
    let content = compute_sums(dir, Some(&out_path))?;
    ensure_parent_dir(&out_path)?;
    fs::write(&out_path, content).map_err(|source| io_error(&out_path, source))?;
    Ok(out_path)
}

pub fn compute_sums(dir: &Path, exclude: Option<&Path>) -> Result<String, ReleaseError> {
    let excluded = exclude.and_then(|path| fs::canonicalize(path).ok());
    let mut entries = collect_files(dir, excluded.as_deref())?;
    if entries.is_empty() {
        return Err(ReleaseError::NoFilesToSum {
            dir: dir.to_path_buf(),
        });
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let mut text = String::new();
    for (file_name, path) in entries {
        let digest = sha256_file_hex(&path)?;
        text.push_str(&format!("{digest}  {file_name}\n"));
    }
    Ok(text)
}

fn collect_files(
    dir: &Path,
    excluded: Option<&Path>,
) -> Result<Vec<(String, PathBuf)>, ReleaseError> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|source| io_error(dir, source))? {
        let entry = entry.map_err(|source| io_error(dir, source))?;
        let path = entry.path();
        if !path.is_file() || is_excluded(&path, excluded) {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name == SUMS_FILE_NAME {
            continue;
        }
        files.push((name, path));
    }
    Ok(files)
}

fn is_excluded(path: &Path, excluded: Option<&Path>) -> bool {
    let Some(excluded) = excluded else {
        return false;
    };
    fs::canonicalize(path).ok().as_deref() == Some(excluded)
}

fn sha256_file_hex(path: &Path) -> Result<String, ReleaseError> {
    let mut file = File::open(path).map_err(|source| io_error(path, source))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; READ_BUFFER_BYTES];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|source| io_error(path, source))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(to_lower_hex(&hasher.finalize()))
}

#[cfg(test)]
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    to_lower_hex(&hasher.finalize())
}

fn to_lower_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
