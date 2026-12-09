//! Applying an [`Effect`]: navigation, the modal layer, starting and resuming games, settings.

use std::time::Duration;

use oxysol_core::{GameOptions, Session, Variant};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::deals::Origin;
use super::{App, Modal, Screen};
use crate::action::Action;
use crate::audio::{AudioChannel, SoundCue};
use crate::celebration;
use crate::events::AppEvent;
use crate::screens::board::Start;
use crate::screens::{Effect, ViewCtx};
use crate::settings::{CardSizeSetting, Settings};
use crate::solver::{DealCheck, Lane, Proof, solver_covers};
use crate::widgets::overlay::dock::DockState;
use crate::widgets::overlay::{self, HelpTab, HelpWindow, HowToPlay, TextDialog, WinState};

impl App {
    pub(crate) fn apply(&mut self, effect: Effect) {
        #[cfg(test)]
        {
            self.apply_calls += 1;
        }
        let mut pending = Some(effect);
        while let Some(next) = pending {
            pending = self.apply_one(next);
        }
        self.sync_board();
    }

    fn apply_one(&mut self, effect: Effect) -> Option<Effect> {
        match effect {
            Effect::None => {}
            Effect::Goto(screen) => self.leave_or_ask(screen),
            Effect::Start {
                variant,
                seed,
                undo_allowed,
            } => {
                let options = self.settings.game_options.for_variant(variant);
                self.start_game(variant, seed, options, undo_allowed);
            }
            Effect::Replay {
                variant,
                seed,
                options,
                undo_allowed,
            } => self.start_game(variant, Some(seed), options, undo_allowed),
            Effect::SearchStep(command) => self.search_step(command),
            Effect::Resume => self.resume_game(),
            Effect::SameSeed => self.same_seed(),
            Effect::Restart => {
                if self.restart_game()
                    && let Some(variant) = self.screens.board.session().map(Session::variant)
                {
                    self.game_restarted = true;
                    self.emit(AppEvent::GameRestarted { variant });
                }
            }
            Effect::Apply(settings) => self.apply_settings(settings),
            Effect::Preview(settings) => self.preview_settings(settings),
            Effect::LeaveSettings { keep, to } => self.leave_settings(keep, to),
            Effect::Open(modal) => self.open_modal(modal),
            Effect::CardSize(size) => self.set_card_size(size),
            Effect::Board(action) => {
                let follow = self.run_board_action(action);
                return (!matches!(follow, Effect::None)).then_some(follow);
            }
            Effect::HowToPlay => self.open_how_to_play(),
            Effect::Listen => self.toggle_sample(),
            Effect::CopySeed(seed) => self.copy_seed(seed),
            Effect::Winnable => self.ask_winnable(),
            Effect::CheckWinnable(targets) => self.start_stats_check(targets),
            Effect::ClearHistory => self.clear_history(),
            Effect::Quit => {
                self.save_board();
                self.quit = true;
            }
        }
        None
    }

    fn run_board_action(&mut self, action: Action) -> Effect {
        if self.screen != Screen::Board {
            return Effect::None;
        }
        let ctx = view_ctx!(self);
        let neutral = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
        self.screens.board.handle(&neutral, Some(action), &ctx)
    }

    pub(super) fn goto(&mut self, screen: Screen) {
        if self.screen == Screen::Board && screen != Screen::Board {
            self.save_board();
        }
        if self.screen == Screen::Stats && screen != Screen::Stats {
            self.stop_stats_check();
        }
        if screen == Screen::MainMenu {
            self.refresh_menu_history();
        }
        let was_in_game = self.screen == Screen::Board;
        self.screen = screen;
        let in_game = self.screen == Screen::Board;
        if in_game != was_in_game {
            self.audio.set_in_game(in_game);
        }
        if screen == Screen::Stats {
            self.refresh_stats();
        }
        if screen == Screen::Achievements {
            self.refresh_achievements();
        }
        if screen == Screen::Board && self.modal.is_none() {
            self.screens.board.resume_clock(self.now);
        } else {
            self.screens.board.pause_clock(self.now);
        }
    }

    fn refresh_stats(&mut self) {
        let result = self.storage.borrow().history();
        match result {
            Ok(records) => self.screens.stats.show(records),
            Err(error) => {
                tracing::warn!(%error, "the game history could not be read");
                self.screens.stats.show_failure();
            }
        }
    }

