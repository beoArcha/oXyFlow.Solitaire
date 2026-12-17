//! The steps of a Klondike position: every direct move, the talon plays that need stock draws first,
//! and the pruned, ordered list the search walks.

use super::is_safe;
use super::position::{COLUMN_CAPACITY, COLUMNS, Position, SUITS, TALON_CAPACITY};
use crate::solver::board::Talon;
use crate::solver::face::Face;
use crate::solver::search::{Field, StepBuf, pack_run, unpack_run};

/// Where a card from the talon goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Dest {
    Foundation,
    Column(u8),
}

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// The top `count` cards of a column onto another column.
    Run { from: u8, to: u8, count: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// `draws` stock moves, then the waste top to `to`. `draws` is 0 for the current waste top.
    Talon { draws: u8, to: Dest },
    /// The top card of the foundation of `suit` back onto a column.
    Down { suit: u8, to: u8 },
}

/// More stock moves than a full pass through the talon can need.
const MAX_DRAWS: u8 = 64;

const TAG: Field = Field::below(4);
const TAG_RUN: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_TALON: u8 = 2;
const TAG_DOWN: u8 = 3;
const COLUMN: Field = Field::below(COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const DRAWS: Field = Field::below(MAX_DRAWS as usize + 1);
/// A column, or [`COLUMNS`] for the foundation.
const DEST: Field = Field::below(COLUMNS + 1);
const SUIT: Field = Field::below(SUITS);

const _: () = {
    assert!(TAG.bits + 2 * COLUMN.bits + CARDS.bits <= u16::BITS);
    assert!(TAG.bits + DRAWS.bits + DEST.bits <= u16::BITS);
    assert!(TAG.bits + SUIT.bits + COLUMN.bits <= u16::BITS);
};

impl Step {
    pub(super) fn pack(self) -> Option<u16> {
        let (tag, payload) = match self {
            Self::Run { from, to, count } => {
                (TAG_RUN, pack_run((COLUMN, CARDS), (from, to, count))?)
            }
            Self::Up { from } => (TAG_UP, COLUMN.checked(from)?),
            Self::Talon { draws, to } => {
                let dest = match to {
                    Dest::Foundation => COLUMNS as u16,
                    Dest::Column(column) => COLUMN.checked(column)?,
                };
                (TAG_TALON, DRAWS.checked(draws)? | (dest << DRAWS.bits))
            }
            Self::Down { suit, to } => (
                TAG_DOWN,
                SUIT.checked(suit)? | (COLUMN.checked(to)? << SUIT.bits),
            ),
        };
        Some(u16::from(tag) | (payload << TAG.bits))
    }

    pub(super) fn unpack(mut raw: u16) -> Option<Self> {
        let step = match TAG.take(&mut raw)? {
            TAG_RUN => {
                let (from, to, count) = unpack_run((COLUMN, CARDS), &mut raw)?;
                Self::Run { from, to, count }
            }
            TAG_UP => Self::Up {
                from: COLUMN.take(&mut raw)?,
            },
            TAG_TALON => Self::Talon {
                draws: DRAWS.take(&mut raw)?,
                to: match DEST.take(&mut raw)? {
                    dest if usize::from(dest) == COLUMNS => Dest::Foundation,
                    column => Dest::Column(column),
                },
            },
            TAG_DOWN => Self::Down {
                suit: SUIT.take(&mut raw)?,
                to: COLUMN.take(&mut raw)?,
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
    /// Every legal move except the stock draws, each once (onto an empty column, only the first).
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        for from in 0..COLUMNS {
            self.column_moves(from, out);
        }
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, 0, out);
        }
        for suit in 0..SUITS {
            self.retreats(suit, out);
        }
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        let up = self.columns.face_up(from);
        if self
            .columns
            .top(from)
            .is_some_and(|top| self.foundations.accepts(top))
        {
            out.push(Step::Up { from: index(from) });
        }
        for count in 1..=up.len() {
            let card = up[up.len() - count];
            let mut empty_done = false;
            for to in (0..COLUMNS).filter(|&to| to != from) {
                let empty = self.columns.is_empty(to);
                if self.accepts(to, card) && !(empty && empty_done) {
                    empty_done |= empty;
                    out.push(Step::Run {
                        from: index(from),
                        to: index(to),
                        count: index(count),
                    });
                }
            }
        }
    }

    /// The plays of `card`, the waste top after `draws` stock moves.
    fn placements(&self, card: Face, draws: u8, out: &mut StepBuf<Step>) {
        if self.foundations.accepts(card) {
            out.push(Step::Talon {
                draws,
                to: Dest::Foundation,
            });
        }
        let first_empty = self.columns.first_empty();
        for to in 0..COLUMNS {
            let empty = self.columns.is_empty(to);
            if self.accepts(to, card) && (!empty || first_empty == Some(to)) {
                out.push(Step::Talon {
                    draws,
                    to: Dest::Column(index(to)),
                });
            }
        }
    }

    fn retreats(&self, suit: usize, out: &mut StepBuf<Step>) {
        let Some(card) = self.foundations.top(index(suit)) else {
            return;
        };
        let first_empty = self.columns.first_empty();
        for to in 0..COLUMNS {
            let empty = self.columns.is_empty(to);
            if self.accepts(to, card) && (!empty || first_empty == Some(to)) {
                out.push(Step::Down {
                    suit: index(suit),
                    to: index(to),
                });
            }
        }
    }

    /// The plays of every card the stock can bring to the top of the waste, with the number of
    /// stock moves each needs. Drawing without playing is never a step of its own: it can always
    /// be postponed until the play it prepares.
    fn talon_plays(&self, out: &mut StepBuf<Step>) {
        let waste_mask = |talon: &Talon<TALON_CAPACITY>| -> u32 {
            u32::try_from(talon.in_order().1)
                .ok()
                .and_then(|len| 1_u32.checked_shl(len))
                .unwrap_or(0)
        };
        let mut seen = waste_mask(&self.talon);
        let mut talon = self.talon.clone();
        for draws in 1..=MAX_DRAWS {
            if talon.is_empty() {
                return;
            }
            talon.draw_redeal(self.draw);
            let bit = waste_mask(&talon);
            if seen & bit != 0 {
                return;
            }
            seen |= bit;
            if let Some(card) = talon.waste_top() {
                self.placements(card, draws, out);
            }
        }
    }

    /// The steps worth searching, best first. Only moves that cannot matter are left out: a whole
    /// column to an empty column only swaps two columns, and a safe card never has to come back
    /// from its foundation (T-29).
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        self.direct(out);
        self.talon_plays(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }

    fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Run { from, to, count } => {
                self.score_run(usize::from(from), usize::from(to), usize::from(count))
            }
            Step::Up { from } => {
                let from = usize::from(from);
                let reveals =
                    self.columns.face_up(from).len() == 1 && self.columns.hidden(from) > 0;
                Some(if reveals { 900 } else { 800 })
            }
            Step::Talon { draws, to } => {
                let base: u32 = match to {
                    Dest::Foundation => 750,
                    Dest::Column(column) if self.columns.is_empty(usize::from(column)) => 650,
                    Dest::Column(_) => 600,
                };
                Some(base.saturating_sub(u32::from(draws)))
            }
            Step::Down { suit, .. } => self
                .foundations
                .top(suit)
                .filter(|&card| !is_safe(&self.foundations, card))
                .map(|_| 50),
        }
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let hidden = self.columns.hidden(from);
        let whole = count == self.columns.face_up(from).len();
        let to_empty = self.columns.is_empty(to);
        if whole && to_empty && hidden == 0 {
            return None;
        }
        if whole && hidden > 0 {
            return Some(1000 + 30 * u32::from(hidden));
        }
        if whole {
            return Some(400);
        }
        let exposed = self.columns.cards(from)[self.columns.len(from) - count - 1];
        Some(if self.foundations.accepts(exposed) {
            700
        } else {
            150
        })
    }
}
