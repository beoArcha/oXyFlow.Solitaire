use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Duration;

use oxysol_music::{Kit, Sequence};
use serde::Deserialize;

use super::error::LibraryError;
use super::styles::{load_sequence, load_styles};
use super::{
    Assets, Library, MAX_SOUNDS, MAX_TAGS, PieceInfo, SoundKey, SoundKind, StyleInfo, Tag,
};

/// Supported `version` value in `manifest.toml`.
const MANIFEST_VERSION: i64 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    version: Option<i64>,
    #[serde(default)]
    sound: Vec<RawSound>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSound {
    id: String,
    style: Option<String>,
    kind: String,
    title: String,
    tags: Vec<String>,
    file: String,
    #[serde(default, rename = "sha512")]
    _sha512: Option<String>,
}

#[derive(Debug)]
pub(super) struct LoadedStyle {
    pub info: StyleInfo,
    pub kit: Kit,
}

#[derive(Debug)]
pub(super) struct LogicalSound {
    pub kind: SoundKind,
    pub shared_entry: Option<usize>,
    pub style_entries: Vec<Option<usize>>,
}

#[derive(Debug)]
pub(super) struct SoundEntry {
    pub id: String,
    pub kind: SoundKind,
    pub tag_names: Vec<String>,
    pub tag_mask: u64,
    pub sequence: Arc<Sequence>,
}

pub(super) fn build_library(
    assets: &Assets<'_>,
    sample_rate: u32,
) -> Result<Library, LibraryError> {
    if sample_rate == 0 {
        return Err(LibraryError::ZeroSampleRate);
    }
    let (styles, style_index) = load_styles(assets.styles)?;
    let raw: RawManifest = toml::from_str(assets.manifest)?;
    validate_version(raw.version)?;
    if raw.sound.len() > MAX_SOUNDS {
        return Err(LibraryError::TooManySounds {
            count: raw.sound.len(),
            max: MAX_SOUNDS,
        });
    }

    let file_map: HashMap<&str, &[u8]> = assets.files.iter().map(|f| (f.path, f.bytes)).collect();
    let style_infos = styles.iter().map(|s| s.info.clone()).collect();
    let mut lib = Library {
        sample_rate,
        styles,
        style_infos,
        style_index,
        tag_index: BTreeMap::new(),
        sounds: Vec::new(),
        sound_index: BTreeMap::new(),
        entries: Vec::new(),
        music_entries: Vec::new(),
        pieces: Vec::new(),
    };
    for (index, item) in raw.sound.into_iter().enumerate() {
        add_sound(&mut lib, index, item, &file_map)?;
    }
    Ok(lib)
}

fn validate_version(version: Option<i64>) -> Result<(), LibraryError> {
    match version {
        None => Err(LibraryError::MissingVersion),
        Some(MANIFEST_VERSION) => Ok(()),
        Some(other) => Err(LibraryError::UnsupportedVersion { version: other }),
    }
}

fn add_sound(
    lib: &mut Library,
    index: usize,
    raw: RawSound,
    file_map: &HashMap<&str, &[u8]>,
) -> Result<(), LibraryError> {
    let id = raw.id.trim().to_owned();
    if id.is_empty() {
        return Err(LibraryError::EmptySoundId { index });
    }
    let kind = SoundKind::from_str(&raw.kind).ok_or_else(|| LibraryError::UnknownKind {
        id: id.clone(),
        kind: raw.kind.clone(),
    })?;
    let style_slot = resolve_style_slot(lib, &id, kind, raw.style)?;
    let sequence = load_sequence(&id, &raw.file, file_map, lib.sample_rate)?;
    let (tag_names, tag_mask) = intern_tags(lib, &id, kind, raw.tags)?;
    let entry_idx = lib.entries.len();
    register_logical_sound(lib, &id, kind, style_slot, entry_idx)?;
    if kind == SoundKind::Music {
        lib.music_entries.push(entry_idx);
    }
    if matches!(kind, SoundKind::Music | SoundKind::Win) {
        lib.pieces.push(PieceInfo {
            id: id.clone(),
            title: raw.title,
            tags: tag_names.clone(),
            length: Duration::from_secs_f64(sequence.length() as f64 / f64::from(lib.sample_rate)),
        });
    }
    lib.entries.push(SoundEntry {
        id,
        kind,
        tag_names,
        tag_mask,
        sequence,
    });
    Ok(())
}

