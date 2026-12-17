//! The TriPeaks position of the solver: which of the 28 peak cards remain (a bit mask), the
//! stock ranks and length, and the waste top rank.

use crate::games::tripeaks::{POSITIONS, ROW_LENS, ROWS, children_of};
use crate::pile::{PileRef, PileSnapshot};
use crate::rules::RankWrap;
use crate::solver::face::{NONE, cards_of, rank};
use crate::solver::waste::RankStock;

#[cfg(test)]
pub(super) use crate::solver::waste::{NO_WASTE, STOCK_BITS, STOCK_CAPACITY, WASTE_BITS};
#[cfg(test)]
pub(super) const MASK_BITS: u32 = POSITIONS as u32;
#[cfg(test)]
pub(super) const KEY_BITS: u32 = MASK_BITS + STOCK_BITS + WASTE_BITS;

const fn row_start(row: usize) -> usize {
    let mut start = 0;
    let mut r = 0;
    while r < row {
        start += ROW_LENS[r];
        r += 1;
    }
    start
}

const fn layout() -> [(u8, u8); POSITIONS] {
    let mut places = [(0, 0); POSITIONS];
    let mut at = 0;
    let mut row = 0;
    while row < ROWS {
        let mut index = 0;
        while index < ROW_LENS[row] {
            places[at] = (row as u8, index as u8);
            at += 1;
            index += 1;
        }
        row += 1;
    }
    places
}

const fn covers() -> [u32; POSITIONS] {
    let mut table = [0u32; POSITIONS];
    let places = layout();
    let mut at = 0;
    while at < POSITIONS {
        let (row, index) = (places[at].0 as usize, places[at].1 as usize);
        if let Some([left, right]) = children_of(row, index) {
            let base = row_start(row + 1);
            table[at] = (1 << (base + left)) | (1 << (base + right));
        }
        at += 1;
    }
    table
}

pub(super) const PLACES: [(u8, u8); POSITIONS] = layout();
pub(super) const COVERS: [u32; POSITIONS] = covers();

#[derive(Clone)]
pub(in crate::solver) struct Position {
    pub(super) ranks: [u8; POSITIONS],
    pub(super) mask: u32,
    stock: RankStock,
}

impl Position {
    /// Reads the snapshot of a TriPeaks game. `None` when it does not look like one.
    pub(in crate::solver) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        let mut ranks = [NONE; POSITIONS];
        let mut mask = 0;
        for (at, &(row, index)) in PLACES.iter().enumerate() {
            let cards = cards_of(piles, PileRef::Pyramid { row, index });
            if let Some(card) = cards.first() {
                ranks[at] = rank(crate::solver::face::face(card.card));
                mask |= 1 << at;
            }
        }
        Some(Self {
            ranks,
            mask,
            stock: RankStock::from_piles(piles)?,
        })
    }

    pub(super) fn is_free_under(mask: u32, at: usize) -> bool {
        mask & (1 << at) != 0 && mask & COVERS[at] == 0
    }

    pub(super) fn is_free(&self, at: usize) -> bool {
        Self::is_free_under(self.mask, at)
    }

    pub(super) fn can_play(&self, at: usize) -> bool {
        self.is_free(at) && self.stock.can_play_rank(self.ranks[at], RankWrap::Wrap)
    }

    pub(super) fn can_draw(&self) -> bool {
        self.stock.can_draw()
    }

    pub(super) fn play(&mut self, at: usize) {
        self.mask &= !(1 << at);
        self.stock.play_rank(self.ranks[at]);
    }

    pub(super) fn draw(&mut self) {
        self.stock.draw();
    }

    pub(super) fn is_won(&self) -> bool {
        self.mask == 0
    }

    /// True when remaining peak ranks form more circular rank groups than chains can start.
    pub(super) fn is_dead(&self) -> bool {
        let mut rank_bits = 0u16;
        for at in 0..POSITIONS {
            if self.mask & (1 << at) != 0 {
                rank_bits |= 1 << self.ranks[at];
            }
        }
        let can_start_now = (0..POSITIONS).any(|at| self.can_play(at));
        self.stock.is_dead(rank_bits, RankWrap::Wrap, can_start_now)
    }

    pub(super) fn key(&self) -> u64 {
        self.stock.pack_tail(u64::from(self.mask))
    }
}
