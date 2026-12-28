//! The TriPeaks position of the solver: which of the 28 peak cards remain (a bit mask), the
//! stock ranks and length, and the waste top rank.

use crate::pile::{PileRef, PileSnapshot};
use crate::rules::RankWrap;
use crate::solver_models::face::{NONE, cards_of, rank};
use crate::solver_models::waste::RankStock;
use crate::table_shape::tripeaks::{POSITIONS, ROW_LENS, ROWS, children_of};
use crate::variant::GameOptions;

#[cfg(test)]
pub(super) use crate::solver_models::waste::{NO_WASTE, STOCK_BITS, STOCK_CAPACITY, WASTE_BITS};
#[cfg(test)]
pub(super) const MASK_BITS: u32 = POSITIONS as u32;
#[cfg(test)]
pub(super) const KEY_BITS: u32 = MASK_BITS + STOCK_BITS + WASTE_BITS;

const fn build_table() -> ([(u8, u8); POSITIONS], [u32; POSITIONS]) {
    let mut places = [(0, 0); POSITIONS];
    let mut row_starts = [0usize; ROWS];
    let mut at = 0;
    let mut row = 0;
    while row < ROWS {
        row_starts[row] = at;
        let mut index = 0;
        while index < ROW_LENS[row] {
            places[at] = (row as u8, index as u8);
            at += 1;
            index += 1;
        }
        row += 1;
    }
    let mut covers = [0u32; POSITIONS];
    let mut slot = 0;
    while slot < POSITIONS {
        let (r, idx) = (places[slot].0 as usize, places[slot].1 as usize);
        if let Some([left, right]) = children_of(r, idx) {
            let base = row_starts[r + 1];
            covers[slot] = (1 << (base + left)) | (1 << (base + right));
        }
        slot += 1;
    }
    (places, covers)
}

const TABLE: ([(u8, u8); POSITIONS], [u32; POSITIONS]) = build_table();
pub(super) const PLACES: [(u8, u8); POSITIONS] = TABLE.0;
pub(super) const COVERS: [u32; POSITIONS] = TABLE.1;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) ranks: [u8; POSITIONS],
    pub(super) mask: u32,
    pub(super) wrap: RankWrap,
    stock: RankStock,
}

impl Position {
    /// Reads the snapshot of a TriPeaks game. `None` when it does not look like one.
    #[cfg(test)]
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        Self::from_piles_with(piles, GameOptions::DEFAULT)
    }

    /// Reads the snapshot of a TriPeaks game under `options`. `None` when it does not look like one.
    pub(in crate::solver_models) fn from_piles_with(
        piles: &[PileSnapshot],
        options: GameOptions,
    ) -> Option<Self> {
        let mut ranks = [NONE; POSITIONS];
        let mut mask = 0;
        for (at, &(row, index)) in PLACES.iter().enumerate() {
            let cards = cards_of(piles, PileRef::Pyramid { row, index });
            if let Some(card) = cards.first() {
                ranks[at] = rank(crate::solver_models::face::face(card.card));
                mask |= 1 << at;
            }
        }
        Some(Self {
            ranks,
            mask,
            wrap: RankWrap::from_bool(!options.tripeaks_no_wrap),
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
        self.is_free(at) && self.stock.can_play_rank(self.ranks[at], self.wrap)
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

    /// True when remaining peak ranks cannot be cleared by any sequence of chains.
    pub(super) fn is_dead(&self) -> bool {
        let mut counts = [0u8; crate::rules::RANKS as usize];
        for at in 0..POSITIONS {
            if self.mask & (1 << at) != 0 {
                counts[usize::from(self.ranks[at])] += 1;
            }
        }
        let can_start_now = (0..POSITIONS).any(|at| self.can_play(at));
        self.stock
            .is_dead_with_counts(&counts, self.wrap, false, can_start_now)
    }

    pub(super) fn key(&self) -> u64 {
        self.stock.pack_tail(u64::from(self.mask))
    }
}
