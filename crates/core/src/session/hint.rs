//! Hints of a session: the solver answers when it may know everything relevant, samples several
//! completions of unknown cards under player knowledge (accepting a move only on a quorum and a
//! clear margin over the rule hint), and falls back to the game's ranked rule candidates otherwise.
//! The rules-only knowledge skips the solver and returns the rule hint directly.

use super::no_win::no_win_possible;
use super::position::position_key;
use super::stock_memory::StockMemory;
use super::vote::SearchContext;
use super::{RestoreError, Session};
use crate::game::HintKnowledge;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::{self, SolveBudget, Verdict};
use std::cell::OnceCell;

/// What a hint says for the current position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintAnswer {
    /// A move to show that does not return to a position this game has already had.
    Move(Move),
    /// A closed-circle search under the player's knowledge proved that no win is possible from
    /// here; it makes no claim when it reaches its position limit first.
    NoWinPossible,
    /// No usable move was found, and the position was not proven unwinnable.
    NoMove,
}

/// Node budget of a hint search with full knowledge or nothing unknown. Release timings on
/// mid-game positions (seeds 0..50, after 10 and 30 rule-hint moves) gave p90 at or under 150 ms
/// for every variant and a worst case under 500 ms at this budget.
pub(super) const HINT_BUDGET: SolveBudget = SolveBudget::nodes(40_000);

impl Session {
    /// The best hint that does not return to a position this game has already had. With full
    /// knowledge, or a position with nothing unknown, the solver's first winning move wins when
    /// it is legal and new; under player knowledge with unknown cards, K sampled completions vote
    /// on the first move and override the rule hint when they reach quorum and beat it clearly;
    /// otherwise the first of [`crate::game::Game::hint_candidates`] whose result is new.
    /// With [`HintKnowledge::Rules`] this is exactly the rule hint, with no solver involved.
    /// `None` when no usable move exists. Pure: neither the game nor the history changes, and the
    /// answer is worked out at the first question and kept until the position changes.
    pub fn hint(&self) -> Option<Move> {
        *self.answers.hint.get_or_init(|| self.find_hint())
    }

    /// Ranked good moves for the current position, starting with [`Session::hint`], followed by
    /// any other [`crate::game::Game::hint_candidates`] that do not return to a position this game
    /// has already had. Empty when no usable move exists.
    pub fn hints(&self) -> Vec<Move> {
        let Some(first) = self.hint() else {
            return Vec::new();
        };
        self.hints_starting_with(first)
    }

    /// `first` followed by any other [`crate::game::Game::hint_candidates`] that do not return to
    /// a position this game has already had, without duplicates.
    pub fn hints_starting_with(&self, first: Move) -> Vec<Move> {
        let mut list = vec![first];
        for mv in self.game.hint_candidates(self.knowledge) {
            if !list.contains(&mv) && self.leads_to_new_position(mv) {
                list.push(mv);
            }
        }
        list
    }

    /// What the hint says for the current position.
    ///
    /// Relates to [`Session::hint`] as follows: when `hint()` yields `Some(mv)`, this returns
    /// [`HintAnswer::Move`]`(mv)`; when `hint()` yields `None` (no candidate brings anything new),
    /// this checks whether no win is possible from here under the player's knowledge and returns
    /// [`HintAnswer::NoWinPossible`] only after a closed-circle search proves it, otherwise
    /// [`HintAnswer::NoMove`]. Pure: worked out at the first question and kept until the
    /// position or hint knowledge changes.
    pub fn hint_answer(&self) -> HintAnswer {
        *self
            .answers
            .hint_answer
            .get_or_init(|| self.find_hint_answer())
    }

    /// The hint from the game's ranked candidates only, never asking the solver: cheap enough for
    /// callers that only check whether the hint action is available on a redraw.
    pub fn rule_hint(&self) -> Option<Move> {
        *self.answers.rule_hint.get_or_init(|| self.find_rule_hint())
    }

    /// Sets what hints may know. The cached hints are dropped only when the value changes, and
    /// stock memory is rebuilt to match the new limit; a failed replay leaves the session as it was.
    pub fn set_hint_knowledge(&mut self, knowledge: HintKnowledge) -> Result<(), RestoreError> {
        if self.knowledge != knowledge {
            let old_limit = self.stock_limit();
            let new_limit = StockMemory::limit_for(self.variant, knowledge);
            if old_limit != new_limit {
                self.rebuild_stock_memories(new_limit)?;
            }
            self.knowledge = knowledge;
            self.answers.hint = OnceCell::new();
            self.answers.hint_answer = OnceCell::new();
            self.answers.rule_hint = OnceCell::new();
        }
        Ok(())
    }

    /// What hints of this session may know.
    pub fn hint_knowledge(&self) -> HintKnowledge {
        self.knowledge
    }

    fn find_hint(&self) -> Option<Move> {
        if self.knowledge == HintKnowledge::Rules {
            return self.rule_hint();
        }
        self.solver_hint().or_else(|| self.rule_hint())
    }

    fn find_hint_answer(&self) -> HintAnswer {
        if let Some(mv) = self.hint() {
            return HintAnswer::Move(mv);
        }
        if self.no_win_possible() {
            return HintAnswer::NoWinPossible;
        }
        HintAnswer::NoMove
    }

    fn no_win_possible(&self) -> bool {
        no_win_possible(self.game.as_ref())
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
        if self.solver_may_know_all(&piles) {
            let mv = self.full_solver_move()?;
            self.usable_solver_move(mv).then_some(mv)
        } else {
            self.sampled_solver_move(&piles)
        }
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
        let search = SearchContext {
            variant: self.variant,
            options: self.options,
        };
        search.pick_sampled_move(
            self.game.as_ref(),
            piles,
            memory,
            || self.rule_hint(),
            |mv| self.usable_solver_move(mv),
        )
    }

    fn usable_solver_move(&self, mv: Move) -> bool {
        self.legal_moves().contains(&mv) && self.leads_to_new_position(mv)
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
