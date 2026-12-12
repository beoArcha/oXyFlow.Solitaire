//! The Golf position of the solver. Columns only ever lose their top card, the stock only its top
//! card, and only the rank of the waste top matters, so a position is the column heights, the
//! stock size and that rank.

use crate::games::golf::{COLUMN_CARDS, COLUMNS};
use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{RankWrap, rank_plays_onto};
use crate::solver::face::{self, NONE, cards_of, rank, rank_groups};

pub(super) const STOCK_CAPACITY: usize = 24;
/// Empty waste sentinel (`0..=12` are Ace..King).
pub(super) const NO_WASTE: u8 = face::RANKS;
/// Column height `0..=COLUMN_CARDS` (`5 < 8`).
pub(super) const HEIGHT_BITS: u32 = 3;
/// Stock count `0..=STOCK_CAPACITY` (`24 < 32`).
pub(super) const STOCK_BITS: u32 = 5;
/// Waste rank `0..=12` or `NO_WASTE` (`13 < 16`).
pub(super) const WASTE_BITS: u32 = 4;
#[cfg(test)]
pub(super) const KEY_BITS: u32 = COLUMNS as u32 * HEIGHT_BITS + STOCK_BITS + WASTE_BITS;

#[derive(Clone)]
pub(in crate::solver) struct Position {
    columns: [[u8; COLUMN_CARDS]; COLUMNS],
    heights: [usize; COLUMNS],
    stock: [u8; STOCK_CAPACITY],
    stock_len: usize,
    waste: u8,
}

fn ranks_of(piles: &[PileSnapshot], pile: PileRef) -> impl Iterator<Item = u8> + '_ {
    cards_of(piles, pile)
        .iter()
        .map(|table_card| rank(face::face(table_card.card)))
}

impl Position {
    /// Reads the snapshot of a Golf game. `None` when it does not look like one.
    pub(in crate::solver) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        let mut position = Self {
            columns: [[NONE; COLUMN_CARDS]; COLUMNS],
            heights: [0; COLUMNS],
            stock: [NONE; STOCK_CAPACITY],
            stock_len: 0,
            waste: ranks_of(piles, PileRef::Waste).last().unwrap_or(NO_WASTE),
        };
        for column in 0..COLUMNS {
            let pile = PileRef::Tableau(u8::try_from(column).ok()?);
            for (slot, value) in position.columns[column]
                .iter_mut()
                .zip(ranks_of(piles, pile))
            {
                *slot = value;
                position.heights[column] += 1;
            }
            if cards_of(piles, pile).len() != position.heights[column] {
                return None;
            }
        }
        let stock: Vec<u8> = ranks_of(piles, PileRef::Stock).collect();
        position
            .stock
            .get_mut(..stock.len())?
            .copy_from_slice(&stock);
        position.stock_len = stock.len();
        Some(position)
    }

    /// The rank `depth` cards below the top of `column`, 0 being the top card.
    fn card_at_depth(&self, column: usize, depth: usize) -> Option<u8> {
        let index = self.heights.get(column)?.checked_sub(depth + 1)?;
        self.columns.get(column)?.get(index).copied()
    }

    pub(super) fn top(&self, column: usize) -> Option<u8> {
        self.card_at_depth(column, 0)
    }

    /// The card under the top card of `column`.
    pub(super) fn below(&self, column: usize) -> Option<u8> {
        self.card_at_depth(column, 1)
    }

    pub(super) fn can_play(&self, column: usize) -> bool {
        self.top(column).is_some_and(|top| {
            self.waste != NO_WASTE && rank_plays_onto(top, self.waste, RankWrap::NoWrap)
        })
    }

    pub(super) fn height(&self, column: usize) -> usize {
        self.heights.get(column).copied().unwrap_or(0)
    }

    pub(super) fn can_draw(&self) -> bool {
        self.stock_len > 0
    }

    /// Plays the top card of `column` onto the waste.
    pub(super) fn play(&mut self, column: usize) {
        if let Some(top) = self.top(column) {
            self.waste = top;
            self.heights[column] -= 1;
        }
    }

    /// Turns the top stock card onto the waste.
    pub(super) fn draw(&mut self) {
        if let Some(next) = self.stock_len.checked_sub(1) {
            self.stock_len = next;
            self.waste = self.stock[next];
        }
    }

    pub(super) fn is_won(&self) -> bool {
        self.heights.iter().all(|&height| height == 0)
    }

    /// True when the remaining tableau ranks form more contiguous rank groups than chains can
    /// still start. Each chain starts at the waste or at a stock card and stays inside one
    /// contiguous group of ranks, so a position with more groups than `stock_len + can_start_now`
    /// cannot be won.
    pub(super) fn is_dead(&self) -> bool {
        let mut rank_bits = 0u16;
        for (column, &height) in self.columns.iter().zip(&self.heights) {
            for &card in column.iter().take(height) {
                rank_bits |= 1 << card;
            }
        }
        if rank_bits == 0 {
            return false;
        }
        let groups = rank_groups(rank_bits, |a, b| rank_plays_onto(a, b, RankWrap::NoWrap));
        let can_start_now = usize::from((0..COLUMNS).any(|column| self.can_play(column)));
        groups > self.stock_len + can_start_now
    }

    /// Columns and the stock only lose cards from their fixed root order without recycling, and
    /// only the waste top's rank governs future plays, so these fields are the whole position.
    pub(super) fn key(&self) -> u32 {
        let mut packed = 0u32;
        for &height in &self.heights {
            packed = (packed << HEIGHT_BITS) | (height as u32);
        }
        packed = (packed << STOCK_BITS) | (self.stock_len as u32);
        (packed << WASTE_BITS) | u32::from(self.waste)
    }
}
