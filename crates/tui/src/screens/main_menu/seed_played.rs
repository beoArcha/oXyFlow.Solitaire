//! The games already played, as the seed screen offers them: the played-seeds page (newest first,
//! each row with its result and local time) and the random replay, which picks one of them.

use std::cmp::Reverse;
use std::collections::HashMap;

use oxysol_core::{SplitMix64, Variant};

use super::list;
use crate::clock::Zone;
use crate::i18n::tf;
use crate::screens::stats::{format_date_time, outcome_label};
use crate::storage::{GameRecord, Outcome, StorageError};
use crate::widgets::menu_list::Row;

/// Whether a seed appears in the player's history, and whether it was ever won.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealMark {
    Unplayed,
    Played,
    Won,
}

/// The games the seed screens read, newest first, or the fact that the history could not be read.
/// `fresh_seed` is the source of the random replay pick, so one menu visit picks one game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Played {
    games: Vec<GameRecord>,
    unreadable: bool,
    zone: Zone,
    fresh_seed: u64,
}

impl Played {
    /// Reads the history as the storage gives it (oldest first), keeps it newest first and sets
    /// the time zone of the statistics.
    pub fn read(
        history: Result<Vec<GameRecord>, StorageError>,
        zone: Zone,
        fresh_seed: u64,
    ) -> Self {
        match history {
            Ok(mut games) => {
                games.reverse();
                games.sort_by_key(|game| Reverse(game.started_at_ms));
                Self {
                    games,
                    unreadable: false,
                    zone,
                    fresh_seed,
                }
            }
            Err(_) => Self {
                unreadable: true,
                zone,
                fresh_seed,
                ..Self::default()
            },
        }
    }

    /// The games of `variant`, with the same zone and pick source.
    pub fn of_variant(&self, variant: Variant) -> Self {
        Self {
            games: self
                .games
                .iter()
                .filter(|game| game.variant == variant)
                .cloned()
                .collect(),
            unreadable: self.unreadable,
            zone: self.zone,
            fresh_seed: self.fresh_seed,
        }
    }

    /// Whether the history could not be read.
    pub fn is_unreadable(&self) -> bool {
        self.unreadable
    }

    /// How many games the history holds.
    pub fn len(&self) -> usize {
        self.games.len()
    }

    /// Whether no game is in the history.
    pub fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    /// The game at `index`, newest first.
    pub fn game_at(&self, index: usize) -> Option<&GameRecord> {
        self.games.get(index)
    }

    /// One played game, picked from the fresh seed; `None` when no game was played.
    pub fn random_game(&self) -> Option<&GameRecord> {
        let count = u64::try_from(self.games.len()).ok()?;
        let index = usize::try_from(SplitMix64::new(self.fresh_seed).below(count)).ok()?;
        self.game_at(index)
    }

    /// Best outcome recorded for each seed in memory (`Won` beats `Played`).
    pub fn seed_marks(&self) -> HashMap<u64, DealMark> {
        let mut marks = HashMap::new();
        for game in &self.games {
            let entry = marks.entry(game.seed).or_insert(DealMark::Played);
            if game.outcome == Some(Outcome::Won) {
                *entry = DealMark::Won;
            }
        }
        marks
    }

    /// One row per game: `2026-11-20 18:04 · Won · seed 1234`.
    pub fn rows(&self) -> Vec<Row> {
        let labels: Vec<String> = self
            .games
            .iter()
            .map(|game| {
                let when = format_date_time(game.started_at_ms, self.zone);
                let result = outcome_label(game.outcome);
                let seed = game.seed.to_string();
                tf(
                    "menu.seed.played_row",
                    &[("when", &when), ("result", &result), ("seed", &seed)],
                )
            })
            .collect();
        list::label_rows(labels)
    }
}
