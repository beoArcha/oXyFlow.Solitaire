//! Deals and the solver: the search for a winnable deal behind a dialog, and the background check
//! of a deal the player chose (a typed seed, a replay, a resumed game). A seed the player chose is
//! never replaced; the header only reports what the solver found out about it.

use std::time::Duration;

use oxysol_core::{GameOptions, Variant};

use super::search::{SEED_CAP, Search, Step};
use super::{App, Modal};
use crate::action::SearchCommand;
use crate::effect::CheckTarget;
use crate::screens::board::Question;
use crate::solver::{Answer, DealCheck, Lane, Proof, Query};
use crate::storage::GameId;
use crate::widgets::overlay::TextDialog;

/// How long a search runs before its progress dialog appears at all.
const SEARCH_DIALOG_DELAY: Duration = Duration::from_millis(500);

/// How long the search dialog stays once it appeared, so a deal found at once can be read.
const SEARCH_DIALOG_MIN_SHOW: Duration = Duration::from_millis(1000);

/// A deal being checked in the background.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Check {
    id: u64,
    seed: u64,
}

impl Check {
    pub(super) fn new(id: u64, seed: u64) -> Self {
        Self { id, seed }
    }

    pub(super) fn id(self) -> u64 {
        self.id
    }
}

/// Where the seed of a new game came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    /// A random seed of a game that did not ask for a winnable deal: nothing is known.
    Fresh,
    /// A seed the solver proved or could not decide during a search.
    Searched(Proof),
    /// A seed the player chose: dealt as given and checked in the background when `check` holds.
    Chosen { check: bool },
}

impl App {
    pub(super) fn next_query_id(&mut self) -> u64 {
        self.solver.next_query_id()
    }

    fn submit_batch(&mut self) {
        let Some((variant, options)) = self
            .solver
            .search
            .as_ref()
            .map(|search| (search.variant, search.options))
        else {
            return;
        };
        let first_id = self.solver.next_query();
        let seeds: Vec<u64> = (0..SEED_CAP).map(|_| self.services.next_seed()).collect();
        for seed in &seeds {
            let id = self.next_query_id();
            self.services
                .solver
                .submit(Query::deal_with(id, variant, *seed, options));
        }
        if let Some(search) = self.solver.search.as_mut() {
            search.begin_batch(first_id, seeds);
        }
    }

    /// Starts a search and queues the first batch of seeds. Its dialog appears only when the search
    /// takes long enough, so a deal found at once never flashes it.
    pub(super) fn begin_search(
        &mut self,
        variant: Variant,
        options: GameOptions,
        undo_allowed: bool,
    ) {
        let options = options.for_variant(variant);
        self.services.solver.cancel(Lane::Deals);
        self.solver.clear_check();
        self.solver.search = Some(Search::new(variant, options, undo_allowed, self.now));
        self.submit_batch();
        self.advance_search();
    }

    fn show_search(&mut self, focus: usize) {
        if self.search_covered() {
            return;
        }
        let now = self.now;
        let Some(search) = self.solver.search.as_mut() else {
            return;
        };
        search.shown.get_or_insert(now);
        let modal = Modal::Text(TextDialog::Search(search.progress(focus, now)));
        if matches!(self.modal, Some(Modal::Text(TextDialog::Search(_)))) {
            self.modal = Some(modal);
        } else {
            self.open_modal(modal);
        }
    }

    /// Whether another dialog or the quit question covers the screen; the search then waits with
    /// its own dialog.
    fn search_covered(&self) -> bool {
        self.quit_asked.is_some()
            || (self.modal.is_some()
                && !matches!(self.modal, Some(Modal::Text(TextDialog::Search(_)))))
    }