    fn refresh_achievements(&mut self) {
        let result = self.storage.borrow().earned_achievements();
        match result {
            Ok(earned) => self.screens.achievements.show(earned),
            Err(error) => {
                tracing::warn!(%error, "earned achievements could not be read");
                self.screens.achievements.show_failure();
            }
        }
    }

    fn clear_history(&mut self) {
        let result = self.storage.borrow_mut().clear_history();
        if let Err(error) = result {
            tracing::warn!(%error, "the game history could not be cleared");
            self.open_modal(Modal::alert("common.error.storage"));
            return;
        }
        self.refresh_menu_history();
        if self.screen == Screen::Stats {
            self.refresh_stats();
        }
    }

    /// Hands the menu the game history, the statistics' zone and a fresh seed for the random replay.
    /// A fresh seed is drawn only while there is a game to replay, so the seeds of new games do not
    /// move on an empty history.
    pub(crate) fn refresh_menu_history(&mut self) {
        let history = self.storage.borrow().history();
        if let Err(error) = &history {
            tracing::warn!(%error, "the game history could not be read");
        }
        let fresh_seed = match &history {
            Ok(games) if !games.is_empty() => (self.seeds)(),
            Ok(_) | Err(_) => 0,
        };
        self.screens
            .menu
            .set_history(history, self.zone, fresh_seed);
    }

