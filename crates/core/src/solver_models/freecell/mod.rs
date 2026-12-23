//! FreeCell for the solver. Every deal is fully known, so the search is a plain best-first walk
//! over positions with a "work left" estimate (cards still to place, cards that bury the next
//! card of each foundation, cards that sit above a lower card). Cell order and column order do not
//! matter for the visited set. Aces and every card that nothing can still be built on go to the
//! foundations at once.

mod heuristic;
mod layout;
mod play;
mod position;
mod steps;
#[cfg(test)]
mod tests;

pub(in crate::solver_models) use position::Position;

use crate::moves::Move;
use crate::rules::BuildRule;
use crate::solver_models::board::Foundations;
use crate::solver_models::face::{Face, is_red, rank};
use crate::solver_models::recipe::{FromStart, SolverRecipe, Start};
use crate::solver_models::search::{
    BestFirstVisited, Hooks, Model, NoMoves, Searched, StepBuf, Strategy,
};
use crate::variant::{FreeCellRules, GameOptions, Variant};
use layout::Layout;
use position::SUITS;
pub(in crate::solver_models) use steps::Step;

/// A card may go to its foundation for good when nothing can still need it as a base.
fn is_safe_for(rules: FreeCellRules, foundations: &Foundations, card: Face) -> bool {
    if !matches!(rules.build(), BuildRule::DownAlternating) {
        return true;
    }
    let needed = rank(card);
    let red = is_red(card);
    let heights = foundations.heights();
    needed <= 1
        || (0..SUITS)
            .filter(|&s| (s == 1 || s == 2) != red)
            .all(|s| heights[s] >= needed)
}

const CLASSIC_COLUMNS: usize = 8;
const SEAHAVEN_COLUMNS: usize = 10;
const SEAHAVEN_CELLS: usize = 4;
const EIGHT_OFF_CELLS: usize = 8;
const ALTERNATING_PARENTS: u32 = 44;
const SAME_SUIT_PARENTS: u32 = 0;

fn search_eight<const PARENTS: u32, V: BestFirstVisited<Position>>(
    position: &Position,
    prefix: &[Move],
    budget: u64,
    visited: V,
    hooks: Hooks,
) -> Searched {
    match position.cell_count {
        1 => visited.search(
            position,
            prefix,
            Layout::<CLASSIC_COLUMNS, 1, PARENTS>::of,
            budget,
            hooks,
        ),
        2 => visited.search(
            position,
            prefix,
            Layout::<CLASSIC_COLUMNS, 2, PARENTS>::of,
            budget,
            hooks,
        ),
        3 => visited.search(
            position,
            prefix,
            Layout::<CLASSIC_COLUMNS, 3, PARENTS>::of,
            budget,
            hooks,
        ),
        4 => visited.search(
            position,
            prefix,
            Layout::<CLASSIC_COLUMNS, 4, PARENTS>::of,
            budget,
            hooks,
        ),
        _ => search_unsupported(position, prefix, budget, visited, hooks),
    }
}

fn search_unsupported<V: BestFirstVisited<Position>>(
    position: &Position,
    prefix: &[Move],
    budget: u64,
    visited: V,
    hooks: Hooks,
) -> Searched {
    visited.search(
        position,
        prefix,
        |_| Option::<Layout<CLASSIC_COLUMNS, 4, ALTERNATING_PARENTS>>::None,
        budget,
        hooks,
    )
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

    fn search_best_first<V: BestFirstVisited<Self>>(
        &self,
        prefix: &[Move],
        budget: u64,
        visited: V,
        hooks: Hooks,
    ) -> Searched {
        match (self.rules, self.cell_count) {
            (FreeCellRules::Classic, _) => {
                search_eight::<ALTERNATING_PARENTS, V>(self, prefix, budget, visited, hooks)
            }
            (FreeCellRules::BakersGame, _) => {
                search_eight::<SAME_SUIT_PARENTS, V>(self, prefix, budget, visited, hooks)
            }
            (FreeCellRules::EightOff, EIGHT_OFF_CELLS) => visited.search(
                self,
                prefix,
                Layout::<CLASSIC_COLUMNS, EIGHT_OFF_CELLS, SAME_SUIT_PARENTS>::of,
                budget,
                hooks,
            ),
            (FreeCellRules::SeahavenTowers, SEAHAVEN_CELLS) => visited.search(
                self,
                prefix,
                Layout::<SEAHAVEN_COLUMNS, SEAHAVEN_CELLS, SAME_SUIT_PARENTS>::of,
                budget,
                hooks,
            ),
            _ => search_unsupported(self, prefix, budget, visited, hooks),
        }
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        let Variant::FreeCell(rules) = start.variant else {
            return None;
        };
        let cells = Position::cells_in_piles(start.piles)?;
        if cells != rules.cell_count(start.options) {
            return None;
        }
        Self::from_piles(rules, cells, start.piles)
    }
}

fn covers(_options: GameOptions) -> bool {
    true
}

/// Best-first search recipe for FreeCell variants with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::complete::<Position>(Strategy::BestFirst, budget).with_covers(covers)
}
