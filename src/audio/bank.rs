//! The sounds of one sound style (`Bank`) and the shared music catalog (`MusicCatalog`), parsed
//! from the embedded assets at the sample rate of the output. Pure: reads only the bytes given.

mod win;
pub use win::{WinSounds, WinSoundsError};

use std::collections::HashMap;
use std::str::Utf8Error;
use std::sync::Arc;

use oxysol_tui::audio::MusicGenre;
use oxysol_tui::{SoundCue, StyleInfo};
use thiserror::Error;

use super::sequence::{Sequence, SequenceError};
use super::style::{
    CatalogManifestError, Kit, Style, StyleError, Timbre, parse_music_catalog, parse_name,
};

const MANIFEST: &str = "style.toml";

/// One file of an embedded sound style folder.
pub struct EmbeddedFile {
    pub name: &'static str,
    pub bytes: &'static [u8],
}

/// One sound style folder, embedded at build time by `build.rs`.
pub struct EmbeddedStyle {
    pub id: &'static str,
    pub files: &'static [EmbeddedFile],
}

impl EmbeddedStyle {
    fn file(&self, name: &str) -> Option<&'static [u8]> {
        self.files
            .iter()
            .find(|file| file.name == name)
            .map(|file| file.bytes)
    }
}

include!(concat!(env!("OUT_DIR"), "/audio_styles.rs"));

/// Failure to load a sound style. Each variant names the style and, where it applies, the file.
#[derive(Debug, Error)]
pub enum BankError {
    #[error("there is no sound style `{style}`")]
    UnknownStyle { style: String },
    #[error("`{file}` of sound style `{style}` is missing")]
    MissingFile { style: String, file: String },
    #[error("the style.toml of sound style `{style}` is not UTF-8")]
    NotUtf8 {
        style: String,
        #[source]
        source: Utf8Error,
    },
    #[error("the style.toml of sound style `{style}` is invalid")]
    Manifest {
        style: String,
        #[source]
        source: StyleError,
    },
    #[error("`{file}` of sound style `{style}` is not a Standard MIDI File")]
    Midi {
        style: String,
        file: String,
        #[source]
        source: SequenceError,
    },
}

/// The sounds of one style: a sequence per cue and the timbres they use.
#[derive(Debug)]
pub struct Bank {
    cues: HashMap<SoundCue, Arc<Sequence>>,
    kit: Kit,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            cues: HashMap::new(),
            kit: Kit::uniform(Timbre::default()),
        }
    }
}

impl Bank {
    /// Loads the embedded style `style` at `sample_rate`.
    pub fn load(style: &str, sample_rate: u32) -> Result<Self, BankError> {
        let embedded = find_style(style).ok_or_else(|| BankError::UnknownStyle {
            style: style.to_owned(),
        })?;
        Self::build(style, |name| embedded.file(name), sample_rate)
    }

    /// Builds a bank from the files `lookup` returns for a file name; `style.toml` is required.
    pub fn build<'a>(
        style: &str,
        lookup: impl Fn(&str) -> Option<&'a [u8]>,
        sample_rate: u32,
    ) -> Result<Self, BankError> {
        let manifest = lookup(MANIFEST).ok_or_else(|| missing(style, MANIFEST))?;
        let text = std::str::from_utf8(manifest).map_err(|source| BankError::NotUtf8 {
            style: style.to_owned(),
            source,
        })?;
        let parsed = Style::parse(text).map_err(|source| BankError::Manifest {
            style: style.to_owned(),
            source,
        })?;
        let mut cues = HashMap::new();
        for (cue, file) in &parsed.cues {
            let sequence = load_sequence(style, &lookup, file, sample_rate)?;
            cues.insert(*cue, sequence);
        }
        Ok(Self {
            cues,
            kit: parsed.kit,
        })
    }

    /// The sequence that plays for `cue`, if the style has one.
    pub fn cue(&self, cue: SoundCue) -> Option<Arc<Sequence>> {
        self.cues.get(&cue).cloned()
    }

    pub fn kit(&self) -> &Kit {
        &self.kit
    }
}

