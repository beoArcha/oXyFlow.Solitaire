//! The Klondike position of the solver: columns with their face-down counts, the talon (stock and
//! waste, order known), the foundation heights and where the engine keeps each foundation.

use crate::pile::PileSnapshot;
use crate::solver_models::board::{
    Columns, Foundations, SUITS as BOARD_SUITS, Talon, same_talon_parts, talon_parts,
};
use crate::solver_models::face::{self, Face, rank};
use crate::solver_models::hash::PositionHash;
use crate::variant::{DrawCount, GameOptions, SINGLE_DECK_SIZE, StockPasses};

pub(super) const COLUMNS: usize = 7;
pub(super) const SUITS: usize = BOARD_SUITS;
pub(super) const DECK: u8 = SINGLE_DECK_SIZE as u8;
/// The draw count of a draw-1 talon.
pub(super) const DRAW_ONE: usize = 1;
pub(super) const COLUMN_CAPACITY: usize = 20;
pub(super) const TALON_CAPACITY: usize = 24;
const THREE_PASS_RECYCLES: u32 = 2;

/// Default node budget when `klondike_passes` is limited (`Three` or `One`): the highest round
/// budget whose 192-bit search (`klondike_any_empty`, 22.42 MiB calc) fits the 32 MiB cap for
/// two solver lanes running together, alongside Golf (9.22 MiB).
const LIMITED_PASSES_BUDGET: u64 = 350_000;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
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
    pub(super) fn covers(options: GameOptions) -> bool {
        GameOptions {
            klondike_passes: StockPasses::Unlimited,
            klondike_any_empty: false,
            ..options
        }
        .is_default()
    }

    pub(super) fn budget_for(default_budget: u64, options: GameOptions) -> u64 {
        match options.klondike_passes {
            StockPasses::Unlimited => default_budget,
            StockPasses::Three | StockPasses::One => LIMITED_PASSES_BUDGET,
        }
    }

    pub(super) fn is_heavy(options: GameOptions) -> bool {
        !matches!(options.klondike_passes, StockPasses::Unlimited)
    }
    /// Reads the snapshot of a Klondike game with default options. `None` when it does not look like one.
    #[cfg(test)]
    pub(in crate::solver_models) fn from_piles(
        draw: DrawCount,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        Self::from_piles_with(draw, piles, GameOptions::DEFAULT, None)
    }

    /// Reads the snapshot of a Klondike game under `options` and `recycles_left`. `None` when it
    /// does not fit.
    pub(in crate::solver_models) fn from_piles_with(
        draw: DrawCount,
        piles: &[PileSnapshot],
        options: GameOptions,
        recycles_left: Option<u32>,
    ) -> Option<Self> {
        let recycles_left = resolve_recycles(options.klondike_passes, recycles_left)?;
        let (columns, mut talon, foundations) = talon_parts(piles)?;
        talon.set_recycles_left(recycles_left);
        Some(Self {
            draw: usize::from(draw.cards()),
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
