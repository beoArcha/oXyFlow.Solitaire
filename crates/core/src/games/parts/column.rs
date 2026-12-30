//! A tableau column with face-down cards under face-up ones.

use crate::card::Card;
use crate::games::{flip_exposed, index_ref, snapshot};
use crate::pile::{PileRef, PileSnapshot};

/// One tableau column, both parts bottom to top. `up` is empty only when `down` is empty too,
/// because a face-down card is turned over as soon as it is exposed.
#[derive(Debug, Clone, Default)]
pub(crate) struct Column {
    pub(crate) down: Vec<Card>,
    pub(crate) up: Vec<Card>,
}

impl Column {
    /// Whether a card lies face down.
    pub(crate) fn hides_card(&self) -> bool {
        !self.down.is_empty()
    }

    /// Turns the top face-down card over when no face-up card is left.
    pub(crate) fn turn_exposed(&mut self) {
        flip_exposed(&mut self.down, &mut self.up);
    }

    /// The column as the table's column `index`.
    pub(crate) fn snapshot(&self, index: usize) -> PileSnapshot {
        snapshot(PileRef::Tableau(index_ref(index)), &self.down, &self.up)
    }
}
