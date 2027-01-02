//! Input events routing and handling: key presses, mouse clicks, text capture, and modal dispatch.

use std::time::Duration;

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use super::{App, Modal};
use crate::action::{Action, BoardCommand, BoardInput, MenuCommand, Nav, Screen, WorkCommand};
use crate::clock::{INTERFACE_TICK, Instant};
use crate::effect::Effect;
use crate::input::{
    Input, action_for_key_in, action_for_overlay_key, is_text_key, key_event_beside_text,
    primary_key_event, without_caps_lock,
};
use crate::mouse::left_press;
use crate::widgets::overlay;

/// Whether `input` only moves the pointer. Such inputs come in floods, so they do not ask the console
/// for its font; the next tick does.
fn moves_pointer(input: &Input) -> bool {
    matches!(
        input,
        Input::Mouse(MouseEvent {
            kind: MouseEventKind::Moved | MouseEventKind::Drag(_),
            ..
        })
    )
}

impl App {
    /// How long the event loop waits for input before its next tick: shorter than usual when a
    /// picture of the win screen has to change with the music.
    pub(crate) fn wait_for_input(&self, now: Instant) -> Duration {
        let Some(Modal::Win(dialog)) = &self.overlays.modal else {
            return INTERFACE_TICK;
        };
        let change = dialog.win.time_to_change(now);
        change.map_or(INTERFACE_TICK, |change| change.min(INTERFACE_TICK))
    }

    pub(super) fn too_small(&self) -> bool {
        self.view.too_small()
    }

    /// Takes the terminal size in; the board clock stands still while the size notice covers it.
    pub(super) fn set_area(&mut self, width: u16, height: u16) {
        if self.view.set_area(width, height) {
            self.sync_clock();
        }
    }

    /// Handles one input event. `now` drives the clock; the application never reads the time.
    pub fn handle(&mut self, input: Input, now: Instant) {
        self.now = now;
        self.events.advance(now);
        self.settle_presses(&input);
        let moves_pointer = moves_pointer(&input);
        let menu_before = self.menu_before(&input);
        let effect = match input {
            Input::Key(key) => {
                self.view.clear_mouse();
                if self.overlays.quit_asked.is_some() {
                    self.on_quit_key(key)
                } else {
                    self.on_key(key)
                }
            }
            Input::Mouse(event) => {
                self.view.set_mouse(&event);
                if self.overlays.quit_asked.is_some() {
                    self.on_quit_mouse(&event)
                } else {
                    self.on_mouse(&event)
                }
            }
            Input::Paste(text) => {
                if !self.too_small()
                    && !self.modal_takes_keys()
                    && self.overlays.quit_asked.is_none()
                {
                    self.screens.active_mut(self.screen).handle_paste(&text);
                }
                Effect::None
            }
            Input::Resize(width, height) => {
                self.after_resize(width, height);
                Effect::None
            }
            Input::Tick => {
                self.screens.active_mut(self.screen).on_tick(now);
                self.services.audio.tick(now);
                let audio_status = self.services.audio.status();
                if let Some(Modal::Win(dialog)) = &mut self.overlays.modal {
                    dialog.win.tick(now, &mut dialog.focus);
                    dialog.win.set_audio_status(audio_status, &mut dialog.focus);
                }
                Effect::None
            }
        };
        let acted = !effect.is_silent();
        if !matches!(effect, Effect::None) {
            self.apply(effect);
        }
        if let Some(before) = menu_before {
            self.play_menu_cue(&before, acted);
        }
        self.after_input();
        if !moves_pointer && !self.quit {
            self.follow_cell_size();
        }
    }

    /// What follows every input once its effect is applied: the auto-finish, the save or the end of
    /// a won game, the solver, the sample, the sound cues and the events. A move played by its code
    /// runs it too, so it ends exactly as a move of the hand.
    pub(super) fn after_input(&mut self) {
        let finish = self.advance_finish();
        if !matches!(finish, Effect::None) {
            self.apply(finish);
        }
        self.sync_board();
        self.apply_work_stop_requests();
        self.attend_solver();
        self.settle_sample();
        self.settle_player();
        self.play_board_cues();
        self.dispatch_events();
        self.show_next_alert();
        self.attend_seasons();
    }

