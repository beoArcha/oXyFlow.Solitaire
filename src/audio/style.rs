//! The `style.toml` schema of a sound style and the timbres it defines.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Component, Path};

use oxysol_tui::SoundCue;
use oxysol_tui::audio::MusicGenre;
use serde::Deserialize;
use thiserror::Error;

const MAX_PROGRAM: u8 = 127;
const MAX_ENVELOPE_SECONDS: f32 = 10.0;
const MAX_CUTOFF_HZ: f32 = 20_000.0;

const CUE_KEYS: [(&str, SoundCue); 10] = [
    ("card_pick", SoundCue::CardPick),
    ("card_place", SoundCue::CardPlace),
    ("card_flip", SoundCue::CardFlip),
    ("stock_deal", SoundCue::StockDeal),
    ("illegal", SoundCue::Illegal),
    ("undo", SoundCue::Undo),
    ("hint", SoundCue::Hint),
    ("win", SoundCue::Win),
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
        SoundCue::Win => Some("win"),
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
    #[error("`{0}` in [programs] is not a MIDI program number (0..=127)")]
    InvalidProgram(String),
    #[error("program {program}: `{field}` is out of range")]
    InvalidTimbre { program: u8, field: &'static str },
    #[error("{section} names an empty file")]
    EmptyFileName { section: String },
}

/// The shape of the oscillator. `noise` is a deterministic pseudo-random source seeded per voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Waveform {
    #[default]
    Sine,
    Square,
    Saw,
    Triangle,
    Noise,
}

/// The timbre of one MIDI program. Times are in seconds, `sustain` and `gain` are `0..=1`, `cutoff`
/// is in hertz with `None` leaving the waveform unfiltered. The `cutoff` corner is accurate well
/// below the Nyquist rate and approximate above roughly a quarter of the sample rate.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Timbre {
    pub waveform: Waveform,
    pub cutoff: Option<f32>,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub gain: f32,
}

impl Default for Timbre {
    fn default() -> Self {
        Self {
            waveform: Waveform::Sine,
            cutoff: None,
            attack: 0.005,
            decay: 0.05,
            sustain: 0.7,
            release: 0.05,
            gain: 0.5,
        }
    }
}

impl Timbre {
    fn validate(&self, program: u8) -> Result<(), StyleError> {
        let checks = [
            ("attack", in_seconds(self.attack)),
            ("decay", in_seconds(self.decay)),
            ("release", in_seconds(self.release)),
            ("sustain", in_unit(self.sustain)),
            ("gain", in_unit(self.gain)),
            ("cutoff", self.cutoff.is_none_or(in_cutoff)),
        ];
        match checks.iter().find(|(_, ok)| !ok) {
            Some((field, _)) => Err(StyleError::InvalidTimbre { program, field }),
            None => Ok(()),
        }
    }
}

fn in_seconds(value: f32) -> bool {
    (0.0..=MAX_ENVELOPE_SECONDS).contains(&value)
}

fn in_unit(value: f32) -> bool {
    (0.0..=1.0).contains(&value)
}

fn in_cutoff(value: f32) -> bool {
    value > 0.0 && value <= MAX_CUTOFF_HZ
}

/// The timbres of a style by MIDI program; undefined programs use the default timbre.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Programs {
    timbres: BTreeMap<u8, Timbre>,
}

impl Programs {
    pub fn new(timbres: BTreeMap<u8, Timbre>) -> Self {
        Self { timbres }
    }

    pub fn get(&self, program: u8) -> Timbre {
        self.timbres.get(&program).copied().unwrap_or_default()
    }
}

/// A parsed `style.toml`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    pub name: Option<String>,
    pub cues: HashMap<SoundCue, String>,
    pub programs: Programs,
}

#[derive(Deserialize)]
struct RawStyle {
    name: Option<String>,
    #[serde(default)]
    cues: BTreeMap<String, String>,
    #[serde(default)]
    programs: BTreeMap<String, Timbre>,
}

impl Style {
    /// Parses and validates the text of a `style.toml`.
    pub fn parse(text: &str) -> Result<Self, StyleError> {
        let raw: RawStyle = toml::from_str(text)?;
        let cues = convert_cues(raw.cues)?;
        let programs = convert_programs(raw.programs)?;
        Ok(Self {
            name: raw.name,
            cues,
            programs,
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

fn convert_programs(raw: BTreeMap<String, Timbre>) -> Result<Programs, StyleError> {
    let mut timbres = BTreeMap::new();
    for (key, timbre) in raw {
        let program = key
            .parse::<u8>()
            .ok()
            .filter(|program| *program <= MAX_PROGRAM)
            .ok_or_else(|| StyleError::InvalidProgram(key.clone()))?;
        timbre.validate(program)?;
        timbres.insert(program, timbre);
    }
    Ok(Programs::new(timbres))
}

#[cfg(test)]
mod tests;
