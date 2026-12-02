//! Audio directory traversal and platform-independent path normalization.

use std::fs;
use std::path::{Component, Path, PathBuf};

use oxysol_mst::SheetKind;

use super::error::MstError;

pub(super) const MANIFEST_FILE: &str = "manifest.toml";
pub(super) const MST_EXTENSION: &str = "mst";
pub(super) const MID_EXTENSION: &str = "mid";

const AUDIO_SUBDIR: &str = "audio";
const ASSETS_DIR: &str = "assets";
const EFFECT_FOLDER_COMPONENTS: usize = 2;

#[derive(Debug, Default)]
pub(super) struct AudioFiles {
    pub mst: Vec<PathBuf>,
    pub mid: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SoundIdentity {
    pub id: String,
    pub style: Option<String>,
    pub mid_rel: String,
}

pub(super) fn audio_dir(root: &Path) -> PathBuf {
    root.join(ASSETS_DIR).join(AUDIO_SUBDIR)
}

pub(super) fn manifest_path(root: &Path) -> PathBuf {
    audio_dir(root).join(MANIFEST_FILE)
}

pub(super) fn forward_slash_path(path: &Path) -> String {
    let mut parts = Vec::new();
    for component in path.components() {
        if let Component::Normal(segment) = component {
            parts.push(segment.to_string_lossy().into_owned());
        }
    }
    if parts.is_empty() {
        return path.to_string_lossy().replace('\\', "/");
    }
    parts.join("/")
}

pub(super) fn display_rel(base: &Path, path: &Path) -> String {
    match path.strip_prefix(base) {
        Ok(rel) => forward_slash_path(rel),
        Err(_) => forward_slash_path(path),
    }
}

pub(super) fn collect_audio_files(dir: &Path) -> Result<AudioFiles, MstError> {
    let mut files = AudioFiles::default();
    walk_dir(dir, &mut files)?;
    files.mst.sort();
    files.mid.sort();
    Ok(files)
}

fn walk_dir(dir: &Path, out: &mut AudioFiles) -> Result<(), MstError> {
    let entries = fs::read_dir(dir).map_err(|source| MstError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| MstError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        if path.is_dir() {
            walk_dir(&path, out)?;
        } else if path.is_file() {
            classify_file(path, out);
        }
    }
    Ok(())
}

fn classify_file(path: PathBuf, out: &mut AudioFiles) {
    let ext = path.extension().and_then(|e| e.to_str());
    if ext == Some(MST_EXTENSION) {
        out.mst.push(path);
    } else if ext == Some(MID_EXTENSION) {
        out.mid.push(path);
    }
}

pub(super) fn derive_sound_identity(
    audio_root: &Path,
    mst_path: &Path,
    kind: SheetKind,
) -> Result<SoundIdentity, &'static str> {
    let rel = mst_path
        .strip_prefix(audio_root)
        .map_err(|_| "sheet path is outside `assets/audio`")?;
    let stem = mst_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("sheet file name is not valid UTF-8")?;
    let mid_rel = forward_slash_path(&rel.with_extension(MID_EXTENSION));
    let style = if kind == SheetKind::Effect {
        Some(extract_effect_style(rel)?.to_owned())
    } else {
        None
    };
    Ok(SoundIdentity {
        id: stem.to_owned(),
        style,
        mid_rel,
    })
}

fn extract_effect_style(rel_path: &Path) -> Result<&str, &'static str> {
    let components: Vec<&str> = rel_path
        .components()
        .filter_map(|component| match component {
            Component::Normal(segment) => segment.to_str(),
            _ => None,
        })
        .collect();
    if components.len() != EFFECT_FOLDER_COMPONENTS {
        return Err("effect sheet must be inside a style folder `assets/audio/<style>/<id>.mst`");
    }
    Ok(components[0])
}
