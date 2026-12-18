//! Scorpion and its family: columns built down in suit where any face-up card moves with every
//! card above it, a one-time stock deal onto the first three columns or a reserve whose cards only
//! leave it, and complete king-to-ace runs collected automatically into the four foundations.

mod family;
mod finish;
mod moves;
mod rules;
mod setup;
#[cfg(test)]
mod tests;

use crate::card::Card;
use crate::deck;
use crate::game::{Game, HintKnowledge, SINGLE_DECK_SIZE, ScorpionRules, StockStatus};
use crate::games::progress::{self, HintProfile};
use crate::games::{index_ref, snapshot};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

const FOUNDATIONS: usize = 4;

/// Cards dealt onto the columns by the one stock deal of Scorpion and Wasp.
const STOCK_DEAL: u8 = 3;

/// One tableau column. `up` holds the face-up cards in any order; it is empty only when `down`
/// is empty too, because a face-down card is turned over as soon as it is exposed.
#[derive(Debug, Clone, Default)]
struct Column {
    down: Vec<Card>,
    up: Vec<Card>,
}

/// A game of the Scorpion family. The top card of every pile is the last element of its vector.
#[derive(Debug, Clone)]
pub(crate) struct Scorpion {
    rules: ScorpionRules,
    stock: Vec<Card>,
    reserves: Vec<Vec<Card>>,
    foundations: [Vec<Card>; FOUNDATIONS],
    columns: Vec<Column>,
}

impl Scorpion {
    fn empty(rules: ScorpionRules) -> Self {
        let plan = rules.deal_plan();
        Self {
            rules,
            stock: Vec::new(),
            reserves: vec![Vec::new(); plan.reserves],
            foundations: Default::default(),
            columns: vec![Column::default(); plan.down.len()],
        }
    }

    /// Deals a shuffled deck from `seed` as the `setup::Deal` of `rules` describes.
    pub(crate) fn deal(rules: ScorpionRules, seed: u64) -> Self {
        let mut cards = deck::standard();
        deck::shuffle_with_seed(&mut cards, seed);
        let plan = rules.deal_plan();
        let mut game = Self::empty(rules);
        let mut rest = cards.into_iter();
        let counts = plan.down.iter().copied().zip(plan.up.iter().copied());
        for (column, (down, up)) in game.columns.iter_mut().zip(counts) {
            column.down = rest.by_ref().take(down).collect();
            column.up = rest.by_ref().take(up).collect();
        }
        game.stock = rest.by_ref().take(plan.stock).collect();
        for reserve in &mut game.reserves {
            reserve.extend(rest.next());
        }
        game
    }
}

/// The hint profile of this game: the one that won the most deals played by hints only.
const HINT_PROFILE: HintProfile = HintProfile::Lookahead;

impl Game for Scorpion {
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
        let stock = self
            .rules
            .has_stock()
            .then(|| snapshot(PileRef::Stock, &self.stock, &[]));
        let cells = self
            .reserves
            .iter()
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Cell(index_ref(i)), &[], cards));
        let foundations = self
            .foundations
            .iter()
            .enumerate()
            .map(|(i, cards)| snapshot(PileRef::Foundation(index_ref(i)), &[], cards));
        let columns = self
            .columns
            .iter()
            .enumerate()
            .map(|(i, c)| snapshot(PileRef::Tableau(index_ref(i)), &c.down, &c.up));
        stock
            .into_iter()
            .chain(cells)
            .chain(foundations)
            .chain(columns)
            .collect()
    }

    fn stock_status(&self) -> Option<StockStatus> {
        self.rules.has_stock().then(|| StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: Some(u32::from(!self.stock.is_empty())),
        })
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }
}