    /// Opens the search dialog once the search has lasted long enough and deals a found seed once
    /// that dialog has been visible for its minimum time. Called after every input, so a tick
    /// advances both waits.
    fn advance_search(&mut self) {
        let Some(search) = self.solver.search.as_ref() else {
            return;
        };
        if self.search_covered() {
            return;
        }
        let (shown, found) = (search.shown, search.found);
        let waited = self.now.saturating_duration_since(search.started);
        if shown.is_some() {
            let focus = self.search_focus();
            self.show_search(focus);
        } else if found.is_none() && (search.is_capped() || waited >= SEARCH_DIALOG_DELAY) {
            let focus = self.search_focus();
            self.show_search(focus);
            return;
        }
        let Some(seed) = found else {
            return;
        };
        let readable =
            shown.is_none_or(|at| self.now.saturating_duration_since(at) >= SEARCH_DIALOG_MIN_SHOW);
        if readable {
            self.deal_found(seed);
        }
    }

    fn log_search_summary(&self, outcome: &'static str) {
        if let Some(search) = self.solver.search.as_ref() {
            tracing::info!(
                variant = ?search.variant,
                tried = search.progress(0, self.now).tried,
                outcome,
                elapsed_ms = u64::try_from(
                    self.now
                        .saturating_duration_since(search.started)
                        .as_millis()
                )
                .unwrap_or(u64::MAX),
                "winnable search finished"
            );
        }
    }

    /// Ends a search without dealing: the screen and the game below stay as they were.
    pub(super) fn cancel_search(&mut self) {
        self.log_search_summary("cancelled");
        self.end_search();
    }

    fn deal_found(&mut self, seed: u64) {
        let Some(search) = self.solver.search.as_ref() else {
            return;
        };
        let (variant, options, undo_allowed, win, moves) = (
            search.variant,
            search.options,
            search.undo_allowed,
            search.found_win,
            search.found_moves.clone(),
        );
        self.log_search_summary("found");
        self.end_search();
        if matches!(self.modal, Some(Modal::Text(TextDialog::Search(_)))) {
            self.close_modal();
        }
        self.begin_game(
            variant,
            seed,
            options,
            undo_allowed,
            Origin::Searched(Proof::Winnable),
        );
        self.screens.board.set_win(Question::Deal, win);
        self.record_deal_moves(variant, seed, options.for_variant(variant), moves);
    }

    fn search_focus(&self) -> usize {
        let Some(Modal::Text(TextDialog::Search(progress))) = &self.modal else {
            return 0;
        };
        progress.focus
    }

    /// Applies a button of the search dialog; the dialog is already closed.
    pub(super) fn search_step(&mut self, command: SearchCommand) {
        match command {
            SearchCommand::Cancel => {
                self.log_search_summary("cancelled");
                self.end_search();
            }
            SearchCommand::More => {
                self.submit_batch();
                self.show_search(0);
            }
            SearchCommand::PlayUnproven => {
                let chosen = self
                    .solver
                    .search
                    .as_ref()
                    .and_then(|search| search.candidate().map(|seed| (search, seed)))
                    .map(|(search, seed)| {
                        (search.variant, search.options, seed, search.undo_allowed)
                    });
                self.log_search_summary("play_unproven");
                self.end_search();
                if let Some((variant, options, seed, undo_allowed)) = chosen {
                    self.begin_game(
                        variant,
                        seed,
                        options,
                        undo_allowed,
                        Origin::Searched(Proof::Unknown),
                    );
                }
            }
        }
    }

    fn end_search(&mut self) {
        self.solver.end_search(&mut *self.services.solver);
    }

    /// Collects what the solver has answered; called on every input, so
    /// [`crate::clock::INTERFACE_TICK`] also advances a search.
    pub(super) fn poll_solver(&mut self) {
        for answer in self.services.solver.poll() {
            self.on_answer(answer);
        }
        self.advance_search();
    }

    fn on_answer(&mut self, answer: Answer) {
        if answer.stopped {
            return;
        }
        if self
            .solver
            .search
            .as_ref()
            .is_some_and(|search| search.owns(answer.id))
        {
            self.on_search_answer(answer);
        } else if self.solver.owns_check(answer.id) {
            self.on_check_answer(answer);
        } else if self
            .solver
            .winnable
            .as_ref()
            .is_some_and(|asked| asked.owns(answer.id))
        {
            self.on_position_answer(answer);
        } else if let Some(game) = self.screens.stats.record_answer(&answer) {
            self.store_proof(game, answer.proof);
        }
    }

