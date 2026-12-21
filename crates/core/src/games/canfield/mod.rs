//! Canfield: thirteen-card reserve, four foundations starting at the dealt base rank and wrapping
//! king to ace, four face-up columns built down in alternating colours with king-on-ace wrap, and
//! a 34-card stock drawn three cards at a time (or one with the option) with unlimited passes.

mod family;
mod moves;
mod rules;
#[cfg(test)]
mod tests;

use crate::card::{Card, Rank};
use crate::deck;
use crate::game::{Game, GameOptions, HintKnowledge, SINGLE_DECK_SIZE, StockStatus};
use crate::games::parts::{BaseFoundations, Reserve, Talon};
use crate::games::progress::{self, HintProfile};
use crate::games::{index_ref, snapshot};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

const COLUMNS: usize = 4;
const FOUNDATIONS: usize = 4;

/// Cards dealt into the reserve stack at the start of a Canfield deal.
const RESERVE_CARDS: usize = 13;

/// Cards turned per stock draw under the classic Canfield rules.
const DRAW_THREE: u8 = 3;

/// A Canfield game composed from the shared talon, reserve and base-rank foundation parts.
#[derive(Debug, Clone)]
pub(crate) struct Canfield {
    partial_move: bool,
    talon: Talon,
    reserve: Reserve,
    foundations: BaseFoundations<FOUNDATIONS>,
    columns: [Vec<Card>; COLUMNS],
}

impl Canfield {
    /// Deals a shuffled deck from `seed` under `options`: 13 cards to the reserve, 1 card to the
    /// first foundation (fixing the base rank), 4 cards to the four columns, and 34 to the stock.
    pub(crate) fn deal_with(seed: u64, options: GameOptions) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        let mut rest = cards.into_iter();
        let reserve = Reserve::new(rest.by_ref().take(RESERVE_CARDS).collect());
        let foundations = match rest.next() {
            Some(first) => BaseFoundations::with_first(first),
            None => BaseFoundations::new(Rank::Ace),
        };
        let mut columns: [Vec<Card>; COLUMNS] = Default::default();
        for column in &mut columns {
            column.extend(rest.next());
        }
        let draw_size = if options.canfield_draw_one {
            1
        } else {
            usize::from(DRAW_THREE)
        };
        let talon = Talon::new(rest.collect(), draw_size, None);
        Self {
            partial_move: options.canfield_partial_move,
            talon,
            reserve,
            foundations,
            columns,
        }
    }

    #[cfg(test)]
    fn from_parts(
        options: GameOptions,
        talon: Talon,
        reserve: Reserve,
        foundations: BaseFoundations<FOUNDATIONS>,
        columns: [Vec<Card>; COLUMNS],
    ) -> Self {
        Self {
            partial_move: options.canfield_partial_move,
            talon,
            reserve,
            foundations,
            columns,
        }
    }
}

/// Hint profile used by Canfield: two-move lookahead over the game's ranked fallback suggestions.
const HINT_PROFILE: HintProfile = HintProfile::Lookahead;

impl Game for Canfield {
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
        self.foundations.total_cards() == usize::from(SINGLE_DECK_SIZE)
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let [stock, waste] = self.talon.snapshots();
        let mut piles = vec![stock, waste, self.reserve.snapshot(PileRef::Cell(0))];
        piles.extend(self.foundations.snapshots());
        piles.extend(
            self.columns
                .iter()
                .enumerate()
                .map(|(i, cards)| snapshot(PileRef::Tableau(index_ref(i)), &[], cards)),
        );
        piles
    }

    fn stock_status(&self) -> Option<StockStatus> {
        Some(self.talon.status())
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }
}
