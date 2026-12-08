//! Input events routing and handling: key presses, mouse clicks, text capture, and modal dispatch.

use std::time::Instant;

use ratatui::crossterm::event::{KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::menu_cues::acts;
use super::quit::QUIT_PROMPT;
use super::{App, Modal, Screen};
use crate::action::Action;
use crate::input::{
    Input, action_for_key_in, action_for_overlay_key, is_text_key, primary_key_event,
    without_caps_lock,
};
use crate::mouse::left_press;
use crate::screens::{Effect, ViewCtx};
use crate::widgets::overlay;
use crate::widgets::too_small::is_too_small;

/// The cell a button is drawn hovered at: only a mouse move or drag sets it. A click, a wheel turn
/// and every key clear it, so a button is never left highlighted after it was used; the next move
/// brings the hover back (O-93).
fn hover_cell(event: &MouseEvent) -> Option<(u16, u16)> {
    matches!(event.kind, MouseEventKind::Moved | MouseEventKind::Drag(_))
        .then_some((event.column, event.row))
}

impl App {
    pub(super) fn too_small(&self) -> bool {
        self.area
            .is_some_and(|(width, height)| is_too_small(Rect::new(0, 0, width, height)))
    }

    /// Handles one input event. `now` drives the clock; the application never reads the time.
    pub fn handle(&mut self, input: Input, now: Instant) {
        self.now = now;
        self.notices.advance(now);
        let menu_before = self.menu_before(&input);
        let effect = match input {
            Input::Key(key) => {
                self.pointer = None;
                if self.quit_asked.is_some() {
                    self.on_quit_key(key)
                } else {
                    self.on_key(key)
                }
            }
            Input::Mouse(event) => {
                self.pointer = hover_cell(&event);
                if self.quit_asked.is_some() {
                    self.on_quit_mouse(&event)
                } else {
                    self.on_mouse(&event)
                }
            }
            Input::Resize(width, height) => {
                self.area = Some((width, height));
                self.board.resize(width, height);
                Effect::None
            }
            Input::Tick => {
                self.audio.tick(now);
                let audio_status = self.audio.status();
                if let Some(Modal::Win { focus, win, .. }) = &mut self.modal {
                    win.tick(now, focus);
                    win.set_audio_status(audio_status, focus);
                }
                Effect::None
            }
        };
        let acted = acts(&effect);
        self.apply(effect);
        if let Some(before) = menu_before {
            self.play_menu_cue(&before, acted);
        }
        let effect = self.advance_finish();
        self.apply(effect);
        self.attend_solver();
        self.settle_sample();
        self.play_board_cues();
        self.dispatch_events();
    }

    pub(super) fn play_board_cues(&mut self) {
        for cue in self.board.take_cues() {
            self.audio.play(cue);
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> Effect {
        if key.kind == KeyEventKind::Release {
            return Effect::None;
        }
        if let Some(step) = super::font_step_for_key(&key)
            && self.full_screen.font.step(step)
        {
            return Effect::None;
        }
        let key = if self.edits_text(&key) {
            key
        } else {
            without_caps_lock(key)
        };
        let scope = self.input_scope();
        let action = if self.modal_takes_keys() {
            action_for_overlay_key(&key, scope)
        } else {
            action_for_key_in(&key, scope)
        };
        self.run(key, action)
    }

    /// Which screen's key table applies right now.
    pub(super) fn input_scope(&self) -> Screen {
        match self.screen {
            Screen::MainMenu => self.menu.scope(),
            Screen::GameSelect => Screen::GameSelect,
            Screen::Board => Screen::Board,
            Screen::Settings => Screen::Settings,
            Screen::Stats => Screen::Stats,
        }
    }

    /// Runs one key press, or one footer click (which sends the primary key of its action): the
    /// same path for both, so a button does exactly what its key does.
    pub(super) fn run(&mut self, key: KeyEvent, action: Option<Action>) -> Effect {
        if action == Some(Action::ForceQuit) {
            return self.force_quit();
        }
        self.board.interrupt_finish();
        if self.too_small() {
            return if action == Some(Action::Quit) {
                Effect::Quit
            } else {
                Effect::None
            };
        }
        if let Some(effect) = self.search_route(action) {
            return effect;
        }
        if let Some(effect) = self.dock_route(&key, action) {
            return effect;
        }
        if !self.types_text(&key)
            && let Some(action) = action
            && let Some(effect) = self.global_action(action)
        {
            return effect;
        }
        let ctx = view_ctx!(self);
        match self.screen {
            Screen::MainMenu => self.menu.handle(&key, action, &ctx),
            Screen::GameSelect => self.select.handle(&key, action, &ctx),
            Screen::Board => self.board.handle(&key, action, &ctx),
            Screen::Settings => self.settings_screen.handle(&key, action, &ctx),
            Screen::Stats => self.stats.handle(&key, action),
        }
    }

    fn global_action(&mut self, action: Action) -> Option<Effect> {
        match action {
            Action::Help => Some(Effect::Open(Modal::help_for(self.input_scope()))),
            Action::Rules => Some(Effect::HowToPlay),
            Action::Quit => Some(self.ask_to_quit()),
            Action::Up
            | Action::Down
            | Action::Left
            | Action::Right
            | Action::FocusNext
            | Action::FocusPrevious
            | Action::Select
            | Action::Back
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::ForceQuit
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::RunMore
            | Action::RunLess
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::CopySeed
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => None,
        }
    }

    fn ask_to_quit(&mut self) -> Effect {
        if self.too_small() {
            return Effect::Quit;
        }
        self.quit_asked = Some(super::quit::NO);
        self.sync_clock();
        Effect::None
    }

    /// Ctrl+C asks before it quits: the question opens over every screen and window, and the next
    /// Ctrl+C in it quits. It is a layer of its own, so the screen, the open window and the board
    /// stay exactly as they were; beneath the size notice there is no room for a dialog, so there
    /// Ctrl+C quits at once.
    fn force_quit(&mut self) -> Effect {
        if self.too_small() || self.asks_to_quit() || self.quit_asked.is_some() {
            return Effect::Quit;
        }
        self.quit_asked = Some(super::quit::NO);
        self.sync_clock();
        Effect::None
    }

    /// Whether the open dialog is the question whether to quit.
    fn asks_to_quit(&self) -> bool {
        matches!(
            &self.modal,
            Some(Modal::Confirm { prompt, .. }) if *prompt == QUIT_PROMPT
        )
    }

    /// The footer button under `cell` on the active screen, if any; no modal may be open.
    fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        if self.modal.is_some() && self.modal_takes_keys() {
            return self.modal_footer.action_at(cell);
        }
        match self.screen {
            Screen::MainMenu => self.menu.footer_action_at(cell),
            Screen::GameSelect => self.select.footer_action_at(cell),
            Screen::Board => self.board.footer_action_at(cell),
            Screen::Settings => self.settings_screen.footer_action_at(cell),
            Screen::Stats => self.stats.footer_action_at(cell),
        }
    }

    /// Whether the active screen is typing into a text field.
    pub(super) fn captures_text(&self) -> bool {
        match self.screen {
            Screen::MainMenu => self.menu.captures_text(),
            Screen::GameSelect => self.select.captures_text(),
            Screen::Settings => self.settings_screen.captures_text(),
            Screen::Board | Screen::Stats => false,
        }
    }

    /// Whether `key` is typed text for the active screen, so that it is not a global shortcut.
    pub(super) fn types_text(&self, key: &KeyEvent) -> bool {
        self.captures_text() && is_text_key(key)
    }

    pub(super) fn on_modal_mouse(&mut self, event: &MouseEvent) -> Effect {
        let area = self.screen_rect();
        let waste_key = self.settings.effective_waste_key();
        let scope = self.input_scope();
        let outcome = self.modal.as_mut().and_then(|modal| {
            let outcome = overlay::handle_mouse_with_options(
                modal,
                area,
                &self.board,
                self.settings.game_options,
                self.now,
                event,
                self.settings.interface_size,
            );
            modal.set_scope(scope);
            modal.set_waste_key(waste_key);
            outcome
        });
        self.sync_quick();
        self.finish_modal(outcome)
    }

    pub(super) fn finish_modal(&mut self, outcome: Option<Effect>) -> Effect {
        match outcome {
            Some(effect) => {
                self.close_modal();
                effect
            }
            None => Effect::None,
        }
    }

    pub(super) fn screen_rect(&self) -> Rect {
        self.area.map_or(Rect::default(), |(width, height)| {
            Rect::new(0, 0, width, height)
        })
    }

    /// While a search runs without its progress dialog, the search owns the keys and the mouse:
    /// Esc cancels it and every other input waits instead of reaching the game below (P8-55).
    fn search_route(&mut self, action: Option<Action>) -> Option<Effect> {
        if self.search.is_none() || self.modal.is_some() {
            return None;
        }
        if action == Some(Action::Back) {
            self.cancel_search();
        }
        Some(Effect::None)
    }

    fn on_mouse(&mut self, event: &MouseEvent) -> Effect {
        if self.too_small() {
            return Effect::None;
        }
        if self.search_route(None).is_some() {
            return Effect::None;
        }
        if let Some(action) = left_press(event).and_then(|cell| self.footer_action_at(cell)) {
            return self.on_footer_click(action);
        }
        if matches!(event.kind, MouseEventKind::Down(_)) {
            self.board.interrupt_finish();
        }
        if let Some(effect) = self.dock_mouse(event) {
            return effect;
        }
        let ctx = view_ctx!(self);
        match self.screen {
            Screen::MainMenu => self.menu.handle_mouse(event, &ctx),
            Screen::GameSelect => self.select.handle_mouse(event, &ctx),
            Screen::Board => self.board.handle_mouse(event, &ctx),
            Screen::Settings => self.settings_screen.handle_mouse(event, &ctx),
            Screen::Stats => self.stats.handle_mouse(event),
        }
    }

    fn on_footer_click(&mut self, action: Action) -> Effect {
        match primary_key_event(action) {
            Some(key) => self.run(key, Some(action)),
            None => Effect::None,
        }
    }
}
