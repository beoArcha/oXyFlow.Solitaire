//! Per-variant saved deals for [`MemoryStorage`](super::MemoryStorage), ordered by a monotonic
//! save sequence so behavior matches the SQLite backend.

use std::collections::BTreeMap;

use oxysol_core::Variant;

use super::super::{GameId, SavedGame, StorageError, StoredGame};

#[derive(Debug, Clone)]
struct SavedEntry {
    seq: u64,
    id: GameId,
    state: Result<SavedGame, String>,
}

#[derive(Debug, Default)]
pub struct SavedDeals {
    entries: BTreeMap<String, SavedEntry>,
    next_seq: u64,
}

impl SavedDeals {
    /// Builds a store seeded with `game` as its single waiting deal.
    pub fn with_game(game: SavedGame) -> Self {
        let mut saved = Self::default();
        saved.save(&game);
        saved
    }

    /// Builds a store seeded with `games` in order (the last item is the most recent).
    pub fn with_games(games: impl IntoIterator<Item = SavedGame>) -> Self {
        let mut saved = Self::default();
        for game in games {
            saved.save(&game);
        }
        saved
    }

    /// The most recently saved valid deal, if any.
    pub fn latest(&self) -> Option<&SavedGame> {
        self.entries
            .values()
            .max_by_key(|entry| entry.seq)
            .and_then(|entry| entry.state.as_ref().ok())
    }

    /// The valid deal stored for `variant`, if any.
    pub fn get(&self, variant: Variant) -> Option<&SavedGame> {
        self.entries
            .get(&variant_key(variant))
            .and_then(|entry| entry.state.as_ref().ok())
    }

    /// Whether no deal (valid or damaged) is stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Number of stored entries (valid or damaged).
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn load_latest(&self) -> Result<Option<SavedGame>, StorageError> {
        let Some(entry) = self.entries.values().max_by_key(|entry| entry.seq) else {
            return Ok(None);
        };
        stored_result(&entry.state).map(Some)
    }

    pub(super) fn load_variant(&self, variant: Variant) -> Result<Option<SavedGame>, StorageError> {
        let key = variant_key(variant);
        self.entries
            .get(&key)
            .map(|entry| stored_result(&entry.state))
            .transpose()
    }

    pub(super) fn list(&self) -> Vec<StoredGame> {
        let mut rows: Vec<(u64, StoredGame)> = self
            .entries
            .iter()
            .map(|(key, entry)| (entry.seq, to_stored_game(key, entry)))
            .collect();
        rows.sort_by_key(|left| std::cmp::Reverse(left.0));
        rows.into_iter().map(|(_, row)| row).collect()
    }

    /// Saves `game` under its own variant, marking it as the most recently played. An older
    /// deal (`game.id` below the stored `id`) leaves the newer deal in place quietly.
    pub fn save(&mut self, game: &SavedGame) {
        let key = variant_key(game.record.variant);
        if self
            .entries
            .get(&key)
            .is_some_and(|existing| game.id.0 < existing.id.0)
        {
            return;
        }
        let seq = self.take_seq();
        self.entries.insert(
            key,
            SavedEntry {
                seq,
                id: game.id,
                state: Ok(game.clone()),
            },
        );
    }

    pub(super) fn clear_latest(&mut self) {
        if let Some(key) = self.latest_key() {
            self.entries.remove(&key);
        }
    }

    pub(super) fn clear_variant(&mut self, variant: Variant, id: GameId) {
        let key = variant_key(variant);
        if self
            .entries
            .get(&key)
            .is_some_and(|existing| existing.id == id)
        {
            self.entries.remove(&key);
        }
    }

    /// Inserts a damaged entry under `raw_variant` as the newest save, for tests.
    #[cfg(test)]
    pub(crate) fn insert_damaged(&mut self, raw_variant: &str, id: GameId, reason: &str) {
        let seq = self.take_seq();
        self.entries.insert(
            raw_variant.to_owned(),
            SavedEntry {
                seq,
                id,
                state: Err(reason.to_owned()),
            },
        );
    }

    fn take_seq(&mut self) -> u64 {
        self.next_seq = self.next_seq.saturating_add(1);
        self.next_seq
    }

    fn latest_key(&self) -> Option<String> {
        self.entries
            .iter()
            .max_by_key(|(_, entry)| entry.seq)
            .map(|(key, _)| key.clone())
    }
}

fn variant_key(variant: Variant) -> String {
    variant.spec().name.to_owned()
}

fn stored_result(state: &Result<SavedGame, String>) -> Result<SavedGame, StorageError> {
    state
        .clone()
        .map_err(|reason| StorageError::Corrupt { reason })
}

fn to_stored_game(raw_key: &str, entry: &SavedEntry) -> StoredGame {
    let variant = Variant::DEFINED
        .into_iter()
        .find(|candidate| candidate.spec().name == raw_key);
    let game = match (variant, &entry.state) {
        (Some(expected), Ok(saved)) if saved.record.variant != expected => {
            Err(StorageError::Corrupt {
                reason: format!(
                    "saved game variant mismatch: key {expected:?}, record {:?}",
                    saved.record.variant
                ),
            })
        }
        (None, Ok(_)) => Err(StorageError::Corrupt {
            reason: format!("unknown saved game variant `{raw_key}`"),
        }),
        (_, state) => stored_result(state),
    };
    StoredGame {
        variant,
        id: entry.id,
        game,
    }
}
