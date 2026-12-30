//! The table shared by the games that build columns down and foundations up: seven columns under
//! four foundations that start with the aces, with or without a stock and a waste. Any face-up
//! card of a column moves with every card above it, and only the lowest card of the group must
//! fit. What differs from game to game comes from [`LadderRules`].

mod hints;
mod moves;
mod rules;
#[cfg(test)]
mod test_support;
mod transfers;

pub(crate) use rules::{Deal, LadderRules};

use super::{BaseFoundations, Column, Talon};
use crate::card::{Card, Rank};
use crate::deck;
use crate::game::{Game, HintKnowledge, SINGLE_DECK_SIZE, StockStatus};
use crate::games::finish::{first_to_foundation, greedy_finish};
use crate::games::index_ref;
use crate::games::progress::{self, HintProfile};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

pub(crate) const COLUMNS: usize = 7;
const FOUNDATIONS: usize = 4;

/// The profile that won the most deals played by hints only, in every game of this table.
const HINT_PROFILE: HintProfile = HintProfile::Lookahead;

/// A game on this table, played by the rules `R`.
#[derive(Debug, Clone)]
pub(crate) struct Ladder<R> {
    pub(crate) rules: R,
    pub(crate) talon: Option<Talon>,
    pub(crate) foundations: BaseFoundations<FOUNDATIONS>,
    pub(crate) columns: [Column; COLUMNS],
}

impl<R: LadderRules> Ladder<R> {
    fn with_stock(rules: R, columns: [Column; COLUMNS], stock: Vec<Card>) -> Self {
        Self {
            rules,
            talon: rules.talon(stock),
            foundations: BaseFoundations::new(Rank::Ace),
            columns,
        }
    }

    /// Deals a shuffled deck from `seed` as [`LadderRules::deal`] describes.
    pub(crate) fn dealt(rules: R, seed: u64) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        let mut rest = cards.into_iter();
        let columns = rules.deal().columns(&mut rest);
        Self::with_stock(rules, columns, rest.collect())
    }

    pub(crate) fn column(&self, pile: PileRef) -> Option<&Column> {
        match pile {
            PileRef::Tableau(index) => self.columns.get(usize::from(index)),
            _ => None,
        }
    }
}

impl<R: LadderRules> Game for Ladder<R> {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.is_won() {
            return Err(MoveError::Unsupported);
        }
        match (mv, &mut self.talon) {
            (Move::Transfer { from, to, count }, _) => self.transfer(from, to, count),
            (Move::Stock, Some(talon)) => self.rules.turn_stock(talon),
            _ => Err(MoveError::Unsupported),
        }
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
        self.foundations.total_cards() == usize::from(SINGLE_DECK_SIZE)
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let talon = self.talon.as_ref().map(Talon::snapshots);
        let columns = self.columns.iter().enumerate();
        talon
            .into_iter()
            .flatten()
            .chain(self.foundations.snapshots())
            .chain(columns.map(|(index, column)| column.snapshot(index)))
            .collect()
    }

    fn stock_status(&self) -> Option<StockStatus> {
        self.talon.as_ref().map(Talon::status)
    }

    /// Only with an empty stock and waste and no card face down, so the sequence never turns over
    /// a card nobody has seen. Column tops go to the foundations as long as one fits; such moves
    /// never block each other, so the sequence wins exactly when they empty the table. A position
    /// that needs any column move gets `None`, even if it is winnable. Where every column is a
    /// descending run, as in Klondike, the lowest card left is always on top of a column, and such
    /// a table is always won.
    fn forced_finish(&self) -> Option<Vec<Move>> {
        let has_stock = !self.talon.as_ref().is_none_or(Talon::is_empty);
        if has_stock || self.columns.iter().any(Column::hides_card) {
            return None;
        }
        greedy_finish(self, |game| first_to_foundation(&game.enumerate_moves()))
    }
}

fn column_refs() -> impl Iterator<Item = PileRef> {
    (0..COLUMNS).map(|index| PileRef::Tableau(index_ref(index)))
}

fn foundation_refs() -> impl Iterator<Item = PileRef> {
    (0..FOUNDATIONS).map(|index| PileRef::Foundation(index_ref(index)))
}
