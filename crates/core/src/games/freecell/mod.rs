//! FreeCell and its family: eight or ten tableau columns, one to four free cells (eight in Eight
//! Off) and four foundations, with all cards dealt face up. The module follows the shared layout
//! of the games: state and deal here, validation and execution in `rules`, move generation and the
//! hint in `moves`.

mod family;
mod finish;
mod moves;
mod rules;
mod setup;
#[cfg(test)]
mod tests;

use crate::card::Card;
use crate::deck;
use crate::game::{FreeCellRules, Game, GameOptions, HintKnowledge, SINGLE_DECK_SIZE, StockStatus};
use crate::games::progress::{self, HintProfile};
use crate::games::{index_ref, snapshot};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

const MAX_COLUMNS: usize = FreeCellRules::SeahavenTowers.column_count();
const MAX_CELLS: usize = FreeCellRules::EightOff.cell_count(GameOptions::DEFAULT);
const FOUNDATIONS: usize = 4;

/// A FreeCell-family game (`Classic`, `BakersGame`, `EightOff` or `SeahavenTowers`). The top card
/// of every pile is the last element of its vector. Each active cell holds at most one card; the
/// rules keep it that way.
#[derive(Debug, Clone)]
pub(crate) struct FreeCell {
    rules: FreeCellRules,
    cell_count: usize,
    column_count: usize,
    cells: [Vec<Card>; MAX_CELLS],
    foundations: [Vec<Card>; FOUNDATIONS],
    columns: [Vec<Card>; MAX_COLUMNS],
}

impl FreeCell {
    fn empty(rules: FreeCellRules, cell_count: usize) -> Self {
        Self {
            rules,
            cell_count,
            column_count: rules.column_count(),
            cells: Default::default(),
            foundations: Default::default(),
            columns: Default::default(),
        }
    }

    /// Deals a shuffled deck from `seed` with default options.
    #[cfg(test)]
    pub(crate) fn deal(rules: FreeCellRules, seed: u64) -> Self {
        Self::deal_with(rules, seed, GameOptions::DEFAULT)
    }

    /// Deals a shuffled deck from `seed` under `options`, all cards face up.
    pub(crate) fn deal_with(rules: FreeCellRules, seed: u64, options: GameOptions) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        let mut game = Self::empty(rules, rules.cell_count(options));
        let mut rest = cards.into_iter();
        for (index, column) in game.columns[..game.column_count].iter_mut().enumerate() {
            column.extend(rest.by_ref().take(rules.column_size(index)));
        }
        for &cell in rules.filled_cells() {
            if let Some(card) = rest.next() {
                game.cells[cell].push(card);
            }
        }
        game
    }
}

/// The hint profile of this game: the one that won the most deals played by hints only.
const HINT_PROFILE: HintProfile = HintProfile::Rules;

impl Game for FreeCell {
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
        self.foundations.iter().map(Vec::len).sum::<usize>() == usize::from(SINGLE_DECK_SIZE)
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let foundations = self
            .foundations
            .iter()
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Foundation(index_ref(i)), &[], cards));
        let cells = self
            .cells
            .iter()
            .take(self.cell_count)
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Cell(index_ref(i)), &[], cards));
        let columns = self
            .columns
            .iter()
            .take(self.column_count)
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Tableau(index_ref(i)), &[], cards));
        foundations.chain(cells).chain(columns).collect()
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }
}
