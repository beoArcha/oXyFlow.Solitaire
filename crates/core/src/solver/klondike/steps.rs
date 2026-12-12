//! The steps of a Klondike position: every direct move, the talon plays that need stock draws first,
//! and the pruned, ordered list the search walks.

use super::position::{COLUMN_CAPACITY, COLUMNS, Position, SUITS};
use crate::solver::face::Face;
use crate::solver::search::{StepBuf, take_step_bits};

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

const TAG_BITS: u32 = 2;
const TAG_RUN: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_TALON: u8 = 2;
const TAG_DOWN: u8 = 3;
const COL_BITS: u32 = 3;
const COUNT_BITS: u32 = 5;
const DRAWS_BITS: u32 = 7;
const DEST_BITS: u32 = 3;
const SUIT_BITS: u32 = 2;

const _: () = {
    assert!(COLUMNS <= (1 << COL_BITS));
    assert!(COLUMN_CAPACITY < (1 << COUNT_BITS));
    assert!((MAX_DRAWS as usize) < (1 << DRAWS_BITS));
    assert!(COLUMNS < (1 << DEST_BITS));
    assert!(SUITS <= (1 << SUIT_BITS));
    assert!(TAG_BITS + COL_BITS + COL_BITS + COUNT_BITS <= u16::BITS);
    assert!(TAG_BITS + DRAWS_BITS + DEST_BITS <= u16::BITS);
    assert!(TAG_BITS + SUIT_BITS + COL_BITS <= u16::BITS);
};

fn checked_col(value: u8) -> Option<u16> {
    (usize::from(value) < COLUMNS).then_some(u16::from(value))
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
            Self::Up { from } => (TAG_UP, checked_col(from)?),
            Self::Talon { draws, to } => {
                if draws > MAX_DRAWS {
                    return None;
                }
                let dest = match to {
                    Dest::Foundation => COLUMNS as u16,
                    Dest::Column(column) => checked_col(column)?,
                };
                (TAG_TALON, u16::from(draws) | (dest << DRAWS_BITS))
            }
            Self::Down { suit, to } => {
                if usize::from(suit) >= SUITS {
                    return None;
                }
                (TAG_DOWN, u16::from(suit) | (checked_col(to)? << SUIT_BITS))
            }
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
                (usize::from(from) < COLUMNS
                    && usize::from(to) < COLUMNS
                    && count > 0
                    && usize::from(count) <= COLUMN_CAPACITY)
                    .then_some(Self::Run { from, to, count })?
            }
            TAG_UP => {
                let from = take_step_bits(&mut raw, COL_BITS);
                (usize::from(from) < COLUMNS).then_some(Self::Up { from })?
            }
            TAG_TALON => {
                let draws = take_step_bits(&mut raw, DRAWS_BITS);
                let dest = take_step_bits(&mut raw, DEST_BITS);
                let to = match usize::from(dest) {
                    d if d == COLUMNS => Dest::Foundation,
                    d if d < COLUMNS => Dest::Column(dest),
                    _ => return None,
                };
                (draws <= MAX_DRAWS).then_some(Self::Talon { draws, to })?
            }
            TAG_DOWN => {
                let (suit, to) = (
                    take_step_bits(&mut raw, SUIT_BITS),
                    take_step_bits(&mut raw, COL_BITS),
                );
                (usize::from(suit) < SUITS && usize::from(to) < COLUMNS)
                    .then_some(Self::Down { suit, to })?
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
        let up = self.face_up(from);
        if self
            .top(from)
            .is_some_and(|top| self.foundation_accepts(top))
        {
            out.push(Step::Up { from: index(from) });
        }
        for count in 1..=up {
            let card = self.cols[from][self.len[from] - count];
            let mut empty_done = false;
            for to in (0..COLUMNS).filter(|&to| to != from) {
                let empty = self.len[to] == 0;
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
        if self.foundation_accepts(card) {
            out.push(Step::Talon {
                draws,
                to: Dest::Foundation,
            });
        }
        let first_empty = (0..COLUMNS).find(|&to| self.len[to] == 0);
        for to in 0..COLUMNS {
            let empty = self.len[to] == 0;
            if self.accepts(to, card) && (!empty || first_empty == Some(to)) {
                out.push(Step::Talon {
                    draws,
                    to: Dest::Column(index(to)),
                });
            }
        }
    }

    fn retreats(&self, suit: usize, out: &mut StepBuf<Step>) {
        let Some(card) = self.foundation_top(suit) else {
            return;
        };
        let first_empty = (0..COLUMNS).find(|&to| self.len[to] == 0);
        for to in 0..COLUMNS {
            let empty = self.len[to] == 0;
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
        let waste_mask = |talon: &super::position::Talon| -> u32 {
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
            talon.draw(self.draw);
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
                let reveals = self.len[from] - self.hidden[from] == 1 && self.hidden[from] > 0;
                Some(if reveals { 900 } else { 800 })
            }
            Step::Talon { draws, to } => {
                let base: u32 = match to {
                    Dest::Foundation => 750,
                    Dest::Column(column) if self.len[usize::from(column)] == 0 => 650,
                    Dest::Column(_) => 600,
                };
                Some(base.saturating_sub(u32::from(draws)))
            }
            Step::Down { suit, .. } => self
                .foundation_top(usize::from(suit))
                .filter(|&card| !self.is_safe(card))
                .map(|_| 50),
        }
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let whole = count == self.face_up(from);
        let to_empty = self.len[to] == 0;
        if whole && to_empty && self.hidden[from] == 0 {
            return None;
        }
        if whole && self.hidden[from] > 0 {
            return Some(1000 + 30 * u32::try_from(self.hidden[from]).unwrap_or(0));
        }
        if whole {
            return Some(400);
        }
        let exposed = self.cols[from][self.len[from] - count - 1];
        Some(if self.foundation_accepts(exposed) {
            700
        } else {
            150
        })
    }
}
