//! Playing and settling Pyramid moves on [`Position`].

use super::position::{KING_VALUE, PLACES, Position, Slot};
use super::steps::Step;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::search::MoveSink;

fn pile(slot: Slot) -> PileRef {
    match slot {
        Slot::Stock => PileRef::Stock,
        Slot::Waste => PileRef::Waste,
        Slot::Pyramid(at) => {
            let (row, index) = PLACES.get(usize::from(at)).copied().unwrap_or((0, 0));
            PileRef::Pyramid { row, index }
        }
    }
}

impl Position {
    fn remove(&mut self, first: Slot, second: Option<Slot>, sink: &mut impl MoveSink) {
        sink.emit(|| Move::Remove {
            first: pile(first),
            second: second.map(pile),
        });
        self.take(first);
        if let Some(second) = second {
            self.take(second);
        }
    }

    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Draw => {
                sink.emit(|| Move::Stock);
                self.draw();
            }
            Step::Remove { first, second } => self.remove(first, second, sink),
        }
    }

    /// Nothing is removed from a won table: the engine refuses every move then, even a king that
    /// the winning removal uncovers.
    pub(super) fn settle_with(&mut self, sink: &mut impl MoveSink) {
        while !self.is_won() {
            let king = self
                .available()
                .items()
                .iter()
                .find(|&&(_, value)| value == KING_VALUE)
                .map(|&(slot, _)| slot);
            let Some(slot) = king else {
                return;
            };
            self.remove(slot, None, sink);
        }
    }

    pub(super) fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
    }

    /// The engine move of a step, for the tests.
    #[cfg(test)]
    pub(super) fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        self.clone().play(step, &mut moves);
        moves.pop()
    }
}
