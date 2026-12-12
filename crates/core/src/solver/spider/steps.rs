//! The steps of a Spider position: the row deal and every movable run onto every column that takes
//! it (onto an empty column only the first one), ordered by what the move achieves.

use super::position::{COLUMN_CAPACITY, COLUMNS, Position, RUN};
use crate::solver::face::{Face, suit};
use crate::solver::search::{StepBuf, take_step_bits};

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// One card from the stock onto every column.
    Deal,
}

const TAG_BITS: u32 = 1;
const TAG_RUN: u8 = 0;
const TAG_DEAL: u8 = 1;
const COL_BITS: u32 = 4;
const COUNT_BITS: u32 = 7;

const _: () = {
    assert!(COLUMNS <= (1 << COL_BITS));
    assert!(COLUMN_CAPACITY < (1 << COUNT_BITS));
    assert!(TAG_BITS + COL_BITS + COL_BITS + COUNT_BITS <= u16::BITS);
};

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        match self {
            Self::Run { from, to, count } => {
                if usize::from(from) >= COLUMNS
                    || usize::from(to) >= COLUMNS
                    || count == 0
                    || usize::from(count) > COLUMN_CAPACITY
                {
                    return None;
                }
                let payload = u16::from(from)
                    | (u16::from(to) << COL_BITS)
                    | (u16::from(count) << (2 * COL_BITS));
                Some(u16::from(TAG_RUN) | (payload << TAG_BITS))
            }
            Self::Deal => Some(u16::from(TAG_DEAL)),
        }
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match take_step_bits(&mut raw, TAG_BITS) {
            TAG_RUN => {
                let (from, to, count) = (
                    take_step_bits(&mut raw, COL_BITS),
                    take_step_bits(&mut raw, COL_BITS),
                    take_step_bits(&mut raw, COUNT_BITS),
                );
                (usize::from(from) < COLUMNS
                    && usize::from(to) < COLUMNS
                    && count > 0
                    && usize::from(count) <= COLUMN_CAPACITY)
                    .then_some(Self::Run { from, to, count })?
            }
            TAG_DEAL => Self::Deal,
            _ => return None,
        };
        (raw == 0).then_some(step)
    }
}

fn index(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl Position {
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        if self.can_deal() {
            out.push(Step::Deal);
        }
        for from in (0..super::position::COLUMNS).filter(|&from| self.len[from] > 0) {
            self.run_moves(from, out);
        }
    }

    fn run_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let first_empty = self.first_empty_column();
        for count in 1..=self.run_len(from) {
            let card = self.cols[from][self.len[from] - count];
            for to in (0..super::position::COLUMNS).filter(|&to| to != from) {
                let empty = self.len[to] == 0;
                if self.accepts(to, card) && (!empty || first_empty == Some(to)) {
                    out.push(Step::Run {
                        from: index(from),
                        to: index(to),
                        count: index(count),
                    });
                }
            }
        }
    }

    /// The steps worth searching, best first. Only moves that cannot matter are left out: a whole
    /// column with nothing face down to an empty column only swaps two columns.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }

    fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Deal => Some(10),
            Step::Run { from, to, count } => {
                self.score_run(usize::from(from), usize::from(to), usize::from(count))
            }
        }
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let start = self.len[from] - count;
        if self.swaps_columns(from, count, to) {
            return None;
        }
        let card: Face = self.cols[from][start];
        let joins = self.joins_suit(to, card);
        let base = self.run_base(from, to, start, count, joins);
        let breaks = self.breaks_suit_run(from, start, card);
        Some(base.saturating_sub(u32::from(breaks) * 400))
    }

    /// A whole all-face-up column onto an empty one only swaps two columns; never searched.
    fn swaps_columns(&self, from: usize, count: usize, to: usize) -> bool {
        self.len[to] == 0 && count == self.len[from] && self.hidden[from] == 0
    }

    /// Whether the moved card lands on a card of its own suit.
    fn joins_suit(&self, to: usize, card: Face) -> bool {
        self.top(to).is_some_and(|top| suit(top) == suit(card))
    }

    /// The value of the move before the penalty for what it breaks apart.
    fn run_base(&self, from: usize, to: usize, start: usize, count: usize, joins: bool) -> u32 {
        if joins {
            self.joined_base(to, count)
        } else {
            self.plain_base(from, to, start)
        }
    }

    /// A move onto its own suit: completing a run first, a longer join next.
    fn joined_base(&self, to: usize, count: usize) -> u32 {
        let chain = self.run_len(to) + count;
        if chain >= RUN {
            3000
        } else {
            1000 + 20 * u32::try_from(chain).unwrap_or(0)
        }
    }

    /// A move onto another suit: the reveal first, then emptying a column, the least last.
    fn plain_base(&self, from: usize, to: usize, start: usize) -> u32 {
        if start == self.hidden[from] && self.hidden[from] > 0 {
            900 + u32::try_from(self.hidden[from]).unwrap_or(0)
        } else if self.len[to] == 0 {
            80
        } else {
            100
        }
    }

    /// Whether the card left behind still continues a same-suit run.
    fn breaks_suit_run(&self, from: usize, start: usize, card: Face) -> bool {
        start > self.hidden[from]
            && self.cols[from][start - 1] / 13 == card / 13
            && self.cols[from][start - 1] % 13 == card % 13 + 1
    }
}
