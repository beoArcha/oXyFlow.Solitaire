//! The Yukon family for the solver: Yukon, Russian Solitaire, Alaska, Moosehide and Australian
//! Patience. The solver knows the face-down cards and the stock order, so it solves the deal as
//! dealt, as the Klondike solver does (T-29). Any face-up card moves with every card above it; a
//! safe card (see `is_safe`) goes to its foundation at once; the building rule decides which cards
//! those are. Australian Patience plays a waste card
//! together with the stock draws that bring it to the waste top, and never redeals.

#[cfg(test)]
mod exhaustive_tests;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::Position;

use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::face::Face;
use crate::solver::search::{Model, MoveSink, NoMoves, StepBuf};
use position::COLUMNS;
pub(in crate::solver) use steps::{Dest, Step};

fn tableau(column: usize) -> PileRef {
    PileRef::Tableau(u8::try_from(column).unwrap_or(u8::MAX))
}

fn transfer(from: PileRef, to: PileRef, count: usize) -> Move {
    Move::Transfer {
        from,
        to,
        count: u8::try_from(count).unwrap_or(u8::MAX),
    }
}

impl Position {
    fn foundation_move(&self, from: PileRef, card: Face) -> Move {
        let to = PileRef::Foundation(self.foundation_index(card));
        transfer(from, to, 1)
    }

    fn settle_once(&mut self, sink: &mut impl MoveSink) -> bool {
        if let Some(card) = self.talon.waste_top()
            && self.foundation_accepts(card)
            && self.is_safe(card)
        {
            sink.emit(|| self.foundation_move(PileRef::Waste, card));
            self.talon.pop_waste();
            self.place_home(card);
            return true;
        }
        for column in 0..COLUMNS {
            let Some(card) = self.top(column) else {
                continue;
            };
            if self.foundation_accepts(card) && self.is_safe(card) {
                sink.emit(|| self.foundation_move(tableau(column), card));
                self.pop(column);
                self.place_home(card);
                return true;
            }
        }
        false
    }

    fn settle_with(&mut self, sink: &mut impl MoveSink) {
        while self.settle_once(sink) {}
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Group { from, to, count } => {
                let (from, to, count) = (usize::from(from), usize::from(to), usize::from(count));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                self.move_group(from, to, count);
            }
            Step::Up { from } => {
                let from = usize::from(from);
                if let Some(card) = self.top(from) {
                    sink.emit(|| self.foundation_move(tableau(from), card));
                    self.pop(from);
                    self.place_home(card);
                }
            }
            Step::Talon { draws, to } => self.play_talon(draws, to, sink),
            Step::Down { suit, to } => {
                let suit = usize::from(suit);
                if let Some(card) = self.foundation_top(suit) {
                    sink.emit(|| {
                        let from = PileRef::Foundation(self.foundation_slot(suit));
                        transfer(from, tableau(usize::from(to)), 1)
                    });
                    self.lift_home(suit);
                    self.push(usize::from(to), card);
                }
            }
        }
    }

    fn play_talon(&mut self, draws: u8, to: Dest, sink: &mut impl MoveSink) {
        for _ in 0..draws {
            sink.emit(|| Move::Stock);
            self.talon.draw();
        }
        let Some(card) = self.talon.waste_top() else {
            return;
        };
        match to {
            Dest::Foundation => {
                sink.emit(|| self.foundation_move(PileRef::Waste, card));
                self.place_home(card);
            }
            Dest::Column(column) => {
                sink.emit(|| transfer(PileRef::Waste, tableau(usize::from(column)), 1));
                self.push(usize::from(column), card);
            }
        }
        self.talon.pop_waste();
    }

    fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    /// The engine move of a direct step; talon plays carry their draws separately.
    #[cfg(test)]
    fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        let mut copy = self.clone();
        copy.play(step, &mut moves);
        moves.pop()
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u128;

    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    fn key(&self) -> u128 {
        Position::key(self)
    }

    fn steps(&self, out: &mut StepBuf<Step>) {
        self.ordered(out);
    }

    fn apply(&mut self, step: Step) {
        self.apply_with(step, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.apply_with(step, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack()
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack(raw)
    }

    fn settle(&mut self, moves: &mut Vec<Move>) {
        self.settle_with(moves);
    }

    /// With every card face up and no talon left, columns that never rise from the bottom up are
    /// cleared by the engine's finish: the lowest card left is always on top of its column.
    fn may_finish(&self) -> bool {
        self.talon.is_empty()
            && (0..COLUMNS).all(|column| self.hidden[column] == 0 && self.is_descending(column))
    }
}
