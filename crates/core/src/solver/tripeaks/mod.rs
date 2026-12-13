//! TriPeaks for the solver. A position is the 28-bit mask of remaining peak cards, the stock
//! size, and the rank of the waste top. Every play and the stock turn are steps, plays first;
//! a rank-group count proves dead positions without losing completeness.

mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::Position;

use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
use crate::solver::search::{
    Hooks, Model, MoveSink, NoMoves, Searched, StepBuf, Strategy, run_depth_first_table,
};
use position::PLACES;
pub(in crate::solver) use steps::Step;

fn peak(at: usize) -> PileRef {
    let (row, index) = PLACES[at];
    PileRef::Pyramid { row, index }
}

impl Position {
    fn play_step(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Draw => {
                sink.emit(|| Move::Stock);
                self.draw();
            }
            Step::Play(at) => {
                sink.emit(|| Move::Transfer {
                    from: peak(usize::from(at)),
                    to: PileRef::Waste,
                    count: 1,
                });
                self.play(usize::from(at));
            }
        }
    }

    #[cfg(test)]
    fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        self.clone().play_step(step, &mut moves);
        moves.pop()
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u64;

    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    fn key(&self) -> u64 {
        Position::key(self)
    }

    fn steps(&self, out: &mut StepBuf<Step>) {
        self.ordered(out);
    }

    fn apply(&mut self, step: Step) {
        self.play_step(step, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.play_step(step, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack()
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack(raw)
    }

    fn settle(&mut self, _moves: &mut Vec<Move>) {}

    fn is_dead(&self) -> bool {
        Position::is_dead(self)
    }

    fn search_depth_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        run_depth_first_table(self, prefix, budget, hooks)
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        Self::from_piles(start.piles)
    }
}

/// Depth-first search recipe for TriPeaks with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::complete::<Position>(Strategy::DepthFirst, budget)
}
