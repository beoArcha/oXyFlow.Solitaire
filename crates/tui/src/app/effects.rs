//! Applying an [`Effect`]: the dispatch table. Navigation, the modal layer, the game lifecycle
//! and settings apply their own parts in the sibling modules.

use oxysol_core::Session;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{App, Modal};
use crate::action::{BoardInput, Screen};
use crate::effect::Effect;
use crate::events::AppEvent;

mod lifecycle;
mod modal;
mod navigation;
mod settings;

/// Localization key for the alert shown when a storage operation fails.
pub(super) const STORAGE_ERROR_ALERT: &str = "common.error.storage";

impl App {
    pub(crate) fn apply(&mut self, effect: Effect) {
        #[cfg(test)]
        {
            self.apply_calls += 1;
        }
        let mut board_acted = false;
        let mut pending = Some(effect);
        while let Some(next) = pending {
            board_acted |= matches!(next, Effect::Board(_));
            pending = self.apply_one(next);
        }
        if board_acted {
            self.sync_moves_window();
        }
        self.sync_board();
    }

    fn sync_moves_window(&mut self) {
        if !matches!(self.overlays.modal, Some(Modal::Moves(_))) {
            return;
        }
        if self.screen != Screen::Board {
            self.close_modal();
            return;
        }
        let entries = self.screens.board.window_entries();
        if let Some(Modal::Moves(window)) = &mut self.overlays.modal {
            window.refresh(entries);
        }
    }

    fn apply_one(&mut self, effect: Effect) -> Option<Effect> {
        match effect {
            Effect::None => {}
            Effect::Goto(screen) => self.goto(screen),
            deal @ (Effect::Start { .. } | Effect::Replay { .. } | Effect::SameSeed) => {
                self.deal_or_ask(deal);
            }
            Effect::GiveUp(deal) => self.deal(*deal),
            Effect::SearchStep(command) => self.search_step(command),
            Effect::Resume => self.resume_game(),
            Effect::Restart => {
                if self.restart_game()
                    && let Some(variant) = self.screens.board.session().map(Session::variant)
                {
                    self.saves.set_restarted(true);
                    self.emit(AppEvent::GameRestarted { variant });
                }
            }
            Effect::Apply(settings) => self.apply_settings(settings),
            Effect::AnswerSeason { due, agreed } => self.answer_season(due, agreed),
            Effect::ResetSettings => self.reset_settings(),
            Effect::Open(request) => {
                let modal = self.build_modal(request);
                self.open_modal(modal);
            }
            Effect::CardSize(size) => self.set_card_size(size),
            Effect::Board(action) => {
                let follow = self.run_board_action(action);
                return (!matches!(follow, Effect::None)).then_some(follow);
            }
            Effect::HowToPlay => self.open_how_to_play(),
            Effect::Listen => self.toggle_sample(),
            Effect::CopySeed { variant, seed } => self.copy_deal(variant, seed),
            Effect::Export => self.export_game(),
            Effect::Winnable => self.ask_winnable(),
            Effect::BestMove => self.ask_best_move(true),
            Effect::FullHint => self.ask_best_move(false),
            Effect::CheckWinnable(targets) => self.start_stats_check(targets),
            Effect::ClearHistory => self.clear_history(),
            Effect::Quit => {
                self.save_board();
                self.quit = true;
            }
        }
        None
    }

    fn run_board_action(&mut self, action: BoardInput) -> Effect {
        if self.screen != Screen::Board {
            return Effect::None;
        }
        let ctx = self.view.ctx(
            &self.settings,
            &self.services,
            &self.saves,
            &self.events,
            self.now,
        );
        let neutral = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
        self.screens.board.handle(&neutral, Some(action), &ctx)
    }
}
