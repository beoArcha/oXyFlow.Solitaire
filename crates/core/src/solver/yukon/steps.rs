//! The steps of a Yukon position: every group move, the plays of the talon after the stock draws
//! they need (Australian Patience), the moves back from a foundation, and the ordered list the
//! search walks. Nothing that can matter is left out, so an exhausted search is a proof.

use super::position::{COLUMN_CAPACITY, COLUMNS, Position, TALON_CAPACITY, is_safe};
use crate::rules::BuildRule;
use crate::solver::board::SUITS;
use crate::solver::face::Face;
use crate::solver::search::{Field, StepBuf, pack_run, unpack_run};

/// Where a card from the waste goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Dest {
    Foundation,
    Column(u8),
}

/// One edge of the search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::solver) enum Step {
    /// The top `count` cards of a column, in any order, onto another column.
    Group { from: u8, to: u8, count: u8 },
    /// The top card of a column onto its foundation.
    Up { from: u8 },
    /// `draws` stock moves, then the waste top to `to`. `draws` is 0 for the current waste top.
    Talon { draws: u8, to: Dest },
    /// The top card of the foundation of `suit` back onto a column.
    Down { suit: u8, to: u8 },
}

const TAG: Field = Field::below(4);
const TAG_GROUP: u8 = 0;
const TAG_UP: u8 = 1;
const TAG_TALON: u8 = 2;
const TAG_DOWN: u8 = 3;
const COLUMN: Field = Field::below(COLUMNS);
const CARDS: Field = Field::below(COLUMN_CAPACITY + 1);
const DRAWS: Field = Field::below(TALON_CAPACITY + 1);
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
            Self::Group { from, to, count } => {
                (TAG_GROUP, pack_run((COLUMN, CARDS), (from, to, count))?)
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
            TAG_GROUP => {
                let (from, to, count) = unpack_run((COLUMN, CARDS), &mut raw)?;
                Self::Group { from, to, count }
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
    #[cfg(test)]
    pub(super) fn direct(&self, out: &mut StepBuf<Step>) {
        for from in 0..COLUMNS {
            self.column_moves(from, out);
        }
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, 0, out);
        }
        for suit in 0..index(SUITS) {
            self.retreats(suit, out);
        }
    }

    fn first_empty(&self) -> Option<usize> {
        (0..COLUMNS).find(|&to| self.columns.is_empty(to))
    }

    fn targets(&self, card: Face, from: Option<usize>) -> impl Iterator<Item = usize> + '_ {
        let first_empty = self.first_empty();
        (0..COLUMNS).filter(move |&to| {
            Some(to) != from
                && self.accepts(to, card)
                && (!self.columns.is_empty(to) || first_empty == Some(to))
        })
    }

    fn column_moves(&self, from: usize, out: &mut StepBuf<Step>) {
        if self
            .columns
            .top(from)
            .is_some_and(|top| self.foundations.accepts(top))
        {
            out.push(Step::Up { from: index(from) });
        }
        for (count, &card) in (1..).zip(self.columns.face_up(from).iter().rev()) {
            for to in self.targets(card, Some(from)) {
                out.push(Step::Group {
                    from: index(from),
                    to: index(to),
                    count,
                });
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
        for to in self.targets(card, None) {
            out.push(Step::Talon {
                draws,
                to: Dest::Column(index(to)),
            });
        }
    }

    #[cfg(test)]
    fn retreats(&self, suit: u8, out: &mut StepBuf<Step>) {
        let Some(card) = self.foundations.top(suit) else {
            return;
        };
        self.retreats_for(suit, card, out);
    }

    fn retreats_for(&self, suit: u8, card: Face, out: &mut StepBuf<Step>) {
        for to in self.targets(card, None) {
            out.push(Step::Down {
                suit,
                to: index(to),
            });
        }
    }

    /// Foundation retreats worth searching: none in `DownSameSuit` (a card could only host the
    /// lower card of its suit, already home), and never for a card safe at home in other rules.
    fn useful_retreats(&self, out: &mut StepBuf<Step>) {
        if matches!(self.build(), BuildRule::DownSameSuit) {
            return;
        }
        for suit in 0..index(SUITS) {
            let Some(card) = self.foundations.top(suit) else {
                continue;
            };
            if is_safe(self.build(), &self.foundations, card) {
                continue;
            }
            self.retreats_for(suit, card, out);
        }
    }

    /// The plays of every card the stock can still bring to the top of the waste. Drawing without
    /// playing is never a step of its own: it can always be postponed until the play it prepares.
    fn talon_plays(&self, out: &mut StepBuf<Step>) {
        let drawn = (1..).map_while(|draws| Some((draws, self.talon.drawn_by(draws)?)));
        for (draws, card) in drawn {
            self.placements(card, draws, out);
        }
    }

    /// The steps worth searching, best first. Only moves that cannot matter are left out: a whole
    /// column without face-down cards to an empty column only swaps two columns, and a card that
    /// is safe at home never needs to return from its foundation.
    pub(super) fn ordered(&self, out: &mut StepBuf<Step>) {
        out.clear();
        for from in 0..COLUMNS {
            self.column_moves(from, out);
        }
        if let Some(card) = self.talon.waste_top() {
            self.placements(card, 0, out);
        }
        self.useful_retreats(out);
        self.talon_plays(out);
        out.score_and_sort_desc(|step| self.score_step(step));
    }

    fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Group { from, to, count } => {
                self.score_group(usize::from(from), usize::from(to), usize::from(count))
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
                Some(base.saturating_sub(20 * u32::from(draws)))
            }
            Step::Down { .. } => Some(50),
        }
    }

    fn score_group(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let (up, hidden) = (self.columns.face_up(from), self.columns.hidden(from));
        let to_empty = self.columns.is_empty(to);
        let (rest, group) = up.split_at_checked(up.len().checked_sub(count)?)?;
        let Some(&exposed) = rest.last() else {
            return match hidden {
                0 if to_empty => None,
                0 => Some(450),
                _ => Some(1000 + 30 * u32::from(hidden)),
            };
        };
        if self.foundations.accepts(exposed) {
            return Some(700);
        }
        if group.first().is_some_and(|&card| self.fits(exposed, card)) {
            return Some(100);
        }
        Some(if to_empty { 400 } else { 300 })
    }
}