    /// Queues the checks the statistics screen asked for. Each target gets its own query id; the
    /// answers come back through `poll_solver` and are stored one by one.
    pub(super) fn start_stats_check(&mut self, targets: Vec<CheckTarget>) {
        let jobs = targets
            .into_iter()
            .map(|target| {
                let id = self.next_query_id();
                self.services.solver.submit(Query::deal_with(
                    id,
                    target.variant,
                    target.seed,
                    target.options,
                ));
                (id, target.game)
            })
            .collect();
        self.screens.stats.begin_run(jobs, self.now);
    }

    /// Ends the checks of the statistics screen and drops the queries the solver has not started.
    pub(super) fn stop_stats_check(&mut self) {
        if self.screens.stats.end_run() {
            self.services.solver.cancel(Lane::Deals);
        }
    }

    fn on_search_answer(&mut self, answer: Answer) {
        let Some(search) = self.solver.search.as_mut() else {
            return;
        };
        let (win, moves) = (answer.win(), answer.moves.clone());
        let step = search.record(answer);
        match step {
            Step::Found(seed) => {
                self.services.solver.cancel(Lane::Deals);
                if let Some(search) = self.solver.search.as_mut() {
                    search.found = Some(seed);
                    search.found_moves = moves;
                    search.found_win = win;
                }
                self.advance_search();
            }
            Step::Searching => self.advance_search(),
            Step::Capped => {
                self.log_search_summary("capped");
                self.advance_search();
            }
        }
    }

    /// Asks the solver about a deal the player chose and shows "checking" in the header.
    pub(super) fn start_check(&mut self, variant: Variant, seed: u64, options: GameOptions) {
        let id = self.next_query_id();
        self.solver.start_check(id, seed);
        self.screens.board.start_deal_work(self.now);
        self.screens.board.set_deal(DealCheck::Checking);
        self.services
            .solver
            .submit(Query::deal_with(id, variant, seed, options));
    }

    /// Stops the chosen-deal check and clears "This deal"; a late answer is ignored.
    pub(super) fn stop_deal_check(&mut self) {
        self.solver.cancel_check(&mut *self.services.solver);
        if self.screens.board.deal() == DealCheck::Checking {
            self.screens.board.set_deal(DealCheck::Unchecked);
        }
    }

    fn on_check_answer(&mut self, answer: Answer) {
        let Some(check) = self.solver.take_check() else {
            return;
        };
        let deal = self
            .screens
            .board
            .session()
            .map(|session| (session.variant(), session.seed(), session.options()));
        let Some((variant, seed, options)) = deal.filter(|(_, seed, _)| *seed == check.seed) else {
            return;
        };
        let proof = answer.proof;
        if proof == Proof::Winnable {
            self.record_deal_moves(variant, seed, options, answer.moves.clone());
        }
        self.screens.board.set_deal(DealCheck::Known(proof));
        self.screens.board.set_win(Question::Deal, answer.win());
        self.record_proof(proof);
        self.on_deal_answer(proof, &answer.moves);
    }

    /// Writes what is known about the running deal to its history row. The mark is advisory, so a
    /// failure is logged and never alerted.
    pub(super) fn record_proof(&mut self, proof: Proof) {
        let Some(id) = self.screens.board.game_id() else {
            return;
        };
        self.store_proof(id, proof);
    }

    /// Writes the proof of a game to its history row; a failure is logged, never alerted.
    pub(super) fn store_proof(&mut self, id: GameId, proof: Proof) {
        let result = self.services.storage.borrow_mut().record_proof(id, proof);
        if let Err(error) = result {
            tracing::warn!(
                error = &error as &dyn std::error::Error,
                "the winnability of the deal could not be recorded"
            );
        }
    }
}
