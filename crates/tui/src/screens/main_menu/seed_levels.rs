//! The difficulty levels of the seed screen: the curated seeds of a game, three per level, easiest
//! level first. The seeds are read through a [`Lookup`], so a test can give the screen seeds of
//! its own; the screen itself passes `oxysol_core::curated::seeds`.

use std::collections::HashMap;

use oxysol_core::Variant;
use oxysol_core::curated::Difficulty;

use super::list;
use super::seed_played::DealMark;
use crate::glyphs::Glyphs;
use crate::i18n::{t, tf};
use crate::widgets::menu_list::Row;

/// Reads the seeds of one level of a variant, as `oxysol_core::curated::seeds` does.
pub type Lookup = fn(Variant, Difficulty) -> &'static [u64];

/// One curated seed and the level it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelSeed {
    pub level: Difficulty,
    pub seed: u64,
}

/// The curated seeds of `variant` read through `lookup`, easiest level first. Empty while the table
/// has no entry for the variant.
pub fn entries(variant: Variant, lookup: Lookup) -> Vec<LevelSeed> {
    Difficulty::ALL
        .into_iter()
        .flat_map(|level| {
            lookup(variant, level)
                .iter()
                .map(move |&seed| LevelSeed { level, seed })
        })
        .collect()
}

/// Localization key of the name of a level.
pub const fn level_key(level: Difficulty) -> &'static str {
    match level {
        Difficulty::VeryEasy => "menu.seed.level.very_easy",
        Difficulty::Easy => "menu.seed.level.easy",
        Difficulty::Medium => "menu.seed.level.medium",
        Difficulty::Hard => "menu.seed.level.hard",
        Difficulty::VeryHard => "menu.seed.level.very_hard",
    }
}

/// Sign marking a curated deal in the active glyph mode.
pub const fn mark_sign(mark: DealMark, glyphs: &Glyphs) -> &'static str {
    match mark {
        DealMark::Won => glyphs.proof_winnable,
        DealMark::Played => glyphs.entry_on,
        DealMark::Unplayed => " ",
    }
}

/// One row per curated seed, marked with its history state: `√ Very easy: 1234`.
pub fn rows(entries: &[LevelSeed], marks: &HashMap<u64, DealMark>, glyphs: &Glyphs) -> Vec<Row> {
    let labels: Vec<String> = entries
        .iter()
        .map(|entry| {
            let level = t(level_key(entry.level));
            let seed = entry.seed.to_string();
            let mark = marks
                .get(&entry.seed)
                .copied()
                .unwrap_or(DealMark::Unplayed);
            let label = tf(
                "menu.seed.level_seed",
                &[("level", level.as_ref()), ("seed", seed.as_str())],
            );
            format!("{} {label}", mark_sign(mark, glyphs))
        })
        .collect();
    list::label_rows(labels)
}
