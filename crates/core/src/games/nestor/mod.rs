//! Nestor: eight columns of six face-up cards with no rank repeated within a column, four single
//! face-up reserve cards, and one discard foundation. Any two available cards (the top card of a
//! column or any remaining free card) of the same rank leave together; there is no stock, no
//! building, and no refilling of empty places.

mod family;
mod moves;
mod rules;
mod setup;
#[cfg(test)]
mod tests;

use crate::card::Card;
use crate::deck;
use crate::game::{Game, GameOptions, HintKnowledge, SINGLE_DECK_SIZE, StockStatus};
use crate::games::progress::{self, HintProfile};
use crate::games::snapshot;
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

/// Number of tableau columns in a Nestor deal.
pub(super) const COLUMNS: usize = 8;
/// Initial number of face-up cards dealt into each Nestor column.
pub(super) const COLUMN_HEIGHT: usize = 6;
/// Number of single open free cards dealt beside the columns.
pub(super) const FREE_CARDS: usize = 4;

/// A Nestor game: eight face-up columns, four single face-up reserve cards and a discard
/// foundation.
#[derive(Debug, Clone)]
pub(crate) struct Nestor {
    columns: [Vec<Card>; COLUMNS],
    free: [Option<Card>; FREE_CARDS],
    foundation: Vec<Card>,
    reserve_row: bool,
}

impl Nestor {
    /// Deals a shuffled standard deck from `seed` into eight columns of six face-up cards with no
    /// rank repeated in any column, plus four single face-up free cards.
    pub(crate) fn deal(seed: u64, options: GameOptions) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        let (columns, free) = setup::deal_from_deck(cards);
        Self {
            columns,
            free,
            foundation: Vec::new(),
            reserve_row: options.nestor_reserve_row,
        }
    }

    #[cfg(test)]
    fn from_parts(
        columns: [Vec<Card>; COLUMNS],
        free: [Option<Card>; FREE_CARDS],
        foundation: Vec<Card>,
    ) -> Self {
        Self {
            columns,
            free,
            foundation,
            reserve_row: false,
        }
    }

    #[cfg(test)]
    fn with_reserve_row(mut self, enabled: bool) -> Self {
        self.reserve_row = enabled;
        self
    }
}

/// Hint profile used by Nestor: rule ranking suggests pairs that uncover taller columns first.
const HINT_PROFILE: HintProfile = HintProfile::Rules;

impl Game for Nestor {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.is_won() {
            return Err(MoveError::Unsupported);
        }
        self.execute(mv)
    }

    fn legal_moves(&self) -> Vec<Move> {
        if self.is_won() {
            return Vec::new();
        }
        self.enumerate_moves()
    }

    fn hint_candidates(&self, knowledge: HintKnowledge) -> Vec<Move> {
        if self.is_won() {
            return Vec::new();
        }
        progress::candidates(self, HINT_PROFILE, knowledge, || self.suggestions())
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn is_won(&self) -> bool {
        self.foundation.len() == usize::from(SINGLE_DECK_SIZE)
    }

    /// Discard foundation, eight face-up columns, then the four single face-up free cards.
    fn piles(&self) -> Vec<PileSnapshot> {
        let mut piles = Vec::with_capacity(1 + COLUMNS + FREE_CARDS);
        piles.push(snapshot(PileRef::Foundation(0), &[], &self.foundation));
        for (index, column) in self.columns.iter().enumerate() {
            piles.push(snapshot(
                PileRef::Tableau(crate::games::index_ref(index)),
                &[],
                column,
            ));
        }
        for (index, slot) in self.free.iter().enumerate() {
            let up = slot.as_slice();
            piles.push(snapshot(
                PileRef::Cell(crate::games::index_ref(index)),
                &[],
                up,
            ));
        }
        piles
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }

    fn is_covered(&self, pile: PileRef) -> bool {
        if !self.reserve_row {
            return false;
        }
        let PileRef::Cell(i) = pile else {
            return false;
        };
        let index = usize::from(i);
        self.free.get(index).is_some_and(Option::is_some) && self.active_reserve() != Some(index)
    }
}
