//! FreeCell for the solver. Every deal is fully known, so the search is a plain best-first walk
//! over positions with a "work left" estimate (cards still to place, cards that bury the next
//! card of each foundation, cards that sit above a lower card). Cell order and column order do not
//! matter for the visited set. Aces and every card that nothing can still be built on go to the
//! foundations at once.

mod heuristic;
mod layout;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver) use position::Position;

use crate::game::{FreeCellRules, Variant};
use crate::moves::Move;
use crate::pile::PileRef;
use crate::solver::face::{Face, NONE, is_red, rank};
use crate::solver::recipe::{FromStart, SolverRecipe, Start};
use crate::solver::search::{
    Hooks, Model, MoveSink, NoMoves, Searched, StepBuf, Strategy, run_stored_settled,
};
use layout::Layout;
use position::SUITS;
pub(in crate::solver) use steps::Step;

fn tableau(column: usize) -> PileRef {
    PileRef::Tableau(u8::try_from(column).unwrap_or(u8::MAX))
}

fn cell(index: usize) -> PileRef {
    PileRef::Cell(u8::try_from(index).unwrap_or(u8::MAX))
}

fn transfer(from: PileRef, to: PileRef, count: usize) -> Move {
    Move::Transfer {
        from,
        to,
        count: u8::try_from(count).unwrap_or(u8::MAX),
    }
}

impl Position {
    /// A card may go to its foundation for good when nothing can still need it as a base.
    fn is_safe(&self, card: Face) -> bool {
        match self.rules {
            FreeCellRules::Classic => {
                let needed = rank(card);
                let red = is_red(card);
                needed <= 1
                    || (0..SUITS)
                        .filter(|&s| (s == 1 || s == 2) != red)
                        .all(|s| self.found[s] >= needed)
            }
            FreeCellRules::BakersGame | FreeCellRules::EightOff | FreeCellRules::SeahavenTowers => {
                true
            }
        }
    }

    fn foundation_move(&self, from: PileRef, card: Face) -> Move {
        transfer(from, PileRef::Foundation(self.foundation_index(card)), 1)
    }

    fn settle_once(&mut self, sink: &mut impl MoveSink) -> bool {
        for column in 0..self.column_count {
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
        for index in 0..self.cell_count {
            let card = self.cells[index];
            if card != NONE && self.foundation_accepts(card) && self.is_safe(card) {
                sink.emit(|| self.foundation_move(cell(index), card));
                self.cells[index] = NONE;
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
            Step::Run { from, to, count } => {
                let (from, to, count) = (usize::from(from), usize::from(to), usize::from(count));
                sink.emit(|| transfer(tableau(from), tableau(to), count));
                let start = self.len[from] - count;
                for offset in 0..count {
                    self.push(to, self.cols[from][start + offset]);
                }
                self.len[from] = start;
            }
            Step::ToCell { from } => {
                let from = usize::from(from);
                if let Some(free) = self.first_free_cell() {
                    sink.emit(|| transfer(tableau(from), cell(free), 1));
                    self.cells[free] = self.pop(from);
                }
            }
            Step::FromCell { cell: index, to } => {
                let (index, to) = (usize::from(index), usize::from(to));
                sink.emit(|| transfer(cell(index), tableau(to), 1));
                self.push(to, self.cells[index]);
                self.cells[index] = NONE;
            }
            Step::Up { from } => {
                let from = usize::from(from);
                if let Some(card) = self.top(from) {
                    sink.emit(|| self.foundation_move(tableau(from), card));
                    self.pop(from);
                    self.place_home(card);
                }
            }
            Step::UpCell { cell: index } => {
                let index = usize::from(index);
                let card = self.cells[index];
                sink.emit(|| self.foundation_move(cell(index), card));
                self.cells[index] = NONE;
                self.place_home(card);
            }
        }
    }

    fn apply_with(&mut self, step: Step, sink: &mut impl MoveSink) {
        self.play(step, sink);
        self.settle_with(sink);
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
        self.useful(out);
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

    fn may_finish(&self) -> bool {
        self.columns_descend()
    }

    fn score(&self) -> u32 {
        self.work_left()
    }

    fn search_best_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        match (self.rules, self.cell_count) {
            (FreeCellRules::Classic, 1) => {
                run_stored_settled(self, prefix, Layout::<8, 1, 44>::of, budget, hooks)
            }
            (FreeCellRules::Classic, 2) => {
                run_stored_settled(self, prefix, Layout::<8, 2, 44>::of, budget, hooks)
            }
            (FreeCellRules::Classic, 3) => {
                run_stored_settled(self, prefix, Layout::<8, 3, 44>::of, budget, hooks)
            }
            (FreeCellRules::Classic, 4) => {
                run_stored_settled(self, prefix, Layout::<8, 4, 44>::of, budget, hooks)
            }
            (FreeCellRules::BakersGame, 1) => {
                run_stored_settled(self, prefix, Layout::<8, 1, 0>::of, budget, hooks)
            }
            (FreeCellRules::BakersGame, 2) => {
                run_stored_settled(self, prefix, Layout::<8, 2, 0>::of, budget, hooks)
            }
            (FreeCellRules::BakersGame, 3) => {
                run_stored_settled(self, prefix, Layout::<8, 3, 0>::of, budget, hooks)
            }
            (FreeCellRules::BakersGame, 4) => {
                run_stored_settled(self, prefix, Layout::<8, 4, 0>::of, budget, hooks)
            }
            (FreeCellRules::EightOff, 8) => {
                run_stored_settled(self, prefix, Layout::<8, 8, 0>::of, budget, hooks)
            }
            (FreeCellRules::SeahavenTowers, 4) => {
                run_stored_settled(self, prefix, Layout::<10, 4, 0>::of, budget, hooks)
            }
            _ => run_stored_settled(
                self,
                prefix,
                |_| Option::<Layout<8, 4, 44>>::None,
                budget,
                hooks,
            ),
        }
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::FreeCell(rules) = start.variant else {
            return None;
        };
        let cells = Position::cells_in_piles(start.piles)?;
        Self::from_piles(rules, cells, start.piles)
    }
}

/// Best-first search recipe for FreeCell variants with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::complete::<Position>(Strategy::BestFirst, budget)
}