fn resolve_style_slot(
    lib: &Library,
    id: &str,
    kind: SoundKind,
    style: Option<String>,
) -> Result<Option<usize>, LibraryError> {
    match (kind, style) {
        (SoundKind::Effect, None) => Err(LibraryError::MissingEffectStyle { id: id.to_owned() }),
        (SoundKind::Effect, Some(name)) => {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                return Err(LibraryError::MissingEffectStyle { id: id.to_owned() });
            }
            lib.style_index
                .get(trimmed)
                .copied()
                .ok_or_else(|| LibraryError::UnknownEffectStyle {
                    id: id.to_owned(),
                    style: name,
                })
                .map(Some)
        }
        (SoundKind::Music | SoundKind::Win, Some(name)) => Err(LibraryError::UnexpectedStyle {
            id: id.to_owned(),
            kind: kind.as_str().to_owned(),
            style: name,
        }),
        (SoundKind::Music | SoundKind::Win, None) => Ok(None),
    }
}

fn intern_tags(
    lib: &mut Library,
    id: &str,
    kind: SoundKind,
    raw_tags: Vec<String>,
) -> Result<(Vec<String>, u64), LibraryError> {
    let mut names = Vec::with_capacity(raw_tags.len() + 1);
    let mut mask = 0u64;
    let auto_tag = kind.as_str().to_owned();
    push_tag(lib, &auto_tag, &mut names, &mut mask)?;
    for tag in raw_tags {
        if tag.trim().is_empty() {
            return Err(LibraryError::EmptyTag { id: id.to_owned() });
        }
        push_tag(lib, &tag, &mut names, &mut mask)?;
    }
    Ok((names, mask))
}

fn push_tag(
    lib: &mut Library,
    name: &str,
    names: &mut Vec<String>,
    mask: &mut u64,
) -> Result<(), LibraryError> {
    let tag = match lib.tag_index.get(name).copied() {
        Some(existing) => existing,
        None => {
            let next_idx = lib.tag_index.len();
            if next_idx >= MAX_TAGS {
                return Err(LibraryError::TooManyTags {
                    count: next_idx + 1,
                    max: MAX_TAGS,
                });
            }
            let tag = Tag(u8::try_from(next_idx).unwrap_or(u8::MAX));
            lib.tag_index.insert(name.to_owned(), tag);
            tag
        }
    };
    let bit = 1u64 << tag.0;
    if (*mask & bit) == 0 {
        *mask |= bit;
        names.push(name.to_owned());
    }
    Ok(())
}

fn register_logical_sound(
    lib: &mut Library,
    id: &str,
    kind: SoundKind,
    style_slot: Option<usize>,
    entry_idx: usize,
) -> Result<(), LibraryError> {
    let style_count = lib.styles.len();
    let key = match lib.sound_index.get(id).copied() {
        Some(existing) => existing,
        None => {
            let idx = u16::try_from(lib.sounds.len()).unwrap_or(u16::MAX);
            let key = SoundKey(idx);
            lib.sounds.push(LogicalSound {
                kind,
                shared_entry: None,
                style_entries: vec![None; style_count],
            });
            lib.sound_index.insert(id.to_owned(), key);
            key
        }
    };
    let logical = &mut lib.sounds[usize::from(key.0)];
    if logical.kind != kind {
        return Err(LibraryError::ConflictingKind { id: id.to_owned() });
    }
    match style_slot {
        None => {
            if logical.shared_entry.is_some() {
                return Err(LibraryError::DuplicateSound { id: id.to_owned() });
            }
            logical.shared_entry = Some(entry_idx);
        }
        Some(slot) => {
            if logical.style_entries[slot].is_some() {
                return Err(LibraryError::DuplicateEffect {
                    id: id.to_owned(),
                    style: lib.styles[slot].info.id.clone(),
                });
            }
            logical.style_entries[slot] = Some(entry_idx);
        }
    }
    Ok(())
}
