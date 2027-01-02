//! Spider for the solver (1, 2 and 4 suits). A hard game for a bounded search: the stock deals ten
//! cards at a time and runs are only safe in one suit, so with two and four suits most deals end as
//! `Unknown` within the budget.
//!
//! The stock deals another card onto each column, so until the last deal the order of the columns
//! matters. A search that ignores it is much smaller and finds nearly every win, but proves no loss.
//!
//! One suit is searched depth-first, moves ordered by what they achieve (complete a run, join a
//! suit, turn a card over): first with all columns alike, and when that finds no win, with every
//! column that still gets a stock card in its place. The second search leaves out nothing that a win
//! could need, so only when it is exhausted too is the loss proved. Two and four suits use the pruned multi-phase search of
//! `multi`, which can prove a win but never unwinnable except at a dead root; it takes the columns
//! for alike throughout.

#[cfg(test)]
mod exhaustive_tests;
mod heuristic;
mod layout;
mod multi;
mod multi_moves;
mod position;
mod steps;
mod symmetry;
#[cfg(test)]
mod tests;

use multi::search as search_multi;
pub(in crate::solver_models) use position::Position;

use crate::moves::Move;
use crate::solver_models::board::{tableau, transfer};
use crate::solver_models::recipe::{FromStart, PrunedPlan, SolverRecipe, Start, always_heavy};
use crate::solver_models::search::{
    Hooks, Model, MoveSink, NoMoves, PrunedSearched, QuickPass, StepBuf,
};
use crate::variant::{GameOptions, SuitCount};
use multi_moves::collect_pruned_moves;
use position::COLUMNS;
pub(in crate::solver_models) use steps::Step;

impl Position {
    fn play(&mut self, step: Step, sink: &mut impl MoveSink) {
        match step {
            Step::Deal => {
                sink.emit(|| Move::Stock);
                self.deal_row();
            }
            Step::Run { from, to, count } => {
                let (from, to, count) = (usize::from(from), usize::from(to), usize::from(count));
                sink.emit(|| {
                    transfer(
                        tableau(from),
                        tableau(to),
                        u8::try_from(count).unwrap_or(u8::MAX),
                    )
                });
                self.move_run(from, to, count);
            }
        }
    }

    /// The engine move of a step, for the tests.
    #[cfg(test)]
    fn engine_move(&self, step: Step) -> Option<Move> {
        let mut moves = Vec::new();
        self.clone().play(step, &mut moves);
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

    fn ranked_steps(&self, cap: usize, out: &mut StepBuf<Step>) {
        collect_pruned_moves(self, cap, out);
    }

    fn apply(&mut self, step: Step) {
        self.play(step, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.play(step, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack()
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack(raw)
    }

    fn settle(&mut self, _moves: &mut Vec<Move>) {}

    fn may_finish(&self) -> bool {
        self.stock_len == 0
            && (0..COLUMNS).all(|column| {
                self.columns.hidden(column) == 0 && self.run_len(column) == self.columns.len(column)
            })
    }

    fn score(&self) -> u32 {
        self.work_left()
    }

    fn is_dead(&self) -> bool {
        Position::is_dead(self)
    }
}

impl QuickPass for Position {
    fn quick(&self) -> Option<Self> {
        (self.stock_len > 0).then(|| self.with_columns_alike())
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        Self::from_piles_with(start.piles, start.options)
    }
}

struct MultiPlan;

impl PrunedPlan for MultiPlan {
    type Model = Position;

    fn run(root: &Position, prefix: &[Move], budget: u64, hooks: Hooks<'_>) -> PrunedSearched {
        search_multi(root, prefix, budget, hooks)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        spider_deal_empty: false,
        ..options
    }
    .is_default()
}

/// Search recipe for Spider: a quick and then a complete depth-first search for one suit, pruned
/// multi-phase for two and four suits.
pub(crate) const fn recipe(suits: SuitCount, budget: u64) -> SolverRecipe {
    match suits {
        SuitCount::One => SolverRecipe::quick_then_complete::<Position>(budget),
        SuitCount::Two | SuitCount::Four => {
            SolverRecipe::pruned::<MultiPlan>(budget).with_heavy(always_heavy)
        }
    }
    .with_covers(covers)
}
