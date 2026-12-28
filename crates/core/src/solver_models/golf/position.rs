//! The Golf position of the solver. Columns only ever lose their top card, the stock only its top
//! card, and only the rank of the waste top matters, so a position is the column heights, the
//! stock size and that rank.

use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{RankWrap, rank_plays_onto_with_king_stops};
use crate::solver_models::face::{NONE, cards_of};
use crate::solver_models::waste::{RankStock, ranks_of};
use crate::table_shape::golf::{COLUMN_CARDS, COLUMNS};
use crate::variant::GameOptions;

pub(super) const HEIGHT_BITS: u32 = 3;
#[cfg(test)]
pub(super) use crate::solver_models::waste::{NO_WASTE, STOCK_BITS, STOCK_CAPACITY, WASTE_BITS};
#[cfg(test)]
pub(super) const KEY_BITS: u32 = COLUMNS as u32 * HEIGHT_BITS + STOCK_BITS + WASTE_BITS;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    columns: [[u8; COLUMN_CARDS]; COLUMNS],
    heights: [usize; COLUMNS],
    wrap: RankWrap,
    king_stops: bool,
    stock: RankStock,
}

impl Position {
    /// Reads the snapshot of a Golf game. `None` when it does not look like one.
    #[cfg(test)]
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        Self::from_piles_with(piles, GameOptions::DEFAULT)
    }

    /// Reads the snapshot of a Golf game under `options`. `None` when it does not look like one.
    pub(in crate::solver_models) fn from_piles_with(
        piles: &[PileSnapshot],
        options: GameOptions,
    ) -> Option<Self> {
        let mut columns = [[NONE; COLUMN_CARDS]; COLUMNS];
        let mut heights = [0; COLUMNS];
        for column in 0..COLUMNS {
            let pile = PileRef::Tableau(u8::try_from(column).ok()?);
            for (slot, value) in columns[column].iter_mut().zip(ranks_of(piles, pile)) {
                *slot = value;
                heights[column] += 1;
            }
            if cards_of(piles, pile).len() != heights[column] {
                return None;
            }
        }
        Some(Self {
            columns,
            heights,
            wrap: RankWrap::from_bool(options.golf_wrap),
            king_stops: options.golf_king_stops,
            stock: RankStock::from_piles(piles)?,
        })
    }

    fn card_at_depth(&self, column: usize, depth: usize) -> Option<u8> {
        let index = self.heights.get(column)?.checked_sub(depth + 1)?;
        self.columns.get(column)?.get(index).copied()
    }

    pub(super) fn top(&self, column: usize) -> Option<u8> {
        self.card_at_depth(column, 0)
    }

    pub(super) fn below(&self, column: usize) -> Option<u8> {
        self.card_at_depth(column, 1)
    }

    pub(super) fn plays_onto(&self, played: u8, onto: u8) -> bool {
        rank_plays_onto_with_king_stops(played, onto, self.wrap, self.king_stops)
    }

    pub(super) fn can_play(&self, column: usize) -> bool {
        self.top(column).is_some_and(|top| {
            self.stock
                .can_play_rank_with(top, self.wrap, self.king_stops)
        })
    }

    pub(super) fn height(&self, column: usize) -> usize {
        self.heights.get(column).copied().unwrap_or(0)
    }

    pub(super) fn can_draw(&self) -> bool {
        self.stock.can_draw()
    }

    pub(super) fn play(&mut self, column: usize) {
        if let Some(top) = self.top(column) {
            self.stock.play_rank(top);
            self.heights[column] -= 1;
        }
    }

    pub(super) fn draw(&mut self) {
        self.stock.draw();
    }

    pub(super) fn is_won(&self) -> bool {
        self.heights.iter().all(|&height| height == 0)
    }

    /// True when remaining tableau ranks cannot be cleared by any sequence of chains.
    pub(super) fn is_dead(&self) -> bool {
        let mut counts = [0u8; crate::rules::RANKS as usize];
        for (column, &height) in self.columns.iter().zip(&self.heights) {
            for &card in column.iter().take(height) {
                counts[usize::from(card)] += 1;
            }
        }
        let can_start_now = (0..COLUMNS).any(|column| self.can_play(column));
        self.stock
            .is_dead_with_counts(&counts, self.wrap, self.king_stops, can_start_now)
    }

    pub(super) fn key(&self) -> u32 {
        let mut packed = 0u64;
        for &height in &self.heights {
            packed = (packed << HEIGHT_BITS) | (height as u64);
        }
        self.stock.pack_tail(packed) as u32
    }
}
