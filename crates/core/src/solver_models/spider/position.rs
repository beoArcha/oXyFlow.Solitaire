//! The Spider position of the solver: ten columns with their face-down counts, the stock in the
//! order it will be dealt, and the number of complete runs already collected.

use crate::pile::{PileRef, PileSnapshot};
use crate::rules::BuildRule;
use crate::solver_models::board::Columns;
use crate::solver_models::face::{self, Face, NONE, fill, rank};
use crate::solver_models::hash::PositionHash;
use crate::variant::GameOptions;

pub(super) const COLUMNS: usize = 10;
pub(super) const RUN: usize = 13;
const RUN_CARDS: u8 = RUN as u8;
pub(super) const RUNS_TO_WIN: u8 = 8;
pub(super) const COLUMN_CAPACITY: usize = 104;
pub(super) const STOCK_CAPACITY: usize = 50;

#[derive(Clone)]
pub(in crate::solver_models) struct Position {
    pub(super) deal_empty: bool,
    pub(super) columns: Columns<COLUMNS, COLUMN_CAPACITY>,
    pub(super) stock: [Face; STOCK_CAPACITY],
    pub(super) stock_len: usize,
    pub(super) removed: u8,
}

impl Position {
    /// Reads the snapshot of a Spider game with default options. `None` when it does not look like one.
    #[cfg(test)]
    pub(in crate::solver_models) fn from_piles(piles: &[PileSnapshot]) -> Option<Self> {
        Self::from_piles_with(piles, GameOptions::DEFAULT)
    }

    /// Reads the snapshot of a Spider game under `options`. `None` when it does not look like one.
    pub(in crate::solver_models) fn from_piles_with(
        piles: &[PileSnapshot],
        options: GameOptions,
    ) -> Option<Self> {
        let mut stock = [NONE; STOCK_CAPACITY];
        let stock_len = usize::from(fill(&mut stock, face::cards_of(piles, PileRef::Stock))?);
        let collected = piles
            .iter()
            .filter(|snapshot| matches!(snapshot.pile, PileRef::Foundation(_)))
            .filter(|snapshot| !snapshot.cards.is_empty())
            .count();
        Some(Self {
            deal_empty: options.spider_deal_empty,
            columns: Columns::from_piles(piles)?,
            stock,
            stock_len,
            removed: u8::try_from(collected).ok()?,
        })
    }

    pub(super) fn top(&self, column: usize) -> Option<Face> {
        self.columns.top(column)
    }

    pub(super) fn face_up(&self, column: usize) -> usize {
        self.columns.face_up(column).len()
    }

    /// The length of the same-suit descending tail of `column`: the cards that move together.
    pub(super) fn run_len(&self, column: usize) -> usize {
        let up = self.columns.face_up(column);
        let linked = up
            .windows(2)
            .rev()
            .take_while(|pair| face::fits(BuildRule::DownSameSuit, pair[0], pair[1]))
            .count();
        if up.is_empty() { 0 } else { linked + 1 }
    }

    pub(super) fn accepts(&self, column: usize, card: Face) -> bool {
        self.top(column)
            .is_none_or(|top| rank(top) == rank(card) + 1)
    }

    pub(super) fn can_deal(&self) -> bool {
        self.stock_len > 0 && (self.deal_empty || self.columns.first_empty().is_none())
    }

    pub(super) fn first_empty_column(&self) -> Option<usize> {
        self.columns.first_empty()
    }

    /// Moves a complete king-to-ace run off the top of `column`, then turns over what it covered.
    fn collect(&mut self, column: usize) {
        let up = self.columns.face_up(column);
        if up.len() < RUN {
            return;
        }
        let run = &up[up.len() - RUN..];
        let complete = rank(run[0]) == face::KING
            && run
                .windows(2)
                .all(|pair| face::fits(BuildRule::DownSameSuit, pair[0], pair[1]));
        if complete {
            self.columns.drop_top(column, RUN_CARDS);
            self.removed += 1;
        }
    }

    pub(super) fn move_run(&mut self, from: usize, to: usize, count: usize) {
        self.columns
            .move_top(from, to, u8::try_from(count).unwrap_or(u8::MAX));
        self.collect(to);
    }

    pub(super) fn deal_row(&mut self) {
        for column in 0..COLUMNS {
            if self.stock_len == 0 {
                break;
            }
            self.stock_len -= 1;
            self.columns.push(column, self.stock[self.stock_len]);
        }
        for column in 0..COLUMNS {
            self.collect(column);
        }
    }

    pub(super) fn is_won(&self) -> bool {
        self.removed == RUNS_TO_WIN
    }

    pub(super) fn total_cards(&self) -> usize {
        self.columns.total_cards() + self.stock_len + RUN * usize::from(self.removed)
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        self.deal_empty == other.deal_empty
            && self.columns.same(&other.columns)
            && self.stock_len == other.stock_len
            && self.removed == other.removed
            && self.stock[..self.stock_len] == other.stock[..other.stock_len]
    }

    pub(super) fn key(&self) -> u128 {
        let mut hash = PositionHash::new();
        self.columns.feed(&mut hash);
        hash.feed(u64::try_from(self.stock_len).unwrap_or(0));
        hash.feed(u64::from(self.removed));
        hash.key()
    }
}