/// Failure to load the shared music catalog.
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("the music catalog manifest is invalid")]
    Manifest(#[from] CatalogManifestError),
    #[error("music piece `{id}` references missing file `{file}`")]
    MissingFile { id: String, file: String },
    #[error("music piece `{id}` file `{file}` is not a Standard MIDI File")]
    Midi {
        id: String,
        file: String,
        #[source]
        source: SequenceError,
    },
}

/// One loaded music piece from `assets/audio/music/`.
#[derive(Debug, Clone)]
pub struct MusicPiece {
    pub id: String,
    pub genre: MusicGenre,
    pub sequence: Arc<Sequence>,
}

/// The shared music catalog parsed at the output sample rate.
#[derive(Debug, Clone, Default)]
pub struct MusicCatalog {
    pieces: Vec<MusicPiece>,
}

impl MusicCatalog {
    /// Loads the embedded music catalog at `sample_rate`.
    pub fn load(sample_rate: u32) -> Result<Self, CatalogError> {
        Self::build(EMBEDDED_MUSIC_MANIFEST, find_music_file, sample_rate)
    }

    /// Builds a catalog from `manifest` and the bytes `lookup` returns per MIDI file name.
    pub fn build<'a>(
        manifest: &str,
        lookup: impl Fn(&str) -> Option<&'a [u8]>,
        sample_rate: u32,
    ) -> Result<Self, CatalogError> {
        let specs = parse_music_catalog(manifest)?;
        let mut pieces = Vec::with_capacity(specs.len());
        for spec in specs {
            let bytes = lookup(&spec.file).ok_or_else(|| CatalogError::MissingFile {
                id: spec.id.clone(),
                file: spec.file.clone(),
            })?;
            let sequence =
                Sequence::from_midi(bytes, sample_rate).map_err(|source| CatalogError::Midi {
                    id: spec.id.clone(),
                    file: spec.file.clone(),
                    source,
                })?;
            pieces.push(MusicPiece {
                id: spec.id,
                genre: spec.genre,
                sequence: Arc::new(sequence),
            });
        }
        Ok(Self { pieces })
    }

    pub fn pieces(&self) -> &[MusicPiece] {
        &self.pieces
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }
}

fn find_music_file(name: &str) -> Option<&'static [u8]> {
    EMBEDDED_MUSIC_FILES
        .iter()
        .find(|file| file.name == name)
        .map(|file| file.bytes)
}

pub(super) fn find_win_file(name: &str) -> Option<&'static [u8]> {
    EMBEDDED_WIN_FILES
        .iter()
        .find(|file| file.name == name)
        .map(|file| file.bytes)
}

/// Every embedded sound style, in folder order, named by the `name` of its `style.toml`. A style whose
/// name is missing or unreadable is listed by its id; selecting it reports the failure.
pub fn style_list() -> Vec<StyleInfo> {
    EMBEDDED_STYLES
        .iter()
        .map(|style| style_info(style.id, style.file(MANIFEST)))
        .collect()
}

fn style_info(id: &str, manifest: Option<&[u8]>) -> StyleInfo {
    let name = manifest
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(parse_name)
        .unwrap_or_else(|| id.to_owned());
    StyleInfo {
        id: id.to_owned(),
        name,
    }
}

fn find_style(id: &str) -> Option<&'static EmbeddedStyle> {
    EMBEDDED_STYLES.iter().find(|style| style.id == id)
}

fn load_sequence<'a>(
    style: &str,
    lookup: &dyn Fn(&str) -> Option<&'a [u8]>,
    file: &str,
    sample_rate: u32,
) -> Result<Arc<Sequence>, BankError> {
    let bytes = lookup(file).ok_or_else(|| missing(style, file))?;
    let sequence = Sequence::from_midi(bytes, sample_rate).map_err(|source| BankError::Midi {
        style: style.to_owned(),
        file: file.to_owned(),
        source,
    })?;
    Ok(Arc::new(sequence))
}

fn missing(style: &str, file: &str) -> BankError {
    BankError::MissingFile {
        style: style.to_owned(),
        file: file.to_owned(),
    }
}

#[cfg(test)]
mod tests;
