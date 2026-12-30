//! The game lifecycle: dealing a new game, searching for a winnable deal, resuming the saved game
//! and replaying the same seed.

use std::time::Duration;

use oxysol_core::{GameOptions, Session, Variant};

use super::super::deals::Origin;
use super::super::persist::move_count;
use super::super::{App, Modal};
use crate::action::Screen;
use crate::effect::Effect;
use crate::events::AppEvent;
use crate::screens::board::Start;
use crate::solver::{DealCheck, Lane, Proof, solver_covers};
use crate::widgets::overlay::TextDialog;

impl App {
    /// Deals the new game `deal` asks for, or asks first when that would give up an unfinished game
    /// with a move in it. Every way to a new game ends here, so no screen asks by itself. An alert
    /// on the screen, as after a failed start, is read before the question.
    pub(super) fn deal_or_ask(&mut self, deal: Effect) {
        if !matches!(self.abandoned_game(), Some((_, true))) {
            self.deal(deal);
            return;
        }
        let prompt = if self.screen == Screen::Board {
            "board.confirm.new_game"
        } else {
            "menu.confirm.start_over_saved"
        };
        let question = Modal::confirm(prompt, Effect::GiveUp(Box::new(deal)));
        if matches!(
            self.overlays.modal,
            Some(Modal::Text(TextDialog::Alert { .. }))
        ) {
            self.push_alert(question);
        } else {
            self.open_modal(question);
        }
    }

    /// Deals the new game `deal` asks for; any other effect deals nothing. The moves window closes
    /// first: it belongs to the old game, and a search for a winnable deal would wait behind it.
    pub(super) fn deal(&mut self, deal: Effect) {
        if matches!(self.overlays.modal, Some(Modal::Moves(_))) {
            self.close_modal();
        }
        if let Effect::Start {
            variant,
            seed,
            undo_allowed,
        } = deal
        {
            let options = self.settings.game_options.for_variant(variant);
            self.start_game(variant, seed, options, undo_allowed);
        } else if let Effect::Replay {
            variant,
            seed,
            options,
            undo_allowed,
        } = deal
        {
            self.start_game(variant, Some(seed), options, undo_allowed);
        } else if deal == Effect::SameSeed {
            self.same_seed();
        } else {
            tracing::error!(effect = ?deal, "an effect that deals no game was agreed to");
        }
    }

    /// Deals `variant` under `options`. The winnable search runs only when [`solver_covers`]
    /// holds for `variant` and `options`.
    fn start_game(
        &mut self,
        variant: Variant,
        seed: Option<u64>,
        options: GameOptions,
        undo_allowed: bool,
    ) {
        let options = options.for_variant(variant);
        let solvable = solver_covers(variant, options);
        match seed {
            Some(seed) => self.begin_game(
                variant,
                seed,
                options,
                undo_allowed,
                Origin::Chosen { check: solvable },
            ),
            None if self.settings.winnable_only && solvable => {
                self.begin_search(variant, options, undo_allowed);
            }
            None => {
                let seed = self.services.next_seed();
                self.begin_game(variant, seed, options, undo_allowed, Origin::Fresh);
            }
        }
    }

    pub(in crate::app) fn begin_game(
        &mut self,
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
        origin: Origin,
    ) {
        let options = options.for_variant(variant);
        let abandoned = self.abandoned_game();
        self.abandon_saved();
        if let Some((abandoned_variant, moved)) = abandoned {
            self.emit(AppEvent::GameAbandoned {
                variant: abandoned_variant,
                moved,
            });
        }
        self.saves.set_restarted(false);
        self.drop_best_line();
        self.clear_deal_moves();
        self.drop_winnable();
        self.services.solver.cancel(Lane::Deals);
        self.solver.clear_check();
        tracing::info!(?variant, seed, ?options, ?origin, "new game dealt");
        let recorded =
            self.services
                .storage
                .borrow_mut()
                .start_game(variant, seed, options, undo_allowed);
        let id = recorded.as_ref().ok().copied();
        let start = Start {
            id,
            elapsed: Duration::ZERO,
            undo_allowed,
        };
        self.screens.board.begin(
            Session::with_options(variant, seed, options),
            start,
            self.now,
        );
        self.enter_board();
        self.note_write(recorded.map(drop), "the new game could not be recorded");
        match origin {
            Origin::Fresh | Origin::Chosen { check: false } => {}
            Origin::Searched(proof) => {
                self.screens.board.set_deal(DealCheck::Known(proof));
                if proof == Proof::Winnable {
                    self.record_proof(proof);
                }
            }
            Origin::Chosen { check: true } => self.start_check(variant, seed, options),
        }
        self.emit(AppEvent::GameStarted { variant });
    }

    pub(in crate::app) fn abandoned_game(&self) -> Option<(Variant, bool)> {
        if let Some(session) = self
            .screens
            .board
            .session()
            .filter(|_| !self.screens.board.is_won())
        {
            return Some((session.variant(), session.moves_made() > 0));
        }
        self.saves
            .saved()
            .map(|saved| (saved.record.variant, saved.record.cursor > 0))
    }

    pub(super) fn resume_game(&mut self) {
        let Some(saved) = self.saves.saved().cloned() else {
            return;
        };
        let moves = move_count(saved.record.cursor);
        let (id, elapsed_ms) = (saved.id, saved.elapsed_ms);
        let (saved_variant, saved_seed, cursor, moves_len) = (
            saved.record.variant,
            saved.record.seed,
            saved.record.cursor,
            saved.record.moves.len(),
        );
        match Session::restore(saved.record) {
            Ok(session) => {
                let elapsed = Duration::from_millis(elapsed_ms);
                let undo_allowed = saved.undo_allowed;
                let start = Start {
                    id: Some(id),
                    elapsed,
                    undo_allowed,
                };
                let (variant, seed, options) =
                    (session.variant(), session.seed(), session.options());
                let solvable = solver_covers(variant, options);
                self.drop_best_line();
                self.clear_deal_moves();
                self.drop_winnable();
                self.screens.board.begin(session, start, self.now);
                let counters = self.stored_counters(id);
                self.saves.set_restarted(counters.restarts > 0);
                self.screens.board.set_assist(counters.assist);
                if !undo_allowed {
                    self.screens.board.set_restarts(counters.restarts);
                }
                self.enter_board();
                self.services.solver.cancel(Lane::Deals);
                if solvable {
                    self.start_check(variant, seed, options);
                }
                tracing::info!(id = id.0, ?variant, seed, moves, "saved game resumed");
            }
            Err(error) => {
                tracing::warn!(
                    id = id.0,
                    variant = ?saved_variant,
                    seed = saved_seed,
                    cursor,
                    moves_len,
                    error = &error as &dyn std::error::Error,
                    "the saved game could not be restored; removing it"
                );
                self.discard_unusable_save(Some((id, saved_variant, elapsed_ms, moves)));
                self.push_alert(Modal::alert("common.error.resume"));
            }
        }
    }

    /// Deals the game that was just played again from its seed, through the new-game path.
    fn same_seed(&mut self) {
        let Some(session) = self.screens.board.session() else {
            return;
        };
        let (variant, seed, options) = (session.variant(), session.seed(), session.options());
        let undo_allowed = self.screens.board.undo_allowed();
        self.start_game(variant, Some(seed), options, undo_allowed);
    }
}

#[cfg(test)]
mod tests;
