//! The Klondike position of the solver: columns with their face-down counts, the talon (stock and
//! waste, order known), the foundation heights and where the engine keeps each foundation.

use crate::game::{DrawCount, GameRules};
use crate::pile::PileSnapshot;
use crate::solver::board::{
    Columns, Foundations, SUITS as BOARD_SUITS, Talon, same_talon_parts, talon_parts,
};
use crate::solver::face::{self, Face, rank};
use crate::solver::hash::PositionHash;

pub(super) const COLUMNS: usize = 7;
pub(super) const SUITS: usize = BOARD_SUITS;
pub(super) const DECK: u8 = 52;
/// The draw count of a draw-1 talon.
pub(super) const DRAW_ONE: usize = 1;
pub(super) const COLUMN_CAPACITY: usize = 20;
pub(super) const TALON_CAPACITY: usize = 24;

#[derive(Clone)]
pub(in crate::solver) struct Position {
    pub(super) draw: usize,
    pub(super) columns: Columns<COLUMNS, COLUMN_CAPACITY>,
    pub(super) talon: Talon<TALON_CAPACITY>,
    pub(super) foundations: Foundations,
}

impl Position {
    /// Reads the snapshot of a Klondike game. `None` when it does not look like one.
    pub(in crate::solver) fn from_piles(draw: DrawCount, piles: &[PileSnapshot]) -> Option<Self> {
        let (columns, talon, foundations) = talon_parts(piles)?;
        Some(Self {
            draw: usize::from(draw.facts().draw_count),
            columns,
            talon,
            foundations,
        })
    }

    /// Whether `card` may be put on `column`: onto its top by alternating build, or a king onto an
    /// empty column.
    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        match self.columns.top(column) {
            Some(top) => face::fits_alternating(top, card),
            None => rank(card) == face::KING,
        }
    }

    /// Whether every pile holds the same cards as in `other`, column by column.
    pub(super) fn same(&self, other: &Self) -> bool {
        self.draw == other.draw
            && same_talon_parts(
                (&self.foundations, &other.foundations),
                (&self.columns, &other.columns),
                (&self.talon, &other.talon),
            )
    }

    pub(super) fn is_won(&self) -> bool {
        self.foundations.are_full()
    }

    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        self.columns.feed(&mut hash);
        self.foundations.feed(&mut hash);
        if self.draw == DRAW_ONE {
            self.talon.feed_set(&mut hash);
        } else {
            self.talon.feed_ordered(&mut hash);
        }
        hash.key()
    }
}
