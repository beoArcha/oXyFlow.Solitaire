//! Style loading and MIDI path/sequence helpers for [`super::manifest`].

use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path};
use std::sync::Arc;

use oxysol_music::Sequence;

use super::error::LibraryError;
use super::manifest::LoadedStyle;
use super::{StyleAsset, StyleInfo};
use crate::style::Style;

const MIDI_EXTENSION: &str = "mid";

pub(super) fn load_styles(
    raw_styles: &[StyleAsset<'_>],
) -> Result<(Vec<LoadedStyle>, BTreeMap<String, usize>), LibraryError> {
    if raw_styles.is_empty() {
        return Err(LibraryError::NoStyles);
    }
    let mut styles = Vec::with_capacity(raw_styles.len());
    let mut style_index = BTreeMap::new();
    for asset in raw_styles {
        let id = asset.id.trim().to_owned();
        if id.is_empty() {
            return Err(LibraryError::EmptyStyleId);
        }
        if style_index.contains_key(&id) {
            return Err(LibraryError::DuplicateStyle { style: id });
        }
        let parsed = Style::parse(asset.toml).map_err(|source| LibraryError::StyleParse {
            style: id.clone(),
            source,
        })?;
        let name = parsed.name.unwrap_or_else(|| id.clone());
        let idx = styles.len();
        styles.push(LoadedStyle {
            info: StyleInfo {
                id: id.clone(),
                name,
            },
            kit: parsed.kit,
        });
        style_index.insert(id, idx);
    }
    Ok((styles, style_index))
}

pub(super) fn load_sequence(
    id: &str,
    file: &str,
    file_map: &HashMap<&str, &[u8]>,
    sample_rate: u32,
) -> Result<Arc<Sequence>, LibraryError> {
    if !is_safe_relative_midi_path(file) {
        return Err(LibraryError::InvalidFile {
            id: id.to_owned(),
            file: file.to_owned(),
        });
    }
    let bytes = file_map
        .get(file)
        .copied()
        .ok_or_else(|| LibraryError::MissingFile {
            id: id.to_owned(),
            file: file.to_owned(),
        })?;
    let sequence =
        Sequence::from_midi(bytes, sample_rate).map_err(|source| LibraryError::Midi {
            id: id.to_owned(),
            file: file.to_owned(),
            source,
        })?;
    Ok(Arc::new(sequence))
}

fn is_safe_relative_midi_path(file: &str) -> bool {
    if file.trim().is_empty() || file.contains('\\') {
        return false;
    }
    let path = Path::new(file);
    let mut has_component = false;
    for component in path.components() {
        match component {
            Component::Normal(_) => has_component = true,
            _ => return false,
        }
    }
    has_component
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(MIDI_EXTENSION))
}
