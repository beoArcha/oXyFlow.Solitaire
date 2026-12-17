//! The Klondike position of the solver: columns with their face-down counts, the talon (stock and
//! waste, order known), the foundation heights and where the engine keeps each foundation.

use crate::game::{DrawCount, GameOptions, GameRules, StockPasses};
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
const THREE_PASS_RECYCLES: u32 = 2;

#[derive(Clone)]
pub(in crate::solver) struct Position {
    pub(super) draw: usize,
    pub(super) any_empty: bool,
    pub(super) columns: Columns<COLUMNS, COLUMN_CAPACITY>,
    pub(super) talon: Talon<TALON_CAPACITY>,
    pub(super) foundations: Foundations,
}

fn resolve_recycles(passes: StockPasses, recycles_left: Option<u32>) -> Option<Option<u8>> {
    match passes {
        StockPasses::Unlimited => recycles_left.is_none().then_some(None),
        StockPasses::Three => {
            let left = recycles_left.unwrap_or(THREE_PASS_RECYCLES);
            let left = u8::try_from(left).ok()?;
            (u32::from(left) <= THREE_PASS_RECYCLES).then_some(Some(left))
        }
        StockPasses::One => (recycles_left.unwrap_or(0) == 0).then_some(Some(0)),
    }
}

impl Position {
    /// Reads the snapshot of a Klondike game with default options. `None` when it does not look like one.
    #[cfg(test)]
    pub(in crate::solver) fn from_piles(draw: DrawCount, piles: &[PileSnapshot]) -> Option<Self> {
        Self::from_piles_with(draw, piles, GameOptions::DEFAULT, None)
    }

    /// Reads the snapshot of a Klondike game under `options` and `recycles_left`. `None` when it
    /// does not fit.
    pub(in crate::solver) fn from_piles_with(
        draw: DrawCount,
        piles: &[PileSnapshot],
        options: GameOptions,
        recycles_left: Option<u32>,
    ) -> Option<Self> {
        let recycles_left = resolve_recycles(options.klondike_passes, recycles_left)?;
        let (columns, mut talon, foundations) = talon_parts(piles)?;
        talon.set_recycles_left(recycles_left);
        Some(Self {
            draw: usize::from(draw.facts().draw_count),
            any_empty: options.klondike_any_empty,
            columns,
            talon,
            foundations,
        })
    }

    /// Whether `card` may be put on `column`: onto its top by alternating build, onto an empty
    /// column when `any_empty`, or a king onto an empty column.
    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        match self.columns.top(column) {
            Some(top) => face::fits_alternating(top, card),
            None => self.any_empty || rank(card) == face::KING,
        }
    }

    /// Whether every pile and rule state matches `other`, column by column.
    pub(super) fn same(&self, other: &Self) -> bool {
        self.draw == other.draw
            && self.any_empty == other.any_empty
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
        if self.draw == DRAW_ONE && self.talon.recycles_left().is_none() {
            self.talon.feed_set(&mut hash);
        } else {
            self.talon.feed_ordered(&mut hash);
        }
        if let Some(left) = self.talon.recycles_left() {
            hash.feed(u64::from(left));
        }
        hash.key()
    }
}
