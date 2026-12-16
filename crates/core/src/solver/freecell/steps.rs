//! The steps of a FreeCell position: every legal move, each once (onto an empty column or into a
//! free cell only the first one, the others are interchangeable).

use super::position::{COLUMN_CAPACITY, MAX_CELLS, MAX_COLUMNS, Position};
use crate::rules::RunTarget;
use crate::solver::face::NONE;
use crate::solver::search::{Field, StepBuf, pack_run, unpack_run};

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

const TAG: Field = Field::below(5);
const TAG_RUN: u8 = 0;
const TAG_TO_CELL: u8 = 1;
const TAG_FROM_CELL: u8 = 2;
const TAG_UP: u8 = 3;
const TAG_UP_CELL: u8 = 4;
const COLUMN: Field = Field::below(MAX_COLUMNS);
const CELL: Field = Field::below(MAX_CELLS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);

const _: () = {
    assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);
    assert!(TAG.bits + CELL.bits + COLUMN.bits <= u16::BITS);
};

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        let (tag, payload) = match self {
            Self::Run { from, to, count } => {
                (TAG_RUN, pack_run((COLUMN, CARDS), (from, to, count))?)
            }
            Self::ToCell { from } => (TAG_TO_CELL, COLUMN.checked(from)?),
            Self::FromCell { cell, to } => (
                TAG_FROM_CELL,
                CELL.checked(cell)? | (COLUMN.checked(to)? << CELL.bits),
            ),
            Self::Up { from } => (TAG_UP, COLUMN.checked(from)?),
            Self::UpCell { cell } => (TAG_UP_CELL, CELL.checked(cell)?),
        };
        Some(u16::from(tag) | (payload << TAG.bits))
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match TAG.take(&mut raw)? {
            TAG_RUN => {
                let (from, to, count) = unpack_run((COLUMN, CARDS), &mut raw)?;
                Self::Run { from, to, count }
            }
            TAG_TO_CELL => Self::ToCell {
                from: COLUMN.take(&mut raw)?,
            },
            TAG_FROM_CELL => Self::FromCell {
                cell: CELL.take(&mut raw)?,
                to: COLUMN.take(&mut raw)?,
            },
            TAG_UP => Self::Up {
                from: COLUMN.take(&mut raw)?,
            },
            TAG_UP_CELL => Self::UpCell {
                cell: CELL.take(&mut raw)?,
            },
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
        for from in (0..self.column_count).filter(|&from| !self.columns.is_empty(from)) {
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
        if self.foundations.accepts(top) {
            out.push(Step::Up { from: index(from) });
        }
        if self.free_cells() > 0 {
            out.push(Step::ToCell { from: index(from) });
        }
        let cards = self.columns.cards(from);
        let run = self.run_len(from);
        let onto_card = self.capacity(RunTarget::Occupied);
        for to in (0..self.column_count).filter(|&to| to != from) {
            let Some(target) = self.top(to) else {
                continue;
            };
            let count = (1..=run.min(onto_card))
                .find(|&count| self.fits(target, cards[cards.len() - count]));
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
                let bottom = cards[cards.len() - count];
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
        if self.foundations.accepts(card) {
            out.push(Step::UpCell { cell: index(cell) });
        }
        let first_empty = self.first_empty_column();
        for to in 0..self.column_count {
            let empty = self.columns.is_empty(to);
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
                !(self.columns.is_empty(usize::from(to))
                    && usize::from(count) == self.columns.len(usize::from(from)))
            }
            _ => true,
        });
    }
}