    /// Copies a seed to the clipboard and announces the result on the statistics screen. A failure
    /// is logged here, once per attempt, and the seed stays visible as text.
    pub(crate) fn copy_seed(&mut self, seed: u64) {
        let copied = match self.clipboard.copy(&seed.to_string()) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(%error, "the seed could not be copied");
                false
            }
        };
        self.screens.stats.announce_copy(seed, copied);
        self.screens.board.announce_copy(seed, copied);
    }

    pub(super) fn open_modal(&mut self, modal: Modal) {
        let mut modal = self.with_personal_best(modal);
        let scope = self.input_scope();
        if let Modal::Help(help) = &mut modal {
            let waste_key = self.settings.effective_waste_key();
            if help.tab == HelpTab::Keys {
                let context =
                    overlay::rules_context(&self.screens.board, self.settings.game_options);
                help.rules =
                    HowToPlay::with_options(context.rules, context.options).reached_from_help();
            }
            help.set_scope(scope);
            help.set_waste_key(waste_key);
        }
        let modal = self.with_win_celebration(modal);
        self.dock = DockState::default();
        self.screens
            .board
            .set_covered(matches!(modal, Modal::Text(TextDialog::Pause { .. })));

        self.screens.menu.window_opened();
        self.modal = Some(modal);
        self.sync_clock();
    }

    fn with_win_celebration(&mut self, modal: Modal) -> Modal {
        let Modal::Win(mut dialog) = modal else {
            return modal;
        };
        self.play_board_cues();
        let celebration = self.celebrations.pick(self.settings.celebrations);
        self.audio.play(SoundCue::Celebration(celebration));
        dialog.celebration = celebration;
        dialog.win = WinState::open(
            celebration::spec(celebration).frames,
            self.now,
            &self.settings,
            self.audio.status(),
        );
        Modal::Win(dialog)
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

    fn open_how_to_play(&mut self) {
        let context = overlay::rules_context(&self.screens.board, self.settings.game_options);
        let rules = HowToPlay::with_options(context.rules, context.options);
        self.open_modal(Modal::Help(HelpWindow::for_rules(rules)));
    }

    pub(super) fn close_modal(&mut self) {
        if matches!(self.modal, Some(Modal::Win(_))) {
            self.audio.stop(AudioChannel::Win);
        }
        self.modal = None;
        self.dock = DockState::default();
        self.screens.board.set_covered(false);
        if self.screen == Screen::Board {
            self.screens.board.resume_clock(self.now);
        }
    }

    /// Deals `variant` under `options`. The winnable search runs only for the default options,
    /// which are the only rules the solver models (T-53).
    fn start_game(
        &mut self,
        variant: Variant,
        seed: Option<u64>,
        options: GameOptions,
        undo_allowed: bool,
    ) {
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
                self.begin_search(variant, undo_allowed);
            }
            None => {
                let seed = (self.seeds)();
                self.begin_game(variant, seed, options, undo_allowed, Origin::Fresh);
            }
        }
    }

    pub(super) fn begin_game(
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
        self.game_restarted = false;
        self.drop_winnable();
        self.solver.cancel(Lane::Deals);
        self.check = None;
        tracing::info!(?variant, seed, ?options, ?origin, "new game dealt");
        let recorded = self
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
            Origin::Chosen { check: true } => self.start_check(variant, seed),
        }
        self.emit(AppEvent::GameStarted { variant });
    }

    fn abandoned_game(&self) -> Option<(Variant, bool)> {
        if let Some(session) = self
            .screens
            .board
            .session()
            .filter(|_| !self.screens.board.is_won())
        {
            return Some((session.variant(), session.moves_made() > 0));
        }
        self.saved
            .as_ref()
            .map(|saved| (saved.record.variant, saved.record.cursor > 0))
    }

    fn resume_game(&mut self) {
        let Some(saved) = self.saved.clone() else {
            return;
        };
        let moves = u32::try_from(saved.record.cursor).unwrap_or(u32::MAX);
        let (id, elapsed_ms) = (saved.id, saved.elapsed_ms);
        match Session::restore(saved.record) {
            Ok(session) => {
                let elapsed = Duration::from_millis(elapsed_ms);
                let undo_allowed = saved.undo_allowed;
                let start = Start {
                    id: Some(id),
                    elapsed,
                    undo_allowed,
                };
                let (variant, seed) = (session.variant(), session.seed());
                let solvable = solver_covers(variant, session.options());
                self.drop_winnable();
                self.screens.board.begin(session, start, self.now);
                let counters = self.stored_counters(id);
                self.game_restarted = counters.restarts > 0;
                self.screens.board.set_assist(counters.assist);
                if !undo_allowed {
                    self.screens.board.set_restarts(counters.restarts);
                }
                self.enter_board();
                self.solver.cancel(Lane::Deals);
                if solvable {
                    self.start_check(variant, seed);
                }
            }
            Err(error) => {
                tracing::warn!(%error, "the saved game could not be restored; removing it");
                self.discard_unusable_save(Some((id, elapsed_ms, moves)));
                self.open_modal(Modal::alert("common.error.resume"));
            }
        }
    }

    /// Changes the card size and saves it with the settings.
    fn set_card_size(&mut self, card_size: CardSizeSetting) {
        let settings = Settings {
            card_size,
            ..self.settings.clone()
        };
        self.apply_settings(settings);
    }

    pub(super) fn apply_settings(&mut self, settings: Settings) {
        self.show_settings(settings);
        self.persist_settings();
    }

    /// Makes `settings` the ones in use: the console, the theme and the running view follow. Nothing
    /// is saved.
    pub(super) fn show_settings(&mut self, mut settings: Settings) {
        let full_screen_changed = self.settings.full_screen != settings.full_screen;
        let window_size_changed = self.settings.window_size != settings.window_size;
        let console_font_changed = self.settings.console_font != settings.console_font
            || self.settings.console_face != settings.console_face
            || self.settings.console_font_size != settings.console_font_size;
        let priority_changed = self.settings.process_priority != settings.process_priority;
        let check = self.needs_graphics_check(&settings);
        if check {
            settings.glyph_mode = self.settings.glyph_mode;
        }
        let was_full_screen = self.full_screen.active;
        self.settings = settings;
        let waste_key = self.settings.effective_waste_key();
        if let Some(Modal::Help(help)) = &mut self.modal {
            help.set_waste_key(waste_key);
        }
        if full_screen_changed {
            self.full_screen_setting_changed();
        }
        let left_full_screen = was_full_screen && !self.full_screen.active;
        if window_size_changed || left_full_screen {
            self.sync_window_size();
        }
        if console_font_changed {
            self.console_font_setting_changed();
        }
        if priority_changed {
            self.priority_setting_changed();
        }
        if check {
            self.open_graphics_check();
        }
        self.refresh_view();
    }

    /// Saves the settings through storage. The first failure since the last successful write is
    /// logged and shown as an alert; later failures stay silent until a write succeeds again.
    pub(super) fn persist_settings(&mut self) {
        let saved = match &self.interface_baseline {
            Some(baseline) => self.settings.with_interface_of(baseline),
            None => self.settings.clone(),
        };
        let save_result = self.storage.borrow_mut().save_settings(&saved);
        let Err(error) = save_result else {
            self.settings_write_failed = false;
            return;
        };
        if self.settings_write_failed {
            return;
        }
        self.settings_write_failed = true;
        tracing::warn!(%error, "settings could not be saved; they hold for this session");
        self.open_modal(Modal::alert("common.error.storage"));
    }
}
