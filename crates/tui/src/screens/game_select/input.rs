use super::list::MouseOutcome;
use super::{Effect, Focus, GameSelect};
use crate::action::{GameSelectCommand, GameSelectInput, Nav};
use crate::app::Screen;
use crate::mouse::{contains, left_press};
use crate::screens::ViewCtx;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};

impl GameSelect {
    /// Handles a key press mapped to `action`. Esc closes the search, then goes back. While the
    /// search is open characters are typed into it; otherwise Enter starts the focused variant or
    /// folds the focused heading or presses the focused toggle, Tab moves the focus, `f` switches
    /// the favourite, `/` opens the search, `u` switches undo and Left/Right fold the group.
    pub fn handle(
        &mut self,
        key: &KeyEvent,
        action: Option<GameSelectInput>,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        if action == Some(GameSelectInput::Nav(Nav::Back)) {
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

    fn dispatch(&mut self, action: GameSelectInput, ctx: &ViewCtx<'_>) -> Effect {
        match action {
            GameSelectInput::Nav(nav) => match nav {
                Nav::FocusNext => {
                    self.focus = self.focus.step(true, self.offers_winnable());
                    Effect::None
                }
                Nav::FocusPrevious => {
                    self.focus = self.focus.step(false, self.offers_winnable());
                    Effect::None
                }
                Nav::PageUp => {
                    self.move_list(ctx, |list, rows, favs| list.page_by(true, rows, favs));
                    Effect::None
                }
                Nav::PageDown => {
                    self.move_list(ctx, |list, rows, favs| list.page_by(false, rows, favs));
                    Effect::None
                }
                Nav::Home => {
                    self.move_list(ctx, |list, rows, _| list.home(rows));
                    Effect::None
                }
                Nav::End => {
                    self.move_list(ctx, |list, rows, _| list.end(rows));
                    Effect::None
                }
                Nav::Up => self.step_focus_vertical(false, ctx),
                Nav::Down => self.step_focus_vertical(true, ctx),
                Nav::Left | Nav::Right => self.side_action(ctx),
                Nav::Select => self.select_action(ctx),
                Nav::Back | Nav::Quit | Nav::ForceQuit | Nav::Help | Nav::Rules => Effect::None,
            },
            GameSelectInput::Command(cmd) => match cmd {
                GameSelectCommand::Search => {
                    self.open_search();
                    Effect::None
                }
                GameSelectCommand::ToggleUndo => Self::toggle_undo(ctx),
                GameSelectCommand::ToggleWinnable => {
                    if self.offers_winnable() {
                        Self::toggle_winnable(ctx)
                    } else {
                        Effect::None
                    }
                }
                GameSelectCommand::ToggleFavourite => self.toggle_focused_favourite(ctx),
            },
        }
    }

    /// Handles a mouse event: the wheel scrolls the list, the scroll bar pages on track clicks
    /// and scrolls while dragging the thumb, clicks on headings fold/unfold, and clicks on
    /// variants toggle favourites or start games.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        let pressed = left_press(event);
        if let Some(cell) = pressed
            && let Some(answer) = self.toggle.answer_at(cell)
        {
            self.focus = Focus::Undo;
            return Self::set_undo(ctx, answer);
        }
        if pressed.is_some_and(|cell| self.toggle.label_at(cell)) {
            self.focus = Focus::Undo;
            return Self::toggle_undo(ctx);
        }
        if self.offers_winnable() {
            if let Some(cell) = pressed
                && let Some(answer) = self.winnable.answer_at(cell)
            {
                self.focus = Focus::Winnable;
                return Self::set_winnable(ctx, answer);
            }
            if pressed.is_some_and(|cell| self.winnable.label_at(cell)) {
                self.focus = Focus::Winnable;
                return Self::toggle_winnable(ctx);
            }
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