    fn after_resize(&mut self, width: u16, height: u16) {
        self.request_redraw_all();
        self.set_area(width, height);
        self.screens.board.resize(width, height);
        let area = Rect::new(0, 0, width, height);
        let ctx = self.view.ctx(
            &self.settings,
            &self.services,
            &self.saves,
            &self.events,
            self.now,
        );
        let chrome = self.screens.board.chrome_at(area, &ctx);
        let (panel_shown, refresh_guide) = match &self.overlays.modal {
            Some(Modal::Guide(_)) => (chrome.guide.is_some(), chrome.guide.is_none()),
            Some(Modal::Moves(_)) => (chrome.moves.is_some(), false),
            Some(
                Modal::Help(_)
                | Modal::Quick(_)
                | Modal::Player(_)
                | Modal::Win(_)
                | Modal::Text(_),
            )
            | None => (false, false),
        };
        if panel_shown {
            self.close_modal();
            return;
        }
        if refresh_guide {
            let size = self.settings.interface_size;
            let content = self.screens.board.guide_content(&ctx);
            let total = overlay::guide_window::line_count(content.as_ref(), area, &ctx);
            let view = overlay::guide_window::text_rows_in(area, size);
            if let Some(Modal::Guide(state)) = &mut self.overlays.modal {
                state.refresh(total, view);
            }
        }
        let docked = self.dock_split().map(|(rect, _)| rect);
        if let Some(Modal::Help(help)) = &mut self.overlays.modal {
            help.reanchor(area, self.settings.interface_size, docked);
        }
        if let Some(Modal::Player(player)) = &mut self.overlays.modal {
            player.reveal(area);
        }
    }

    pub(super) fn play_board_cues(&mut self) {
        for cue in self.screens.board.take_cues() {
            self.services.audio.play(cue);
        }
    }

    fn on_key(&mut self, key: KeyEvent) -> Effect {
        if key.kind == KeyEventKind::Release {
            return Effect::None;
        }
        if let Some(step) = super::font_step_for_key(&key)
            && self.services.full_screen.font.step(step)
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
        self.active().scope()
    }

    /// Runs one key press, or one footer click carrying the action's primary key (or `Null` if
    /// keyless): the same path for both, so every button does what its key does.
    pub(super) fn run(&mut self, key: KeyEvent, action: Option<Action>) -> Effect {
        if action == Some(Action::Nav(Nav::ForceQuit)) {
            return self.force_quit();
        }
        self.screens.board.interrupt_finish();
        if self.too_small() {
            return if action == Some(Action::Nav(Nav::Quit)) {
                self.ask_to_quit()
            } else {
                Effect::None
            };
        }
        if action == Some(Action::Work(WorkCommand::Stop)) {
            self.stop_work_from_key();
            return Effect::None;
        }
        if action == Some(Action::Nav(Nav::Quit)) && self.covers_text_fields() {
            return self.ask_to_quit();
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
        let ctx = self.view.ctx(
            &self.settings,
            &self.services,
            &self.saves,
            &self.events,
            self.now,
        );
        self.screens
            .active_mut(self.screen)
            .handle(&key, action, &ctx)
    }

    fn global_action(&mut self, action: Action) -> Option<Effect> {
        match action {
            Action::Nav(nav) => match nav {
                Nav::Help => Some(Effect::Open(crate::dialog::DialogRequest::Help)),
                Nav::Rules => Some(Effect::HowToPlay),
                Nav::Quit => Some(self.ask_to_quit()),
                Nav::Up
                | Nav::Down
                | Nav::Left
                | Nav::Right
                | Nav::FocusNext
                | Nav::FocusPrevious
                | Nav::Select
                | Nav::Back
                | Nav::PageUp
                | Nav::PageDown
                | Nav::Home
                | Nav::End
                | Nav::ForceQuit => None,
            },
            Action::Menu(MenuCommand::AcceptSeason) => self
                .season_asked()
                .map(|due| Effect::AnswerSeason { due, agreed: true }),
            Action::Dock(_)
            | Action::Board(_)
            | Action::GameSelect(_)
            | Action::Settings(_)
            | Action::Stats(_)
            | Action::Work(_) => None,
        }
    }

    /// Whether a window or a running search has the keys. Neither has a text field, so `q` asks to
    /// quit there, also when a text field waits on the screen below.
    fn covers_text_fields(&self) -> bool {
        self.solver.search.is_some() || self.modal_takes_keys()
    }

    /// Opens the quit question over the screen and any window, unless the open window already asks
    /// the same.
    fn ask_to_quit(&mut self) -> Effect {
        if !self.asks_to_quit() {
            self.overlays.quit_asked = Some(super::quit::NO);
            self.sync_clock();
        }
        Effect::None
    }

    /// Ctrl+C asks before it quits: the question opens over every screen and window, and the next
    /// Ctrl+C in it quits. It is a layer of its own, so the screen, the open window and the board
    /// stay exactly as they were; beneath the size notice the notice itself draws the question.
    fn force_quit(&mut self) -> Effect {
        if self.asks_to_quit() || self.overlays.quit_asked.is_some() {
            return Effect::Quit;
        }
        self.ask_to_quit()
    }

    /// Whether the player sees a dialog that asks whether to quit; the size notice hides it.
    fn asks_to_quit(&self) -> bool {
        self.overlays.asks_to_quit(self.too_small())
    }

    /// The footer button under `cell`: the modal's, or the active screen's when no modal takes the
    /// keys. The key line of a docked window answers beside a board that has the keys, too.
    fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        let on_modal = self
            .overlays
            .modal
            .as_ref()
            .and_then(|_| self.overlays.modal_footer.action_at(cell));
        if on_modal.is_some() || self.modal_takes_keys() {
            return on_modal;
        }
        self.active().footer_action_at(cell)
    }

