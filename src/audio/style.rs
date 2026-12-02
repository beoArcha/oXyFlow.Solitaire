//! The `style.toml` schema of a sound style and the timbres it defines.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path};

use oxysol_music::role::{Hit, Role};
pub use oxysol_music::timbre::{Kit, KitError, Timbre, Waveform};
use oxysol_tui::SoundCue;
use oxysol_tui::audio::MusicGenre;
use serde::Deserialize;
use thiserror::Error;

const CUE_KEYS: [(&str, SoundCue); 9] = [
    ("card_pick", SoundCue::CardPick),
    ("card_place", SoundCue::CardPlace),
    ("card_flip", SoundCue::CardFlip),
    ("stock_deal", SoundCue::StockDeal),
    ("illegal", SoundCue::Illegal),
    ("undo", SoundCue::Undo),
    ("hint", SoundCue::Hint),
    ("menu_move", SoundCue::MenuMove),
    ("menu_select", SoundCue::MenuSelect),
];

/// The `style.toml` key of a cue, as used in the `[cues]` table. Shared win celebrations do not
/// belong to per-style `[cues]` and return `None`.
pub fn cue_key(cue: SoundCue) -> Option<&'static str> {
    match cue {
        SoundCue::CardPick => Some("card_pick"),
        SoundCue::CardPlace => Some("card_place"),
        SoundCue::CardFlip => Some("card_flip"),
        SoundCue::StockDeal => Some("stock_deal"),
        SoundCue::Illegal => Some("illegal"),
        SoundCue::Undo => Some("undo"),
        SoundCue::Hint => Some("hint"),
        SoundCue::Celebration(_) => None,
        SoundCue::MenuMove => Some("menu_move"),
        SoundCue::MenuSelect => Some("menu_select"),
    }
}

/// Failure to read or validate a `style.toml`.
#[derive(Debug, Error)]
pub enum StyleError {
    #[error("style.toml is not valid TOML for the style schema")]
    Parse(#[from] toml::de::Error),
    #[error("unknown sound cue `{0}` in [cues]")]
    UnknownCue(String),
    #[error("unknown or unpitched role `{0}` in [role]")]
    UnknownRole(String),
    #[error("unknown hit `{0}` in [hit]")]
    UnknownHit(String),
    #[error(transparent)]
    Kit(#[from] KitError),
    #[error("{section} names an empty file")]
    EmptyFileName { section: String },
}

/// A parsed `style.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub name: Option<String>,
    pub cues: HashMap<SoundCue, String>,
    pub kit: Kit,
}

#[derive(Deserialize)]
struct RawName {
    name: Option<String>,
}

#[derive(Deserialize)]
struct RawStyle {
    name: Option<String>,
    #[serde(default)]
    cues: BTreeMap<String, String>,
    #[serde(default)]
    role: BTreeMap<String, Timbre>,
    #[serde(default)]
    hit: BTreeMap<String, Timbre>,
}

/// Reads the display `name` from a `style.toml` without requiring complete timbre definitions.
pub fn parse_name(text: &str) -> Option<String> {
    let raw: RawName = toml::from_str(text).ok()?;
    raw.name.filter(|name| !name.trim().is_empty())
}

impl Style {
    /// Parses and validates the text of a `style.toml`.
    pub fn parse(text: &str) -> Result<Self, StyleError> {
        let raw: RawStyle = toml::from_str(text)?;
        let cues = convert_cues(raw.cues)?;
        let kit = convert_kit(raw.role, raw.hit)?;
        Ok(Self {
            name: raw.name,
            cues,
            kit,
        })
    }
}

/// Failure to read or validate `assets/audio/music.toml`.
#[derive(Debug, Error)]
pub enum CatalogManifestError {
    #[error("music.toml is not valid TOML for the catalog schema")]
    Parse(#[from] toml::de::Error),
    #[error("music.toml piece #{index} has an empty id")]
    EmptyId { index: usize },
    #[error("music.toml has duplicate piece id `{id}`")]
    DuplicateId { id: String },
    #[error("music.toml piece `{id}` has unknown genre `{genre}`")]
    UnknownGenre { id: String, genre: String },
    #[error("music.toml piece `{id}` has invalid file `{file}`")]
    InvalidFile { id: String, file: String },
}

/// One validated entry of `assets/audio/music.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicPieceSpec {
    pub id: String,
    pub file: String,
    pub genre: MusicGenre,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalog {
    #[serde(default)]
    piece: Vec<RawPiece>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPiece {
    id: String,
    file: String,
    genre: String,
}

/// Parses and validates the text of `assets/audio/music.toml`.
pub fn parse_music_catalog(text: &str) -> Result<Vec<MusicPieceSpec>, CatalogManifestError> {
    let raw: RawCatalog = toml::from_str(text)?;
    let mut seen_ids = HashSet::new();
    let mut pieces = Vec::with_capacity(raw.piece.len());
    for (index, entry) in raw.piece.into_iter().enumerate() {
        let id = entry.id.trim().to_owned();
        if id.is_empty() {
            return Err(CatalogManifestError::EmptyId { index });
        }
        if !seen_ids.insert(id.clone()) {
            return Err(CatalogManifestError::DuplicateId { id });
        }
        let genre = MusicGenre::from_id(&entry.genre).ok_or_else(|| {
            CatalogManifestError::UnknownGenre {
                id: id.clone(),
                genre: entry.genre,
            }
        })?;
        if entry.file.trim().is_empty() || !is_plain_midi_name(&entry.file) {
            return Err(CatalogManifestError::InvalidFile {
                id,
                file: entry.file,
            });
        }
        pieces.push(MusicPieceSpec {
            id,
            file: entry.file,
            genre,
        });
    }
    Ok(pieces)
}

fn is_plain_midi_name(file: &str) -> bool {
    let path = Path::new(file);
    let mut components = path.components();
    matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    ) && path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mid"))
}

fn non_empty(section: &str, file: String) -> Result<String, StyleError> {
    if file.trim().is_empty() {
        return Err(StyleError::EmptyFileName {
            section: section.to_owned(),
        });
    }
    Ok(file)
}

fn convert_cues(raw: BTreeMap<String, String>) -> Result<HashMap<SoundCue, String>, StyleError> {
    let mut cues = HashMap::new();
    for (key, file) in raw {
        let cue = CUE_KEYS
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, cue)| *cue)
            .ok_or_else(|| StyleError::UnknownCue(key.clone()))?;
        cues.insert(cue, non_empty(&format!("[cues] {key}"), file)?);
    }
    Ok(cues)
}

fn convert_kit(
    raw_roles: BTreeMap<String, Timbre>,
    raw_hits: BTreeMap<String, Timbre>,
) -> Result<Kit, StyleError> {
    let mut roles = BTreeMap::new();
    for (key, timbre) in raw_roles {
        let role = Role::from_name(&key)
            .filter(|role| role.is_pitched())
            .ok_or(StyleError::UnknownRole(key))?;
        roles.insert(role, timbre);
    }
    let mut hits = BTreeMap::new();
    for (key, timbre) in raw_hits {
        let hit = Hit::from_name(&key).ok_or(StyleError::UnknownHit(key))?;
        hits.insert(hit, timbre);
    }
    Ok(Kit::new(roles, hits)?)
}

#[cfg(test)]
mod tests;
