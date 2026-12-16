//! The Yukon position of the solver: the columns, the one-pass talon of Australian Patience and the
//! foundations, with the rules that say which card goes where and which is safe at home. Which card
//! fits onto which comes from the engine's building rule.

use crate::game::YukonRules;
use crate::pile::PileSnapshot;
use crate::rules::BuildRule;
use crate::solver::board::{Columns, Foundations, Talon, settle_foundations};
use crate::solver::face::{self, Face, KING, RANKS, rank};
use crate::solver::hash::PositionHash;
use crate::solver::search::MoveSink;

pub(super) const COLUMNS: usize = 7;
pub(super) const COLUMN_CAPACITY: usize = 52;
pub(super) const TALON_CAPACITY: usize = 24;

/// The cards one rank away from `card`, the only ones a building rule can put next to it.
fn neighbours(card: Face) -> impl Iterator<Item = Face> {
    [rank(card).checked_sub(1), Some(rank(card) + 1)]
        .into_iter()
        .flatten()
        .filter(|&near| near < RANKS)
        .flat_map(|near| (0..4u8).map(move |suit| suit * RANKS + near))
}

/// Whether every card that could be built onto `base` is home, not counting `except`.
fn hosts_nothing(build: BuildRule, home: &Foundations, base: Face, except: Face) -> bool {
    neighbours(base)
        .all(|other| home.holds(other) || other == except || !face::fits(build, base, other))
}

/// A card may go to its foundation for good when every card that could be built onto it is home
/// and would never have to come back: every card that could be built onto those is home too.
/// Being next on its foundation is not enough for the latter, as it is in Klondike (T-29): here
/// a card moves with any cards on top of it, so it may need a base before it can go home.
pub(super) fn is_safe(build: BuildRule, home: &Foundations, card: Face) -> bool {
    hosts_nothing(build, home, card, card)
        && neighbours(card)
            .filter(|&near| face::fits(build, card, near))
            .all(|near| hosts_nothing(build, home, near, card))
}

#[derive(Clone)]
pub(in crate::solver) struct Position {
    build: BuildRule,
    pub(super) columns: Columns<COLUMNS, COLUMN_CAPACITY>,
    pub(super) talon: Talon<TALON_CAPACITY>,
    pub(super) foundations: Foundations,
}

impl Position {
    /// Reads the snapshot of a game of `rules`. `None` when it does not look like one.
    pub(in crate::solver) fn from_piles(rules: YukonRules, piles: &[PileSnapshot]) -> Option<Self> {
        Some(Self {
            build: rules.build(),
            columns: Columns::from_piles(piles)?,
            talon: Talon::from_piles(piles)?,
            foundations: Foundations::from_piles(piles)?,
        })
    }

    pub(super) fn build(&self) -> BuildRule {
        self.build
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        self.build == other.build
            && self.foundations.heights() == other.foundations.heights()
            && self.columns.same(&other.columns)
            && self.talon.same(&other.talon)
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

    pub(super) fn settle_with(&mut self, sink: &mut impl MoveSink) {
        let build = self.build;
        settle_foundations(
            &mut self.foundations,
            &mut self.columns,
            &mut self.talon,
            true,
            |home, card| is_safe(build, home, card),
            sink,
        );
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
