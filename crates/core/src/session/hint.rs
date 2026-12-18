//! Hints of a session: the solver answers when it may know everything relevant, and the game's
//! ranked candidates answer otherwise or when the solver cannot give a usable move.

use super::Session;
use crate::game::HintKnowledge;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot};
use crate::session::position::position_key;
use crate::solver::{self, SolveBudget, Verdict};
use std::cell::OnceCell;

/// Node budget of a hint search. Release timings on mid-game positions (seeds 0..50, after 10 and
/// 30 rule-hint moves) gave p90 at or under 150 ms for every variant and a worst case under
/// 500 ms at this budget.
pub(super) const HINT_BUDGET: SolveBudget = SolveBudget::nodes(40_000);

impl Session {
    /// The best hint that does not return to a position this game has already had. With full
    /// knowledge, or a position with nothing hidden, the solver's first winning move wins when it
    /// is legal and new; otherwise the first of [`crate::game::Game::hint_candidates`] whose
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

    /// Sets what hints may know. The cached hints are dropped only when the value changes.
    pub fn set_hint_knowledge(&mut self, knowledge: HintKnowledge) {
        if self.knowledge != knowledge {
            self.knowledge = knowledge;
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
        if !self.solver_may_know_all() {
            return None;
        }
        let Verdict::Winnable { moves } = solver::solve_from_with(
            self.variant,
            self.seed,
            self.options,
            self.played(),
            HINT_BUDGET,
        ) else {
            return None;
        };
        let mv = *moves.first()?;
        let legal = self.legal_moves().contains(&mv);
        (legal && self.leads_to_new_position(mv)).then_some(mv)
    }

    fn solver_may_know_all(&self) -> bool {
        self.knowledge == HintKnowledge::Full || !has_hidden(&self.game.piles())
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

fn has_hidden(piles: &[PileSnapshot]) -> bool {
    piles.iter().any(|snapshot| match snapshot.pile {
        PileRef::Stock => !snapshot.cards.is_empty(),
        _ => snapshot.cards.iter().any(|card| !card.face_up),
    })
}
