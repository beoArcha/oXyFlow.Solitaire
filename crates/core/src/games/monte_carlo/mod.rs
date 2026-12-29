//! Monte Carlo: twenty-five face-up cards in a 5x5 grid, twenty-seven face-down cards in the
//! stock, and one discard foundation. Adjacent pairs leave the table (matching rank in the
//! classic game, values adding up to thirteen in Thirteens, where a king leaves alone); the
//! player closes gaps in reading order and refills open slots from the stock in one pass.

mod family;
mod moves;
mod rules;
#[cfg(test)]
mod tests;

use crate::card::Card;
use crate::deck;
use crate::game::{
    Game, GameOptions, HintKnowledge, MonteCarloRules, SINGLE_DECK_SIZE, StockStatus,
};
use crate::games::parts::{Grid, PairRule};
use crate::games::progress::{self, HintProfile};
use crate::games::snapshot;
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

pub(super) const ROWS: usize = 5;
pub(super) const COLS: usize = 5;
pub(super) const GRID_SIZE: usize = Grid::<ROWS, COLS>::SIZE;
/// The pair sum of Monte Carlo Thirteens: two touching cards whose values add up to this leave
/// together, and a card worth this leaves on its own.
const THIRTEEN_SUM: u8 = 13;

/// A Monte Carlo game composed from a compacting 5x5 grid, a one-pass stock, a discard foundation
/// and a pair rule.
#[derive(Debug, Clone)]
pub(crate) struct MonteCarlo {
    grid: Grid<ROWS, COLS>,
    stock: Vec<Card>,
    foundation: Vec<Card>,
    pair_rule: PairRule,
    auto_close: bool,
}

impl MonteCarlo {
    /// Deals a shuffled standard deck from `seed`: the first 25 cards fill the 5x5 grid face up in
    /// reading order and the remaining 27 form the stock face down.
    pub(crate) fn deal(rules: MonteCarloRules, seed: u64, options: GameOptions) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        let mut rest = cards.into_iter();
        let grid = Grid::deal(rest.by_ref().take(GRID_SIZE));
        let pair_rule = match rules {
            MonteCarloRules::Classic => PairRule::SameRank,
            MonteCarloRules::Thirteens => PairRule::SumTo(THIRTEEN_SUM),
        };
        Self {
            grid,
            stock: rest.collect(),
            foundation: Vec::new(),
            pair_rule,
            auto_close: options.monte_carlo_auto_close,
        }
    }

    #[cfg(test)]
    fn from_parts(
        grid: Grid<ROWS, COLS>,
        stock: Vec<Card>,
        foundation: Vec<Card>,
        pair_rule: PairRule,
    ) -> Self {
        Self {
            grid,
            stock,
            foundation,
            pair_rule,
            auto_close: false,
        }
    }

    #[cfg(test)]
    fn with_auto_close(mut self, enabled: bool) -> Self {
        self.auto_close = enabled;
        self
    }
}

/// Hint profile used by Monte Carlo: rule ranking suggests pairs before closing gaps.
const HINT_PROFILE: HintProfile = HintProfile::Rules;

impl Game for MonteCarlo {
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

    /// Stock (all face down), the discard foundation, then all 25 grid slots in reading order.
    fn piles(&self) -> Vec<PileSnapshot> {
        let mut piles = Vec::with_capacity(GRID_SIZE + 2);
        piles.push(snapshot(PileRef::Stock, &self.stock, &[]));
        piles.push(snapshot(PileRef::Foundation(0), &[], &self.foundation));
        piles.extend(self.grid.snapshots());
        piles
    }

    fn stock_status(&self) -> Option<StockStatus> {
        Some(StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: None,
        })
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }
}
