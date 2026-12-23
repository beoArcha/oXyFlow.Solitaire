//! The steps of a Spider position: the row deal and every movable run onto every column that takes
//! it (onto an empty column only the first one), ordered by what the move achieves.

mod score;

use super::position::{COLUMN_CAPACITY, COLUMNS, Position};
use crate::solver_models::face::{Face, suit};
use crate::solver_models::search::{Field, StepBuf, pack_run, unpack_run};

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver_models) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// One card from the stock onto every column.
    Deal,
}

const TAG: Field = Field::below(2);
const TAG_RUN: u8 = 0;
const TAG_DEAL: u8 = 1;
const COLUMN: Field = Field::below(COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const DEAL_SCORE: u32 = 10;
const BREAK_PENALTY: u32 = 400;

const _: () = assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);

fn col_index(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl Step {
    pub(super) fn run(from: usize, to: usize, count: usize) -> Self {
        Self::Run {
            from: col_index(from),
            to: col_index(to),
            count: col_index(count),
        }
    }

    pub(super) fn pack(self) -> Option<u16> {
        let (tag, payload) = match self {
            Self::Run { from, to, count } => {
                (TAG_RUN, pack_run((COLUMN, CARDS), (from, to, count))?)
            }
            Self::Deal => (TAG_DEAL, 0),
        };
        Some(u16::from(tag) | (payload << TAG.bits))
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match TAG.take(&mut raw)? {
            TAG_RUN => {
                let (from, to, count) = unpack_run((COLUMN, CARDS), &mut raw)?;
                Self::Run { from, to, count }
            }
            TAG_DEAL => Self::Deal,
            _ => return None,
        };
        (raw == 0).then_some(step)
    }
}

impl Position {
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        if self.can_deal() {
            out.push(Step::Deal);
        }
        let first_empty = self.first_empty_column();
        for from in 0..COLUMNS {
            self.run_moves(from, first_empty, out);
        }
    }

    fn run_moves(&self, from: usize, first_empty: Option<usize>, out: &mut StepBuf<Step>) {
        let cards = self.columns.cards(from);
        for count in 1..=self.run_len(from) {
            let card = cards[cards.len() - count];
            for to in 0..COLUMNS {
                if to == from || !self.accepts(to, card) {
                    continue;
                }
                if !self.columns.is_empty(to) || first_empty == Some(to) {
                    out.push(Step::run(from, to, count));
                }
            }
        }
    }

    /// The steps worth searching, best first. Only moves that cannot matter are left out: a whole
    /// column with nothing face down to an empty column only swaps two columns.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        out.score_and_sort_desc(|step| match step {
            Step::Deal => Some(DEAL_SCORE),
            Step::Run { from, to, count } => {
                self.score_run(usize::from(from), usize::from(to), usize::from(count))
            }
        });
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let start = self.columns.len(from) - count;
        if self.swaps_columns(from, count, to) {
            return None;
        }
        let card: Face = self.columns.cards(from)[start];
        let joins = self.top(to).is_some_and(|top| suit(top) == suit(card));
        let base = self.run_base(from, to, start, count, joins);
        let breaks = self.breaks_suit_run(from, start, card);
        Some(base.saturating_sub(u32::from(breaks) * BREAK_PENALTY))
    }

    /// A whole all-face-up column onto an empty one only swaps two columns; never searched.
    fn swaps_columns(&self, from: usize, count: usize, to: usize) -> bool {
        self.columns.is_empty(to)
            && count == self.columns.len(from)
            && self.columns.hidden(from) == 0
    }
}
