//! Spider: ten columns built down in any suit, a stock dealt one card onto every column, eight
//! foundations that collect complete same-suit runs. The module follows the shared layout of the
//! games: state and deal here, validation and execution in `rules`, move generation and the hint
//! in `moves`.

mod family;
mod finish;
mod moves;
mod rules;
#[cfg(test)]
mod tests;

use crate::card::{Card, Suit};
use crate::deck;
use crate::game::{DOUBLE_DECK_SIZE, Game, GameOptions, HintKnowledge, StockStatus, SuitCount};
use crate::games::progress::{self, HintProfile};
use crate::games::{index_ref, snapshot};
use crate::moves::{Move, MoveError};
use crate::pile::{PileRef, PileSnapshot};

const COLUMNS: usize = 10;

/// Cards dealt from the stock in one row (one onto each of the ten tableau columns).
const DEAL_ROW_CARDS: u8 = COLUMNS as u8;

const FOUNDATIONS: usize = 8;
const TALL_COLUMNS: usize = 4;
const TALL_SIZE: usize = 6;
const SHORT_SIZE: usize = 5;

/// One tableau column. `up` is empty only when `down` is empty too, because a face-down card is
/// turned over as soon as it is exposed. Unlike Klondike, `up` is not necessarily a run: a stock
/// deal may put any card on top, so only its same-suit descending tail can move.
#[derive(Debug, Clone, Default)]
struct Column {
    down: Vec<Card>,
    up: Vec<Card>,
}

/// A Spider game. The top card of every pile is the last element of its vector. A foundation holds
/// one complete run, king first.
#[derive(Debug, Clone)]
pub(crate) struct Spider {
    deal_empty: bool,
    stock: Vec<Card>,
    foundations: [Vec<Card>; FOUNDATIONS],
    columns: [Column; COLUMNS],
}

impl Spider {
    #[cfg(test)]
    fn empty() -> Self {
        Self::empty_with(GameOptions::DEFAULT)
    }

    fn empty_with(options: GameOptions) -> Self {
        Self {
            deal_empty: options.spider_deal_empty,
            stock: Vec::new(),
            foundations: Default::default(),
            columns: Default::default(),
        }
    }

    /// Deals a shuffled double deck of `suits` from `seed` with default options.
    #[cfg(test)]
    pub(crate) fn deal(suits: SuitCount, seed: u64) -> Self {
        Self::deal_with(suits, seed, GameOptions::DEFAULT)
    }

    /// Deals a shuffled double deck of `suits` from `seed`: the first four columns get six cards,
    /// the other six get five, the last card of each is face up, the remaining 50 form the stock.
    pub(crate) fn deal_with(suits: SuitCount, seed: u64, options: GameOptions) -> Self {
        let mut cards = match suits {
            SuitCount::One => deck::build(&[Suit::Spades], 8),
            SuitCount::Two => deck::build(&[Suit::Spades, Suit::Hearts], 4),
            SuitCount::Four => deck::build(&Suit::ALL, 2),
        };
        deck::shuffle_with_seed(&mut cards, seed);
        let mut game = Self::empty_with(options);
        let mut rest = cards.into_iter();
        for (index, column) in game.columns.iter_mut().enumerate() {
            let size = if index < TALL_COLUMNS {
                TALL_SIZE
            } else {
                SHORT_SIZE
            };
            column.down = rest.by_ref().take(size).collect();
            column.up.extend(column.down.pop());
        }
        game.stock = rest.collect();
        game
    }
}

/// The hint profile of this game: the one that won the most deals played by hints only.
const HINT_PROFILE: HintProfile = HintProfile::Rules;

impl Game for Spider {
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
        self.foundations.iter().map(Vec::len).sum::<usize>() == usize::from(DOUBLE_DECK_SIZE)
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let foundations = self.foundations.iter().enumerate();
        let columns = self.columns.iter().enumerate();
        let mut piles = vec![snapshot(PileRef::Stock, &self.stock, &[])];
        piles.extend(
            foundations.map(|(i, cards)| snapshot(PileRef::Foundation(index_ref(i)), &[], cards)),
        );
        piles
            .extend(columns.map(|(i, c)| snapshot(PileRef::Tableau(index_ref(i)), &c.down, &c.up)));
        piles
    }

    fn stock_status(&self) -> Option<StockStatus> {
        let deals_left = u32::try_from(self.stock.len().div_ceil(COLUMNS)).unwrap_or(u32::MAX);
        Some(StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: Some(deals_left),
        })
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.finishing_moves()
    }
}
