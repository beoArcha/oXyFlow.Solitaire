//! The docked help window in the application: where it sits, which of the window and the board
//! has the keys, and whether the board clock runs. The layout and the keys themselves are in
//! `widgets::overlay`; this file only asks them and applies the answers.

use ratatui::crossterm::event::{KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::{App, Modal};
use crate::action::{Action, DockCommand, Nav, Screen};
use crate::effect::Effect;
use crate::input::Input;
use crate::mouse::{self, left_press};
use crate::settings::DockSide;
use crate::widgets::overlay;

impl App {
    /// The docked window's rectangle and the screen beside it, when the open modal is a help
    /// window that docks at the current size.
    pub(super) fn dock_split(&self) -> Option<(Rect, Rect)> {
        self.overlays.dock_split(
            self.screen_rect(),
            self.settings.help_dock,
            self.settings.interface_size,
        )
    }

    /// Whether the open modal takes the keys: a centred modal always does, a docked one only
    /// while it has the focus. The board takes them otherwise.
    pub(super) fn modal_takes_keys(&self) -> bool {
        self.overlays.modal_takes_keys(
            self.screen_rect(),
            self.settings.help_dock,
            self.settings.interface_size,
        )
    }

    /// Gives the keys to the docked window (`true`) or back to the board, and keeps the clock in
    /// step: it stops while a modal takes the keys and runs while the board does.
    pub(super) fn focus_dock(&mut self, focused: bool) {
        self.overlays.dock.focused = focused;
        self.sync_clock();
    }

    /// Runs the board clock while the player can play: the board is shown and has the keys, no quit
    /// question is open and the size notice does not cover it. Stops it otherwise.
    pub(super) fn sync_clock(&mut self) {
        let playable = self.screen == Screen::Board
            && !self.modal_takes_keys()
            && self.overlays.quit_asked.is_none()
            && !self.too_small();
        if playable {
            self.screens.board.resume_clock(self.now);
        } else {
            self.screens.board.pause_clock(self.now);
        }
    }

    /// Lets a press held by the docked window or by the board go unless `input` continues or ends
    /// it: its release may never come, as when a dialog opens over it or the pointer leaves the
    /// terminal.
    pub(super) fn settle_presses(&mut self, input: &Input) {
        let goes_on = match input {
            Input::Tick => true,
            Input::Mouse(event) => matches!(
                event.kind,
                MouseEventKind::Drag(MouseButton::Left) | MouseEventKind::Up(MouseButton::Left)
            ),
            Input::Key(key) => key.kind == KeyEventKind::Release,
            Input::Paste(_) | Input::Resize(..) => false,
        };
        if !goes_on {
            self.overlays.dock.holds_press = false;
            self.screens.board.forget_drag();
        }
    }

    /// Moves the help window to the next side (centre, right, left) and remembers the choice.
    pub(super) fn cycle_dock(&mut self) {
        self.settings.help_dock = self.settings.help_dock.next();
        self.overlays.dock.tells_why = false;
        let docked = self.dock_split().map(|(rect, _)| rect);
        let area = self.screen_rect();
        if let Some(Modal::Help(help)) = &mut self.overlays.modal {
            help.reanchor(area, self.settings.interface_size, docked);
        }
        self.sync_clock();
        self.persist_settings();
    }

    /// Routes a key while a modal is open: `Some(effect)` when the dock controls or the modal take
    /// it, `None` when the board does (a docked window without the focus). From the board, `?`
    /// closes a docked window, and so does Esc when no card is picked up.
    pub(super) fn dock_route(&mut self, key: &KeyEvent, action: Option<Action>) -> Option<Effect> {
        self.overlays.modal.as_ref()?;
        if let Some(effect) = self.dock_key(action) {
            return Some(effect);
        }
        if self.modal_takes_keys() {
            return Some(self.on_modal_key(key, action));
        }
        let leaves = action == Some(Action::Nav(Nav::Help))
            || (action == Some(Action::Nav(Nav::Back)) && !self.screens.board.carrying());
        if leaves {
            self.close_modal();
            return Some(Effect::None);
        }
        None
    }

    /// The keys that work whenever a help window is open: `d` cycles its side and F6 moves the
    /// focus between the board and a docked window. `None` leaves the key to the rest.
    pub(super) fn dock_key(&mut self, action: Option<Action>) -> Option<Effect> {
        let dockable = self
            .overlays
            .modal
            .as_ref()
            .is_some_and(overlay::dock::dock_view::is_dockable);
        match action? {
            Action::Dock(DockCommand::Toggle) if dockable => {
                self.cycle_dock();
                Some(Effect::None)
            }
            Action::Dock(DockCommand::Focus) if self.dock_split().is_some() => {
                let focused = !self.overlays.dock.focused;
                self.focus_dock(focused);
                Some(Effect::None)
            }
            Action::Dock(DockCommand::Toggle | DockCommand::Focus)
            | Action::Nav(_)
            | Action::Board(_)
            | Action::GameSelect(_)
            | Action::Menu(_)
            | Action::Settings(_)
            | Action::Stats(_)
            | Action::Work(_) => None,
        }
    }

    /// Whether the screen is wide enough to dock the help window.
    fn dock_fits(&self) -> bool {
        overlay::dock::width_in_for(self.screen_rect(), self.settings.interface_size).is_some()
    }

    /// A click on the placement button: the next side, or only the reason why there is none.
    fn press_dock_button(&mut self) {
        if self.dock_fits() {
            self.cycle_dock();
        } else {
            self.overlays.dock.tells_why = true;
        }
    }

    /// The placement button of the open help window, docked or centred.
    pub(super) fn dock_button_rect(&self) -> Option<Rect> {
        let modal = self.overlays.modal.as_ref()?;
        let (frame, side) = match self.dock_split() {
            Some((rect, _)) => (Some(rect), self.settings.help_dock),
            None => (
                overlay::dock::dock_view::centred_frame_for(
                    modal,
                    self.screen_rect(),
                    self.settings.interface_size,
                ),
                DockSide::Centre,
            ),
        };
        frame.map(|frame| overlay::dock::button_target(frame, side, self.dock_fits()))
    }

    /// Handles a mouse event of the docked window at `rect`: a click gives it the keys.
    pub(super) fn on_docked_mouse(&mut self, event: &MouseEvent, rect: Rect) -> Effect {
        if left_press(event).is_some() && !self.overlays.dock.focused {
            self.focus_dock(true);
        }
        let scope = self.input_scope();
        let outcome = match self.overlays.modal.as_mut() {
            Some(Modal::Help(help)) => {
                help.set_scope(scope);
                overlay::dock::handle_mouse(help, rect, event)
            }
            Some(
                Modal::Guide(_)
                | Modal::Moves(_)
                | Modal::Quick(_)
                | Modal::Player(_)
                | Modal::Win(_)
                | Modal::Text(_),
            )
            | None => None,
        };
        self.sync_quick();
        self.finish_modal(outcome)
    }

    /// Whether the window docked at `rect` takes the event: it takes the events over it, but a drag
    /// or a release of the left button only when the press was its own.
    fn dock_takes(&mut self, event: &MouseEvent, rect: Rect) -> bool {
        let is_over = mouse::contains(rect, (event.column, event.row));
        match event.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.overlays.dock.holds_press = is_over;
                is_over
            }
            MouseEventKind::Drag(MouseButton::Left) => self.overlays.dock.holds_press,
            MouseEventKind::Up(MouseButton::Left) => {
                std::mem::take(&mut self.overlays.dock.holds_press)
            }
            _ => is_over,
        }
    }

    /// Routes a mouse event while a modal is open. `Some(effect)` when the modal takes it: a
    /// centred modal takes every event, a docked help window those of [`Self::dock_takes`]. `None`
    /// lets the event through to the board, which stays under a docked window without the focus.
    pub(super) fn dock_mouse(&mut self, event: &MouseEvent) -> Option<Effect> {
        self.overlays.modal.as_ref()?;
        let on_button = |cell| {
            self.dock_button_rect()
                .is_some_and(|rect| mouse::contains(rect, cell))
        };
        if left_press(event).is_some_and(on_button) {
            self.press_dock_button();
            return Some(Effect::None);
        }
        let Some((rect, _)) = self.dock_split() else {
            return Some(self.on_modal_mouse(event));
        };
        if self.dock_takes(event, rect) {
            return Some(self.on_docked_mouse(event, rect));
        }
        if left_press(event).is_some() && self.overlays.dock.focused {
            self.focus_dock(false);
        }
        None
    }

    /// Handles a key while a modal takes the keys: a docked window gets the keys of its own
    /// handler, a centred modal those of the overlay.
    pub(super) fn on_modal_key(&mut self, key: &KeyEvent, action: Option<Action>) -> Effect {
        let docked = self.dock_split().map(|(rect, _)| rect);
        let area = self.screen_rect();
        let scope = self.input_scope();
        let outcome = match (self.overlays.modal.as_mut(), docked) {
            (Some(Modal::Help(help)), Some(rect)) => {
                help.set_scope(scope);
                overlay::dock::handle_key(help, rect, key, action.and_then(Action::nav))
            }
            (Some(modal), None) => {
                let outcome = overlay::handle_for_size(
                    modal,
                    key,
                    action,
                    area,
                    self.settings.interface_size,
                );
                if let Modal::Help(help) = modal {
                    help.set_scope(scope);
                }
                outcome
            }
            (
                Some(
                    Modal::Guide(_)
                    | Modal::Moves(_)
                    | Modal::Quick(_)
                    | Modal::Player(_)
                    | Modal::Win(_)
                    | Modal::Text(_),
                ),
                Some(_),
            )
            | (None, Some(_) | None) => None,
        };
        self.sync_quick();
        self.finish_modal(outcome)
    }
}
