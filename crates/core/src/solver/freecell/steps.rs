//! The steps of a FreeCell position: every legal move, each once (onto an empty column or into a
//! free cell only the first one, the others are interchangeable).

use super::position::{COLUMN_CAPACITY, MAX_CELLS, MAX_COLUMNS, Position};
use crate::rules::RunTarget;
use crate::solver::face::NONE;
use crate::solver::search::{StepBuf, take_step_bits};

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// The top card of a column into the first free cell.
    ToCell { from: u8 },
    /// A cell card onto a column.
    FromCell { cell: u8, to: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// A cell card onto its foundation.
    UpCell { cell: u8 },
}

const TAG_BITS: u32 = 3;
const TAG_RUN: u8 = 0;
const TAG_TO_CELL: u8 = 1;
const TAG_FROM_CELL: u8 = 2;
const TAG_UP: u8 = 3;
const TAG_UP_CELL: u8 = 4;
const COL_BITS: u32 = 4;
const CELL_BITS: u32 = 3;
const COUNT_BITS: u32 = 5;

const _: () = {
    assert!(MAX_COLUMNS <= (1 << COL_BITS));
    assert!(MAX_CELLS <= (1 << CELL_BITS));
    assert!(COLUMN_CAPACITY < (1 << COUNT_BITS));
    assert!(TAG_BITS + COL_BITS + COL_BITS + COUNT_BITS <= u16::BITS);
    assert!(TAG_BITS + CELL_BITS + COL_BITS <= u16::BITS);
};

fn checked_col(value: u8) -> Option<u16> {
    (usize::from(value) < MAX_COLUMNS).then_some(u16::from(value))
}

fn checked_cell(value: u8) -> Option<u16> {
    (usize::from(value) < MAX_CELLS).then_some(u16::from(value))
}

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        let (tag, payload) = match self {
            Self::Run { from, to, count } => {
                if count == 0 || usize::from(count) > COLUMN_CAPACITY {
                    return None;
                }
                let p = checked_col(from)?
                    | (checked_col(to)? << COL_BITS)
                    | (u16::from(count) << (2 * COL_BITS));
                (TAG_RUN, p)
            }
            Self::ToCell { from } => (TAG_TO_CELL, checked_col(from)?),
            Self::FromCell { cell, to } => (
                TAG_FROM_CELL,
                checked_cell(cell)? | (checked_col(to)? << CELL_BITS),
            ),
            Self::Up { from } => (TAG_UP, checked_col(from)?),
            Self::UpCell { cell } => (TAG_UP_CELL, checked_cell(cell)?),
        };
        Some(u16::from(tag) | (payload << TAG_BITS))
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match take_step_bits(&mut raw, TAG_BITS) {
            TAG_RUN => {
                let (from, to, count) = (
                    take_step_bits(&mut raw, COL_BITS),
                    take_step_bits(&mut raw, COL_BITS),
                    take_step_bits(&mut raw, COUNT_BITS),
                );
                (usize::from(from) < MAX_COLUMNS
                    && usize::from(to) < MAX_COLUMNS
                    && count > 0
                    && usize::from(count) <= COLUMN_CAPACITY)
                    .then_some(Self::Run { from, to, count })?
            }
            TAG_TO_CELL => {
                let from = take_step_bits(&mut raw, COL_BITS);
                (usize::from(from) < MAX_COLUMNS).then_some(Self::ToCell { from })?
            }
            TAG_FROM_CELL => {
                let cell = take_step_bits(&mut raw, CELL_BITS);
                let to = take_step_bits(&mut raw, COL_BITS);
                (usize::from(cell) < MAX_CELLS && usize::from(to) < MAX_COLUMNS)
                    .then_some(Self::FromCell { cell, to })?
            }
            TAG_UP => {
                let from = take_step_bits(&mut raw, COL_BITS);
                (usize::from(from) < MAX_COLUMNS).then_some(Self::Up { from })?
            }
            TAG_UP_CELL => {
                let cell = take_step_bits(&mut raw, CELL_BITS);
                (usize::from(cell) < MAX_CELLS).then_some(Self::UpCell { cell })?
            }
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
        for from in (0..self.column_count).filter(|&from| self.len[from] > 0) {
            self.column_moves(from, out);
        }
        for cell in (0..self.cell_count).filter(|&cell| self.cells[cell] != NONE) {
            self.cell_moves(cell, out);
        }
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let Some(top) = self.top(from) else {
            return;
        };
        if self.foundation_accepts(top) {
            out.push(Step::Up { from: index(from) });
        }
        if self.free_cells() > 0 {
            out.push(Step::ToCell { from: index(from) });
        }
        let run = self.run_len(from);
        let onto_card = self.capacity(RunTarget::Occupied);
        for to in (0..self.column_count).filter(|&to| to != from) {
            let Some(target) = self.top(to) else {
                continue;
            };
            let count = (1..=run.min(onto_card))
                .find(|&count| self.fits(target, self.cols[from][self.len[from] - count]));
            if let Some(count) = count {
                out.push(Step::Run {
                    from: index(from),
                    to: index(to),
                    count: index(count),
                });
            }
        }
        if let Some(empty) = self.first_empty_column() {
            for count in 1..=run.min(self.capacity(RunTarget::Empty)) {
                let bottom = self.cols[from][self.len[from] - count];
                if self.accepts(empty, bottom) {
                    out.push(Step::Run {
                        from: index(from),
                        to: index(empty),
                        count: index(count),
                    });
                }
            }
        }
    }

    fn cell_moves(&self, cell: usize, out: &mut StepBuf<Step>) {
        let card = self.cells[cell];
        if self.foundation_accepts(card) {
            out.push(Step::UpCell { cell: index(cell) });
        }
        let first_empty = self.first_empty_column();
        for to in 0..self.column_count {
            let empty = self.len[to] == 0;
            if self.accepts(to, card) && (!empty || first_empty == Some(to)) {
                out.push(Step::FromCell {
                    cell: index(cell),
                    to: index(to),
                });
            }
        }
    }

    /// The steps worth searching. Only moves that cannot matter are left out: a whole column to an
    /// empty column only swaps two columns.
    pub(super) fn useful(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        out.retain(|step| match step {
            Step::Run { from, to, count } => {
                !(self.len[usize::from(to)] == 0
                    && usize::from(count) == self.len[usize::from(from)])
            }
            _ => true,
        });
    }
}
