use super::list::MouseOutcome;
use super::{Effect, Focus, GameSelect};
use crate::action::Action;
use crate::app::Screen;
use crate::mouse::{contains, left_press};
use crate::screens::ViewCtx;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};

impl GameSelect {
    /// Handles a key press mapped to `action`. Esc closes the search, then goes back. While the
    /// search is open characters are typed into it; otherwise Enter starts the focused variant or
    /// folds the focused heading or presses the focused toggle, Tab moves the focus, `f` switches
    /// the favourite, `/` opens the search, `u` switches undo and Left/Right fold the group.
    pub fn handle(&mut self, key: &KeyEvent, action: Option<Action>, ctx: &ViewCtx<'_>) -> Effect {
        if action == Some(Action::Back) {
            if self.search.is_none() {
                return Effect::Goto(Screen::MainMenu);
            }
            self.close_search(ctx);
            return Effect::None;
        }
        if self.captures_text() && self.type_key(key) {
            return Effect::None;
        }
        let Some(action) = action else {
            return Effect::None;
        };
        self.dispatch(action, ctx)
    }

    fn dispatch(&mut self, action: Action, ctx: &ViewCtx<'_>) -> Effect {
        match action {
            Action::FocusNext => {
                self.focus = self.focus.step(true, self.offers_winnable());
                Effect::None
            }
            Action::FocusPrevious => {
                self.focus = self.focus.step(false, self.offers_winnable());
                Effect::None
            }
            Action::Search => {
                self.open_search();
                Effect::None
            }
            Action::ToggleUndo => Self::toggle_undo(ctx),
            Action::ToggleWinnable => {
                if self.offers_winnable() {
                    Self::toggle_winnable(ctx)
                } else {
                    Effect::None
                }
            }
            Action::ToggleFavourite => self.toggle_focused_favourite(ctx),
            Action::PageUp => {
                self.move_list(ctx, |list, rows, favs| list.page_by(true, rows, favs));
                Effect::None
            }
            Action::PageDown => {
                self.move_list(ctx, |list, rows, favs| list.page_by(false, rows, favs));
                Effect::None
            }
            Action::Home => {
                self.move_list(ctx, |list, rows, _| list.home(rows));
                Effect::None
            }
            Action::End => {
                self.move_list(ctx, |list, rows, _| list.end(rows));
                Effect::None
            }
            Action::Up => self.step_focus_vertical(false, ctx),
            Action::Down => self.step_focus_vertical(true, ctx),
            Action::Left | Action::Right => self.side_action(ctx),
            Action::Select => self.select_action(ctx),
            Action::Back
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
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
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => Effect::None,
        }
    }

    /// Handles a mouse event: the wheel scrolls the list, the scroll bar pages on track clicks
    /// and scrolls while dragging the thumb, clicks on headings fold/unfold, and clicks on
    /// variants toggle favourites or start games.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        let pressed = left_press(event);
        if pressed.is_some_and(|cell| contains(self.toggle, cell)) {
            self.focus = Focus::Undo;
            return Self::toggle_undo(ctx);
        }
        if self.offers_winnable() && pressed.is_some_and(|cell| contains(self.winnable, cell)) {
            self.focus = Focus::Winnable;
            return Self::toggle_winnable(ctx);
        }
        if pressed.is_some_and(|cell| contains(self.search_area, cell)) {
            self.open_search();
            return Effect::None;
        }
        let rows = self.rows(ctx);
        let Some(outcome) = self.list.on_mouse(event, &rows, &ctx.settings.favourites) else {
            return Effect::None;
        };
        self.focus = Focus::List;
        match outcome {
            MouseOutcome::Handled => Effect::None,
            MouseOutcome::Fold(heading) if !self.filtering() => self.toggle_fold(heading, ctx),
            MouseOutcome::Fold(_) => Effect::None,
            MouseOutcome::ToggleFavourite(variant) => self.toggle_favourite(variant, ctx),
            MouseOutcome::Start(variant) => self.start(variant, ctx),
        }
    }
}
