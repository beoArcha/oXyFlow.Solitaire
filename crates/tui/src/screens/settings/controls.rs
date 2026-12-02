use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::options::Step;
use super::sound_rows;
use super::typed_value::{TypedOutcome, TypedValue};
use super::view::is_unavailable_field;
use super::{SettingsScreen, activate_field, change_field};
use crate::action::Action;
use crate::app::Screen;
use crate::screens::{Effect, ViewCtx};
use crate::widgets::slider;

impl SettingsScreen {
    pub(crate) fn captures_text(&self) -> bool {
        self.typed.is_some()
    }

    /// The footer button under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }

    /// Handles keyboard focus, tabs, setting changes and the typed slider field.
    pub fn handle(&mut self, key: &KeyEvent, action: Option<Action>, ctx: &ViewCtx<'_>) -> Effect {
        if self.typed.is_some() {
            return self.edit_typed(key, ctx);
        }
        let Some(field) = self.focused_field() else {
            return Effect::None;
        };
        if field.is_slider() && !is_unavailable_field(field, ctx) {
            if action == Some(Action::Select) {
                return self.start_typing(self.focus_index(), ctx);
            }
            if let KeyCode::Char(c) = key.code
                && c.is_ascii_digit()
            {
                self.typed = Some(TypedValue::new(field, c.to_string()));
                return Effect::None;
            }
            if matches!(key.code, KeyCode::Home | KeyCode::End)
                && let Some(current) = sound_rows::level(field, ctx.settings)
                && let Some(value) = slider::key_value(key, current)
            {
                return self.set_slider_value(field, value, ctx);
            }
        }
        match action {
            Some(Action::Back) => Effect::Goto(Screen::MainMenu),
            Some(Action::Left) => change_field(Some(field), Step::Previous, ctx),
            Some(Action::Right) => change_field(Some(field), Step::Next, ctx),
            Some(Action::Select) => activate_field(Some(field), ctx),
            Some(Action::FocusNext) | Some(Action::ZoomIn) => {
                self.switch_tab(self.tab.next());
                Effect::None
            }
            Some(Action::FocusPrevious) | Some(Action::ZoomOut) => {
                self.switch_tab(self.tab.previous());
                Effect::None
            }
            Some(Action::Down) => {
                self.move_focus(true);
                Effect::None
            }
            Some(Action::Up) => {
                self.move_focus(false);
                Effect::None
            }
            _ => Effect::None,
        }
    }

    pub(super) fn start_typing(&mut self, index: usize, ctx: &ViewCtx<'_>) -> Effect {
        self.focus[self.tab.index()] = index;
        let Some(field) = self.active_fields().get(index).copied() else {
            return Effect::None;
        };
        if !field.is_slider() || is_unavailable_field(field, ctx) {
            return activate_field(Some(field), ctx);
        }
        let Some(value) = sound_rows::level(field, ctx.settings) else {
            return Effect::None;
        };
        self.typed = Some(TypedValue::new(field, value.to_string()));
        Effect::None
    }

    pub(super) fn set_slider_value(
        &mut self,
        field: super::options::Field,
        value: u8,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        self.typed = None;
        sound_rows::with_level(field, ctx.settings, value).map_or(Effect::None, Effect::Apply)
    }

    fn edit_typed(&mut self, key: &KeyEvent, ctx: &ViewCtx<'_>) -> Effect {
        let Some(typed) = self.typed.as_mut() else {
            return Effect::None;
        };
        match typed.handle(key) {
            TypedOutcome::Stay => Effect::None,
            TypedOutcome::Cancel => {
                self.typed = None;
                Effect::None
            }
            TypedOutcome::Apply(value) => {
                let field = typed.field();
                self.set_slider_value(field, value, ctx)
            }
        }
    }
}
