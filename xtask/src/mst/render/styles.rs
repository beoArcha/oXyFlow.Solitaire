//! Sound style discovery and parsing for `mst render`.

use std::fs;
use std::path::{Path, PathBuf};

use oxysol_audio::Style;
use oxysol_music::Kit;

use super::super::error::MstError;
use super::super::scan::audio_dir;

const STYLE_FILE: &str = "style.toml";
const SHARED_DIRS: [&str; 2] = ["music", "win"];

#[derive(Debug, Clone)]
pub(in super::super) struct LoadedStyle {
    pub id: String,
    pub kit: Kit,
}

pub(in super::super) fn load_styles(
    root: &Path,
    filter: Option<&str>,
) -> Result<Vec<LoadedStyle>, MstError> {
    let audio_root = audio_dir(root);
    let dirs = collect_style_dirs(&audio_root)?;
    if dirs.is_empty() {
        return Err(MstError::NoStyles { path: audio_root });
    }
    let available: Vec<String> = dirs
        .iter()
        .filter_map(|dir| dir.file_name().and_then(|n| n.to_str()).map(str::to_owned))
        .collect();
    if let Some(wanted) = filter
        && !available.iter().any(|id| id == wanted)
    {
        return Err(MstError::UnknownStyle {
            id: wanted.to_owned(),
            available,
        });
    }

    let mut styles = Vec::new();
    for dir in dirs {
        let Some(id) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if filter.is_some_and(|wanted| wanted != id) {
            continue;
        }
        let style_path = dir.join(STYLE_FILE);
        let text = fs::read_to_string(&style_path).map_err(|source| MstError::Io {
            path: style_path.clone(),
            source,
        })?;
        let parsed = Style::parse(&text).map_err(|source| MstError::Style {
            path: style_path,
            source,
        })?;
        styles.push(LoadedStyle {
            id: id.to_owned(),
            kit: parsed.kit,
        });
    }
    Ok(styles)
}

fn collect_style_dirs(audio_root: &Path) -> Result<Vec<PathBuf>, MstError> {
    let entries = fs::read_dir(audio_root).map_err(|source| MstError::Io {
        path: audio_root.to_path_buf(),
        source,
    })?;
    let mut dirs = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|source| MstError::Io {
                path: audio_root.to_path_buf(),
                source,
            })?
            .path();
        let name = path.file_name().and_then(|n| n.to_str());
        if path.is_dir()
            && !name.is_some_and(|dir| SHARED_DIRS.contains(&dir))
            && path.join(STYLE_FILE).is_file()
        {
            dirs.push(path);
        }
    }
    dirs.sort();
    Ok(dirs)
}
