//! Hints of a session: the solver answers when it may know everything relevant, samples K
//! completions of unknown cards under player knowledge, and falls back to the game's ranked
//! rule candidates otherwise.

use super::Session;
use super::position::{position_key, visible_seed};
use super::sample::{UnknownPool, plurality_winner, tally_vote};
use super::stock_memory::StockMemory;
use crate::game::HintKnowledge;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver::{self, SolveBudget, Verdict};
use std::cell::OnceCell;

/// Node budget of a hint search with full knowledge or nothing unknown. Release timings on
/// mid-game positions (seeds 0..50, after 10 and 30 rule-hint moves) gave p90 at or under 150 ms
/// for every variant and a worst case under 500 ms at this budget.
pub(super) const HINT_BUDGET: SolveBudget = SolveBudget::nodes(40_000);

/// Number of completed worlds sampled when hinting under player knowledge with unknown cards.
pub(super) const SAMPLE_WORLDS: usize = 7;

/// Per-world solver node budget for each sampled completion, keeping p90 <= 150 ms for every
/// variant and worst < 500 ms in release.
pub(super) const SAMPLE_WORLD_BUDGET: SolveBudget = SolveBudget::nodes(4_000);

impl Session {
    /// The best hint that does not return to a position this game has already had. With full
    /// knowledge, or a position with nothing unknown, the solver's first winning move wins when
    /// it is legal and new; under player knowledge with unknown cards, K sampled completions vote
    /// on the first move; otherwise the first of [`crate::game::Game::hint_candidates`] whose
    /// result is new.
    /// `None` when no usable move exists. Pure: neither the game nor the history changes, and the
    /// answer is worked out at the first question and kept until the position changes.
    pub fn hint(&self) -> Option<Move> {
        *self.answers.hint.get_or_init(|| self.find_hint())
    }

    /// The hint from the game's ranked candidates only, never asking the solver: cheap enough for
    /// callers that only check whether the hint action is available on a redraw.
    pub fn rule_hint(&self) -> Option<Move> {
        *self.answers.rule_hint.get_or_init(|| self.find_rule_hint())
    }

    /// Sets what hints may know. The cached hints are dropped only when the value changes, and
    /// stock memory is rebuilt to match the new limit.
    pub fn set_hint_knowledge(&mut self, knowledge: HintKnowledge) {
        if self.knowledge != knowledge {
            let old_limit = self.stock_limit();
            self.knowledge = knowledge;
            let new_limit = self.stock_limit();
            if old_limit != new_limit {
                self.rebuild_stock_memories(new_limit);
            }
            self.answers.hint = OnceCell::new();
            self.answers.rule_hint = OnceCell::new();
        }
    }

    /// What hints of this session may know.
    pub fn hint_knowledge(&self) -> HintKnowledge {
        self.knowledge
    }

    fn find_hint(&self) -> Option<Move> {
        self.solver_hint().or_else(|| self.rule_hint())
    }

    fn find_rule_hint(&self) -> Option<Move> {
        self.game
            .hint_candidates(self.knowledge)
            .into_iter()
            .find(|&mv| self.leads_to_new_position(mv))
    }

    fn solver_hint(&self) -> Option<Move> {
        if !self.solver_covers_variant() {
            return None;
        }
        let piles = self.game.piles();
        let mv = if self.solver_may_know_all(&piles) {
            self.full_solver_move()?
        } else {
            self.sampled_solver_move(&piles)?
        };
        let legal = self.legal_moves().contains(&mv);
        (legal && self.leads_to_new_position(mv)).then_some(mv)
    }

    fn solver_covers_variant(&self) -> bool {
        self.variant
            .rules()
            .solver()
            .is_some_and(|recipe| recipe.covers(self.options))
    }

    fn full_solver_move(&self) -> Option<Move> {
        let Verdict::Winnable { moves } = solver::solve_from_with(
            self.variant,
            self.seed,
            self.options,
            self.played(),
            HINT_BUDGET,
        ) else {
            return None;
        };
        moves.first().copied()
    }

    fn sampled_solver_move(&self, piles: &[PileSnapshot]) -> Option<Move> {
        let memory = self.current_stock_memory()?;
        let pool = UnknownPool::build(self.variant, piles, memory)?;
        let stock_status = self.game.stock_status();
        let seed = visible_seed(self.variant, self.options, piles, stock_status, memory);
        let mut rng = SplitMix64::new(seed);
        let mut world = pool.world_template();
        let mut shuffled = Vec::new();
        let mut votes = Vec::new();
        for _ in 0..SAMPLE_WORLDS {
            pool.fill_world(&mut rng, &mut shuffled, &mut world);
            let Verdict::Winnable { moves } = solver::solve_from_piles(
                self.variant,
                self.options,
                &world,
                stock_status,
                SAMPLE_WORLD_BUDGET,
            ) else {
                continue;
            };
            if let Some(&mv) = moves.first() {
                tally_vote(&mut votes, mv);
            }
        }
        plurality_winner(&votes)
    }

    pub(super) fn current_stock_memory(&self) -> Option<&StockMemory> {
        self.stock_memories.get(self.cursor)
    }

    fn solver_may_know_all(&self, piles: &[PileSnapshot]) -> bool {
        self.knowledge == HintKnowledge::Full
            || self
                .current_stock_memory()
                .is_some_and(|memory| !has_unknown(piles, memory))
    }

    fn leads_to_new_position(&self, mv: Move) -> bool {
        let mut next = self.game.fork();
        next.apply(mv)
            .is_ok_and(|()| !self.reached(position_key(&next.piles())))
    }

    fn reached(&self, key: u64) -> bool {
        self.positions
            .get(..=self.cursor)
            .unwrap_or_default()
            .contains(&key)
    }
}

fn has_unknown(piles: &[PileSnapshot], memory: &StockMemory) -> bool {
    piles.iter().any(|snapshot| {
        let is_stock = snapshot.pile == PileRef::Stock;
        snapshot
            .cards
            .iter()
            .enumerate()
            .any(|(index, tc)| !tc.face_up && !(is_stock && memory.knows_stock_slot(index)))
    })
}
