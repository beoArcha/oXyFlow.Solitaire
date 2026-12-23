//! Stopping the solver work from the key where there is no dialog and from the clickable lines
//! of the board, the statistics and the quick options dialog.

use super::{App, Modal};
use crate::action::Screen;
use crate::screens::board::WorkTarget;
use crate::solver::DealCheck;
use crate::widgets::overlay::TextDialog;

impl App {
    /// Stops the solver work of the current screen at the key of the work line; `false` when
    /// no work on this screen answers to it.
    pub(super) fn stop_work_from_key(&mut self) -> bool {
        if self.too_small() {
            return false;
        }
        if self.search.is_some()
            && (self.modal.is_none()
                || matches!(self.modal, Some(Modal::Text(TextDialog::Search(_)))))
        {
            if self.modal.is_some() {
                self.close_modal();
            }
            self.cancel_search();
            return true;
        }
        match self.screen {
            Screen::Board => match &self.modal {
                None | Some(Modal::Quick(_)) => self.stop_board_work(),
                Some(
                    Modal::Help(_)
                    | Modal::Guide(_)
                    | Modal::Moves(_)
                    | Modal::Player(_)
                    | Modal::Win(_)
                    | Modal::Text(_),
                ) => false,
            },
            Screen::Stats => match &self.modal {
                None => {
                    if !self.screens.stats.running() {
                        return false;
                    }
                    self.stop_stats_check();
                    true
                }
                Some(
                    Modal::Help(_)
                    | Modal::Guide(_)
                    | Modal::Moves(_)
                    | Modal::Quick(_)
                    | Modal::Player(_)
                    | Modal::Win(_)
                    | Modal::Text(_),
                ) => false,
            },
            Screen::MainMenu | Screen::GameSelect | Screen::Settings | Screen::Achievements => {
                false
            }
        }
    }

    /// Applies a click on a work line or on the answers row that asked to stop its check.
    pub(super) fn apply_work_stop_requests(&mut self) {
        if let Some(target) = self.screens.board.take_work_stop() {
            match target {
                WorkTarget::Deal => self.stop_board_deal_check(),
                WorkTarget::Here => self.stop_board_here_check(),
            }
        }
        if self.screens.stats.take_stop_request() {
            self.stop_stats_check();
        }
        let quick_stop = match &mut self.modal {
            Some(Modal::Quick(state)) => state.take_stop_request(),
            Some(
                Modal::Help(_)
                | Modal::Guide(_)
                | Modal::Moves(_)
                | Modal::Player(_)
                | Modal::Win(_)
                | Modal::Text(_),
            )
            | None => false,
        };
        if quick_stop {
            self.stop_board_work();
        }
    }

    /// Whether a solver check of the board runs or waits to run, so that there is one to stop.
    pub(super) fn board_work_runs(&self) -> bool {
        self.screens.board.deal() == DealCheck::Checking
            || self.screens.board.here() == DealCheck::Checking
            || self
                .winnable
                .as_ref()
                .is_some_and(|asked| asked.is_checking())
            || self.best_move_wanted
            || self.check.is_some()
    }

    fn stop_board_work(&mut self) -> bool {
        if !self.board_work_runs() {
            return false;
        }
        self.drop_winnable();
        self.stop_deal_check();
        true
    }

    fn stop_board_deal_check(&mut self) {
        if self
            .winnable
            .as_ref()
            .is_some_and(|asked| asked.is_at_deal())
        {
            self.drop_winnable();
        }
        self.stop_deal_check();
    }

    fn stop_board_here_check(&mut self) {
        let stage = self
            .winnable
            .as_ref()
            .map(|asked| (asked.is_checking(), asked.is_at_deal()));
        match stage {
            Some((true, _)) => self.drop_winnable(),
            Some((_, true)) => {
                self.drop_winnable();
                self.stop_deal_check();
            }
            _ => {
                if self.screens.board.here() == DealCheck::Checking {
                    self.screens.board.set_here(DealCheck::Unchecked);
                }
            }
        }
    }
}
