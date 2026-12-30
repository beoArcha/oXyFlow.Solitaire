//! Shared-engine `Model` and sound all-available-rank settling for Nestor.
//!
//! # Soundness of settling all-available ranks
//!
//! Suppose rank `r` has zero buried cards (no card of rank `r` sits strictly below a column top
//! or, in a reserve row, before its open card) and at least two available cards of rank `r` exist.
//! - If the remaining count of rank `r` is even (`2k >= 2`), let `m_1, ..., m_L` be any winning
//!   move sequence from `pos`. Those `2k` cards must be removed in `k` pairs within
//!   `m_1, ..., m_L`. Replacing those `k` pairs by removing the same `2k` cards in `k` arbitrary
//!   pairs at the very front of the sequence is legal (all `2k` are already available, and
//!   removing a card in Nestor only uncovers cards, never hides or shifts any other card). Every
//!   remaining move touches only cards of other ranks and sees a superset of its previously
//!   available cards, reaching the same empty won board.
//! - If the remaining count of rank `r` is odd (`2k + 1`, possible only on synthetic boards),
//!   `pos` is already unwinnable because every move removes two cards of the same rank, and
//!   removing one pair leaves `2k - 1` (still odd, still unwinnable).
//!
//! Thus `settle_safe_pairs` preserves exact winnability without checking parity. Settling a pair
//! when buried cards of the same rank still exist (for example, 2 or 3 of 4 remaining cards
//! exposed) is **unsound**: pairing two free Sevens instead of uncovering columns can deadlock
//! `[8, 7]` and `[7, 8]` (verified by an explicit counterexample in `dead_tests.rs`). A card that
//! waits in a reserve row is buried in the same sense: pairing two Sevens on the columns while a
//! third one waits there can leave the last two behind one another (`options_tests.rs`).

use super::dead::is_dead;
use super::layout::Layout;
use super::position::{COLUMNS, FREE_CARDS, Position};
use super::steps::Step;
use crate::moves::Move;
use crate::solver_models::recipe::{FromStart, SolverRecipe, Start};
use crate::solver_models::search::{
    BestFirstVisited, Hooks, Model, MoveSink, NoMoves, Searched, StepBuf, Strategy,
    run_depth_first_table,
};
use crate::variant::{GameOptions, Variant};

fn buried_ranks(pos: &Position) -> u16 {
    let mut buried = 0u16;
    for col in 0..COLUMNS {
        let h = usize::from(pos.heights[col]);
        for &rank in &pos.columns[col][..h.saturating_sub(1)] {
            buried |= 1u16 << rank;
        }
    }
    let waiting = pos.free_mask & !pos.open_reserve(pos.free_mask);
    for slot in (0..FREE_CARDS).filter(|&slot| waiting & (1u8 << slot) != 0) {
        buried |= 1u16 << pos.free[slot];
    }
    buried
}

fn safe_pair(pos: &Position) -> Option<Step> {
    let buried = buried_ranks(pos);
    let mut steps = StepBuf::new();
    pos.direct(&mut steps);
    steps.iter().find(|step| {
        pos.top_rank(step.first)
            .is_some_and(|rank| buried & (1u16 << rank) == 0)
    })
}

fn step_height_sum(pos: &Position, step: Step) -> u32 {
    pos.place_height(step.first) + pos.place_height(step.second)
}

/// Repeatedly removes any pair of a rank with no buried cards on the board.
pub(super) fn settle_safe_pairs(pos: &mut Position, sink: &mut impl MoveSink) {
    while let Some(step) = safe_pair(pos) {
        pos.play_with(step, sink);
    }
}

impl Model for Position {
    type Step = Step;
    type Key = u32;

    #[inline]
    fn is_won(&self) -> bool {
        Position::is_won(self)
    }

    #[inline]
    fn key(&self) -> u32 {
        Position::key(self)
    }

    #[cfg(test)]
    fn same_state(&self, other: &Self) -> bool {
        Position::same_state(self, other)
    }

    #[inline]
    fn is_dead(&self) -> bool {
        is_dead(self)
    }

    #[inline]
    fn steps(&self, out: &mut StepBuf<Step>) {
        self.direct(out);
        out.sort_desc_by_score(|step| step_height_sum(self, step));
    }

    #[inline]
    fn apply(&mut self, step: Step) {
        self.play_with(step, &mut NoMoves);
        settle_safe_pairs(self, &mut NoMoves);
    }

    fn replay(&mut self, step: Step, moves: &mut Vec<Move>) {
        self.play_with(step, moves);
        settle_safe_pairs(self, moves);
    }

    fn pack_step(step: Step) -> Option<u16> {
        step.pack()
    }

    fn unpack_step(raw: u16) -> Option<Step> {
        Step::unpack(raw)
    }

    fn settle(&mut self, moves: &mut Vec<Move>) {
        settle_safe_pairs(self, moves);
    }

    #[inline]
    fn score(&self) -> u32 {
        self.cards_left()
    }

    fn search_depth_first(&self, prefix: &[Move], budget: u64, hooks: Hooks) -> Searched {
        run_depth_first_table(self, prefix, budget, hooks)
    }

    fn search_best_first<V: BestFirstVisited<Self>>(
        &self,
        prefix: &[Move],
        budget: u64,
        visited: V,
        hooks: Hooks,
    ) -> Searched {
        visited.search(self, prefix, Layout::of, budget, hooks)
    }
}

impl FromStart for Position {
    fn from_start(start: &Start<'_>) -> Option<Self> {
        matches!(start.variant, Variant::Nestor).then_some(())?;
        Self::from_piles_with(start.options.nestor_reserve_row, start.piles)
    }
}

fn covers(options: GameOptions) -> bool {
    GameOptions {
        nestor_reserve_row: false,
        ..options
    }
    .is_default()
}

/// Depth-first recipe with default node budget `budget`.
pub(crate) const fn recipe(budget: u64) -> SolverRecipe {
    SolverRecipe::complete::<Position>(Strategy::DepthFirst, budget).with_covers(covers)
}