    /// Whether the active screen is typing into a text field.
    pub(super) fn captures_text(&self) -> bool {
        self.active().captures_text()
    }

    /// Whether `key` is typed text for the active screen, so that it is not a global shortcut.
    pub(super) fn types_text(&self, key: &KeyEvent) -> bool {
        self.captures_text() && is_text_key(key)
    }

    pub(super) fn on_modal_mouse(&mut self, event: &MouseEvent) -> Effect {
        let area = self.screen_rect();
        let scope = self.input_scope();
        let outcome = self.overlays.modal.as_mut().and_then(|modal| {
            let outcome =
                overlay::handle_mouse_for(modal, area, event, self.settings.interface_size);
            if let Modal::Help(help) = modal {
                help.set_scope(scope);
            }
            outcome
        });
        self.sync_quick();
        self.finish_modal(outcome)
    }

    pub(super) fn finish_modal(&mut self, outcome: Option<Effect>) -> Effect {
        match outcome {
            Some(effect @ Effect::Board(action))
                if matches!(self.overlays.modal, Some(Modal::Moves(_)))
                    && action != BoardInput::Command(BoardCommand::Guide) =>
            {
                effect
            }
            Some(effect @ Effect::Board(BoardInput::Command(BoardCommand::Winnable)))
                if matches!(self.overlays.modal, Some(Modal::Quick(_))) =>
            {
                effect
            }
            Some(effect) => {
                self.close_modal();
                effect
            }
            None => Effect::None,
        }
    }

    pub(super) fn screen_rect(&self) -> Rect {
        self.view.screen_rect()
    }

    /// While a search runs without its progress dialog, the search owns the keys and the mouse:
    /// Esc cancels it and every other input waits instead of reaching the game below.
    fn search_route(&mut self, action: Option<Action>) -> Option<Effect> {
        if self.solver.search.is_none() || self.overlays.modal.is_some() {
            return None;
        }
        if action == Some(Action::Nav(Nav::Back)) {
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
            self.screens.board.interrupt_finish();
        }
        if let Some(effect) = self.dock_mouse(event) {
            return effect;
        }
        let ctx = self.view.ctx(
            &self.settings,
            &self.services,
            &self.saves,
            &self.events,
            self.now,
        );
        self.screens
            .active_mut(self.screen)
            .handle_mouse(event, &ctx)
    }

    pub(super) fn on_footer_click(&mut self, action: Action) -> Effect {
        let typing = self.captures_text() && !self.modal_takes_keys();
        let beside_text = typing.then(|| key_event_beside_text(action)).flatten();
        let press = beside_text.or_else(|| primary_key_event(action));
        self.dispatch_footer_action(action, press)
    }

    pub(super) fn dispatch_footer_action(
        &mut self,
        action: Action,
        primary: Option<KeyEvent>,
    ) -> Effect {
        let key = primary.unwrap_or_else(|| KeyEvent::new(KeyCode::Null, KeyModifiers::NONE));
        self.run(key, Some(action))
    }
}
