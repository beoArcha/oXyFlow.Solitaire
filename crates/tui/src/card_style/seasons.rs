//! The two-cell pictures of the seasons, read from `assets/cards/codepoints.toml` (for Font mode)
//! and `assets/cards/seasons/plain.toml` (for Unicode and ASCII modes). Every picture is two cells
//! wide and one cell high in every glyph mode.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use super::manifest::Registry;
use super::{CardStyleError, embedded};
use crate::glyph_mode::GlyphMode;
use crate::wgl4::is_wgl4;

/// Width in terminal cells of every season picture.
pub const PICTURE_WIDTH: usize = 2;

const LEFT_SUFFIX: &str = "-l";
const RIGHT_SUFFIX: &str = "-r";
const PLAIN_ID: &str = "seasons/plain";

/// One season picture in its three glyph modes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonPicture {
    font: Option<String>,
    unicode: String,
    ascii: String,
}

impl SeasonPicture {
    /// The two-cell drawing in `mode`; Font mode falls back to Unicode when no font glyphs exist.
    pub fn drawn(&self, mode: GlyphMode) -> &str {
        match mode {
            GlyphMode::Font => self.font.as_deref().unwrap_or(&self.unicode),
            GlyphMode::Unicode => &self.unicode,
            GlyphMode::Ascii => &self.ascii,
        }
    }
}

/// Every season picture indexed by its stem key (`seasons/<season>/<name>`).
#[derive(Debug, Default)]
pub struct SeasonPictures {
    pictures: HashMap<String, SeasonPicture>,
}

/// The result of reading the embedded season pictures and any problems found.
#[derive(Debug)]
pub struct LoadedSeasons {
    pub pictures: SeasonPictures,
    pub problems: Vec<CardStyleError>,
}

#[derive(Deserialize)]
struct RawPlainFile {
    pictures: HashMap<String, RawDrawing>,
}

#[derive(Deserialize)]
struct RawDrawing {
    unicode: String,
    ascii: String,
}

fn valid_unicode(text: &str) -> bool {
    text.chars().count() == PICTURE_WIDTH
        && !text.trim().is_empty()
        && text
            .chars()
            .all(|ch| is_wgl4(ch) && !ch.is_control() && !matches!(ch, '\u{00A0}' | '\u{00AD}'))
}

fn valid_ascii(text: &str) -> bool {
    text.chars().count() == PICTURE_WIDTH
        && !text.trim().is_empty()
        && text.chars().all(|ch| matches!(u32::from(ch), 0x20..=0x7E))
}

fn invalid_plain(field: &str, value: &str) -> CardStyleError {
    CardStyleError::Invalid {
        id: PLAIN_ID.to_owned(),
        field: field.to_owned(),
        value: value.to_owned(),
    }
}

fn font_pair(key: &str, registry: &Registry) -> Option<String> {
    let left = registry.char_of(&format!("{key}{LEFT_SUFFIX}"))?;
    let right = registry.char_of(&format!("{key}{RIGHT_SUFFIX}"))?;
    Some(format!("{left}{right}"))
}

impl SeasonPictures {
    /// Parses `plain` (`seasons/plain.toml`) and resolves its Font pairs from `codepoints`.
    pub fn load(plain: &str, codepoints: &str) -> LoadedSeasons {
        let mut problems = Vec::new();
        let registry = Registry::parse(codepoints).unwrap_or_else(|error| {
            problems.push(error);
            Registry::default()
        });
        let raw: RawPlainFile = match toml::from_str(plain) {
            Ok(parsed) => parsed,
            Err(source) => {
                problems.push(CardStyleError::Toml {
                    id: PLAIN_ID.to_owned(),
                    source,
                });
                return LoadedSeasons {
                    pictures: Self::default(),
                    problems,
                };
            }
        };
        let mut pictures = HashMap::with_capacity(raw.pictures.len());
        for (key, drawing) in raw.pictures {
            if !valid_unicode(&drawing.unicode) {
                problems.push(invalid_plain(&format!("{key}.unicode"), &drawing.unicode));
                continue;
            }
            if !valid_ascii(&drawing.ascii) {
                problems.push(invalid_plain(&format!("{key}.ascii"), &drawing.ascii));
                continue;
            }
            let font = font_pair(&key, &registry);
            pictures.insert(
                key,
                SeasonPicture {
                    font,
                    unicode: drawing.unicode,
                    ascii: drawing.ascii,
                },
            );
        }
        LoadedSeasons {
            pictures: Self { pictures },
            problems,
        }
    }

    /// The embedded season pictures, parsed once. Problems are logged and failing entries skipped.
    pub fn embedded() -> &'static Self {
        static SEASONS: OnceLock<SeasonPictures> = OnceLock::new();
        SEASONS.get_or_init(|| {
            let loaded = Self::load(embedded::SEASON_PLAIN, embedded::CODEPOINTS);
            for problem in &loaded.problems {
                tracing::warn!(
                    error = problem as &dyn std::error::Error,
                    "a season picture is left out"
                );
            }
            loaded.pictures
        })
    }

    /// The two-cell drawing for `key` in `mode`, or `None` when `key` is unknown.
    pub fn get(&self, key: &str, mode: GlyphMode) -> Option<&str> {
        self.pictures.get(key).map(|pic| pic.drawn(mode))
    }

    /// Joins every known picture of `keys` in `mode` with `gap`.
    pub fn strip(&self, keys: &[&str], mode: GlyphMode, gap: &str) -> String {
        let drawn: Vec<&str> = keys.iter().filter_map(|key| self.get(key, mode)).collect();
        drawn.join(gap)
    }
}
