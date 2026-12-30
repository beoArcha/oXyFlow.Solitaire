//! Solver work state for [`App`](super::App): the active winnable-deal search, the chosen-deal
//! check, the in-play position check, and cached winning lines.

use oxysol_core::{GameOptions, Move, Session, Variant};

use super::best_move::{BestLine, DealMoves};
use super::deals::Check;
use super::search::Search;
use super::winnable::Asked;
use crate::screens::board::Question;
use crate::solver::{DealCheck, Lane, Proof, Solver};

/// All in-flight solver queries and cached winning lines owned by `App`.
#[derive(Default)]
pub(super) struct SolverState {
    pub(super) search: Option<Search>,
    pub(super) winnable: Option<Asked>,
    pub(super) best_line: Option<BestLine>,
    pub(super) deal_moves: Option<DealMoves>,
    pub(super) best_move_wanted: bool,
    check: Option<Check>,
    next_query: u64,
}

impl SolverState {
    pub(super) fn next_query_id(&mut self) -> u64 {
        let id = self.next_query;
        self.next_query += 1;
        id
    }

    pub(super) fn next_query(&self) -> u64 {
        self.next_query
    }

    pub(super) fn start_check(&mut self, id: u64, seed: u64) {
        self.check = Some(Check::new(id, seed));
    }

    pub(super) fn take_check(&mut self) -> Option<Check> {
        self.check.take()
    }

    pub(super) fn clear_check(&mut self) {
        self.check = None;
    }

    pub(super) fn owns_check(&self, id: u64) -> bool {
        self.check.is_some_and(|check| check.id() == id)
    }

    /// Cancels any active chosen-deal check on `solver`.
    pub(super) fn cancel_check(&mut self, solver: &mut dyn Solver) {
        if self.check.take().is_some() {
            solver.cancel(Lane::Deals);
        }
    }

    /// Cancels any active winnable-deal search on `solver`.
    pub(super) fn end_search(&mut self, solver: &mut dyn Solver) {
        solver.cancel(Lane::Deals);
        self.search = None;
    }

    /// Whether any board-level solver request is running or waiting on a deal check.
    pub(super) fn has_board_work(&self) -> bool {
        self.winnable.as_ref().is_some_and(Asked::is_checking)
            || self.best_move_wanted
            || self.check.is_some()
    }

    pub(super) fn record_deal_moves(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        moves: Vec<Move>,
    ) {
        if moves.is_empty() {
            return;
        }
        self.deal_moves = Some(DealMoves::new(variant, seed, options, moves));
    }

    pub(super) fn clear_deal_moves(&mut self) {
        self.deal_moves = None;
    }

    pub(super) fn drop_best_line(&mut self) {
        self.best_line = None;
        self.best_move_wanted = false;
    }

    /// Forgets the open position question and cancels its query on `solver`.
    pub(super) fn drop_winnable(&mut self, solver: &mut dyn Solver) {
        self.best_move_wanted = false;
        if let Some(asked) = self.winnable.take()
            && asked.is_checking()
        {
            solver.cancel(Lane::Position);
        }
    }

    /// What the facts say about the current position given the deal's check state.
    pub(super) fn here_check(&self, deal: DealCheck) -> DealCheck {
        use super::winnable::Stage;
        match self.winnable.as_ref().map(Asked::stage_kind) {
            None => DealCheck::Unchecked,
            Some(Stage::Checking(_)) => DealCheck::Checking,
            Some(Stage::AtDeal) => deal,
            Some(Stage::Known(proof)) => DealCheck::Known(proof),
        }
    }

    /// The settled answer for the current position question, if one is known.
    pub(super) fn settled_answer(&self, deal: DealCheck) -> Option<(Question, Proof)> {
        let asked = self.winnable.as_ref()?;
        match self.here_check(deal) {
            DealCheck::Known(proof) => Some((asked.stage_kind().question(), proof)),
            DealCheck::Unchecked | DealCheck::Checking => None,
        }
    }

    /// Keeps `best_line` while the player follows it forward and drops it otherwise.
    pub(super) fn follow_best_line(&mut self, session: Option<&Session>) {
        let Some(line) = self.best_line.as_mut() else {
            return;
        };
        let Some(session) = session else {
            self.best_line = None;
            return;
        };
        if !line.advance(session) {
            self.best_line = None;
        }
    }
}
