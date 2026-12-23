//! The Yukon position of the solver: the columns, the one-pass talon of Australian Patience and the
//! foundations, with the rules that say which card goes where. Which card fits onto which comes
//! from the engine's building rule.

use crate::pile::PileSnapshot;
use crate::rules::BuildRule;
use crate::solver_models::board::{Columns, Foundations, Talon, same_talon_parts, talon_parts};
use crate::solver_models::face::{self, Face, KING, rank};
use crate::solver_models::hash::PositionHash;
use crate::variant::{SINGLE_DECK_SIZE, YukonRules};

pub(super) const COLUMNS: usize = 7;
/// A Yukon column can hold the whole deck.
pub(super) const COLUMN_CAPACITY: usize = SINGLE_DECK_SIZE as usize;
pub(super) const TALON_CAPACITY: usize = 24;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    build: BuildRule,
    pub(super) columns: Columns<COLUMNS, COLUMN_CAPACITY>,
    pub(super) talon: Talon<TALON_CAPACITY>,
    pub(super) foundations: Foundations,
}

impl Position {
    /// Reads the snapshot of a game of `rules`. `None` when it does not look like one.
    pub(in crate::solver_models) fn from_piles(
        rules: YukonRules,
        piles: &[PileSnapshot],
    ) -> Option<Self> {
        let (columns, talon, foundations) = talon_parts(piles)?;
        Some(Self {
            build: rules.build(),
            columns,
            talon,
            foundations,
        })
    }

    pub(super) fn build(&self) -> BuildRule {
        self.build
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        self.build == other.build
            && same_talon_parts(
                (&self.foundations, &other.foundations),
                (&self.columns, &other.columns),
                (&self.talon, &other.talon),
            )
    }

    /// Whether `card` may be built onto `top` under the rule set's building rule.
    pub(super) fn fits(&self, top: Face, card: Face) -> bool {
        face::fits(self.build, top, card)
    }

    /// Whether a group with `card` at its bottom may go onto `column`: onto a top it fits, or a
    /// king onto an empty column.
    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        match self.columns.top(column) {
            Some(top) => self.fits(top, card),
            None => rank(card) == KING,
        }
    }

    /// Whether the cards of `column` never rise in rank from the bottom up, so the lowest card
    /// left anywhere is always on top of its column.
    pub(super) fn is_descending(&self, column: usize) -> bool {
        self.columns
            .cards(column)
            .windows(2)
            .all(|pair| rank(pair[0]) >= rank(pair[1]))
    }

    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        self.columns.feed(&mut hash);
        self.foundations.feed(&mut hash);
        self.talon.feed(&mut hash);
        hash.key()
    }
}
