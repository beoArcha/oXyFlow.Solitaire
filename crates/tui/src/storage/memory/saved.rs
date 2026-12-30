//! Per-variant saved deals for [`MemoryStorage`](super::MemoryStorage), ordered by a monotonic
//! save sequence so behavior matches the SQLite backend.

use std::collections::BTreeMap;

use oxysol_core::Variant;

use super::super::{SavedGame, StorageError, StoredGame};

#[derive(Debug, Clone)]
pub(super) struct SavedEntry {
    pub(super) seq: u64,
    pub(super) state: Result<SavedGame, String>,
}

#[derive(Debug, Default)]
pub struct SavedDeals {
    entries: BTreeMap<String, SavedEntry>,
    next_seq: u64,
}

impl SavedDeals {
    pub(super) fn load_latest(
        &self,
        legacy: Option<&SavedGame>,
    ) -> Result<Option<SavedGame>, StorageError> {
        let Some(entry) = self.latest_entry(legacy) else {
            return Ok(None);
        };
        match entry {
            Found::Stored(stored) => stored_result(&stored.state).map(Some),
            Found::Legacy(game) => Ok(Some(game.clone())),
        }
    }

    pub(super) fn load_variant(
        &self,
        variant: Variant,
        legacy: Option<&SavedGame>,
    ) -> Result<Option<SavedGame>, StorageError> {
        let key = variant_key(variant)?;
        if let Some(entry) = self.entries.get(&key) {
            return stored_result(&entry.state).map(Some);
        }
        Ok(legacy
            .filter(|game| game.record.variant == variant)
            .cloned())
    }

    pub(super) fn list(&self, legacy: Option<&SavedGame>) -> Result<Vec<StoredGame>, StorageError> {
        let mut rows: Vec<(u64, StoredGame)> = self
            .entries
            .iter()
            .map(|(key, entry)| (entry.seq, to_stored_game(key, &entry.state)))
            .collect();
        if let Some(game) = legacy {
            let key = variant_key(game.record.variant)?;
            if !self.entries.contains_key(&key) {
                rows.push((
                    0,
                    StoredGame {
                        variant: Some(game.record.variant),
                        game: Ok(game.clone()),
                    },
                ));
            }
        }
        rows.sort_by_key(|left| std::cmp::Reverse(left.0));
        Ok(rows.into_iter().map(|(_, row)| row).collect())
    }

    pub(super) fn save(
        &mut self,
        legacy: &mut Option<SavedGame>,
        game: &SavedGame,
    ) -> Result<(), StorageError> {
        self.absorb_legacy(legacy)?;
        let key = variant_key(game.record.variant)?;
        let seq = self.take_seq();
        self.entries.insert(
            key,
            SavedEntry {
                seq,
                state: Ok(game.clone()),
            },
        );
        self.sync_legacy(legacy);
        Ok(())
    }

    pub(super) fn clear_latest(
        &mut self,
        legacy: &mut Option<SavedGame>,
    ) -> Result<(), StorageError> {
        self.absorb_legacy(legacy)?;
        if let Some(key) = self.latest_stored_key() {
            self.entries.remove(&key);
        }
        self.sync_legacy(legacy);
        Ok(())
    }

    pub(super) fn clear_variant(
        &mut self,
        legacy: &mut Option<SavedGame>,
        variant: Variant,
    ) -> Result<(), StorageError> {
        self.absorb_legacy(legacy)?;
        let key = variant_key(variant)?;
        self.entries.remove(&key);
        self.sync_legacy(legacy);
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn insert_damaged(&mut self, raw_variant: &str, reason: &str) {
        let seq = self.take_seq();
        self.entries.insert(
            raw_variant.to_owned(),
            SavedEntry {
                seq,
                state: Err(reason.to_owned()),
            },
        );
    }

    fn absorb_legacy(&mut self, legacy: &mut Option<SavedGame>) -> Result<(), StorageError> {
        let Some(game) = legacy.take() else {
            return Ok(());
        };
        let key = variant_key(game.record.variant)?;
        if !self.entries.contains_key(&key) {
            let seq = self.take_seq();
            self.entries.insert(
                key,
                SavedEntry {
                    seq,
                    state: Ok(game),
                },
            );
        }
        Ok(())
    }

    fn sync_legacy(&self, legacy: &mut Option<SavedGame>) {
        *legacy = self
            .entries
            .values()
            .filter_map(|entry| entry.state.as_ref().ok().map(|game| (entry.seq, game)))
            .max_by_key(|(seq, _)| *seq)
            .map(|(_, game)| game.clone());
    }

    fn take_seq(&mut self) -> u64 {
        self.next_seq = self.next_seq.saturating_add(1);
        self.next_seq
    }

    fn latest_stored_key(&self) -> Option<String> {
        self.entries
            .iter()
            .max_by_key(|(_, entry)| entry.seq)
            .map(|(key, _)| key.clone())
    }

    fn latest_entry<'a>(&'a self, legacy: Option<&'a SavedGame>) -> Option<Found<'a>> {
        let stored = self.entries.values().max_by_key(|entry| entry.seq);
        match (stored, legacy) {
            (Some(entry), _) => Some(Found::Stored(entry)),
            (None, Some(game)) => Some(Found::Legacy(game)),
            (None, None) => None,
        }
    }
}

enum Found<'a> {
    Stored(&'a SavedEntry),
    Legacy(&'a SavedGame),
}

fn variant_key(variant: Variant) -> Result<String, StorageError> {
    Ok(variant.spec().name.to_owned())
}

fn stored_result(state: &Result<SavedGame, String>) -> Result<SavedGame, StorageError> {
    state
        .clone()
        .map_err(|reason| StorageError::Corrupt { reason })
}

fn to_stored_game(raw_key: &str, state: &Result<SavedGame, String>) -> StoredGame {
    let variant = Variant::DEFINED
        .into_iter()
        .find(|candidate| candidate.spec().name == raw_key);
    let game = match (variant, state) {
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
    StoredGame { variant, game }
}
