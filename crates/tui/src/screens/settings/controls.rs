use ratatui::crossterm::event::{KeyEvent, KeyEventKind};

use super::SettingsScreen;
use super::dependencies::is_blocked;
use super::options::{Field, Step};
use super::sound_rows;
use super::typed_value::{TypedOutcome, TypedValue};
use super::values::changed_for_facts;
use super::view::is_unavailable_field;
use crate::action::Action;
use crate::app::{Modal, Screen};
use crate::audio::ChannelSettings;
use crate::screens::{Effect, ViewCtx};
use crate::widgets::sound_row::{self, KeyOutcome};

impl SettingsScreen {
    pub(super) fn change_field(
        &mut self,
        field: Option<Field>,
        step: Step,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        let Some(field) = field else {
            return Effect::None;
        };
        if field.is_action() {
            return Effect::None;
        }
        if is_unavailable_field(field, ctx) || is_blocked(field, ctx) {
            self.refused = true;
            return Effect::None;
        }
        let settings = changed_for_facts(
            field,
            ctx.settings,
            step,
            ctx.sound_styles,
            ctx.font,
            ctx.theme.has_custom(),
        );
        if matches!(field, Field::Genre(_)) && settings == *ctx.settings {
            self.genre_refused = true;
            self.refused = true;
            return Effect::None;
        }
        if field.is_interface() {
            Effect::Preview(settings)
        } else {
            Effect::Apply(settings)
        }
    }

    pub(super) fn activate_field(&mut self, field: Option<Field>, ctx: &ViewCtx<'_>) -> Effect {
        match field {
            Some(field) if is_blocked(field, ctx) => Effect::None,
            Some(Field::ClearHistory) => Effect::Open(Modal::confirm(
                "settings.confirm.clear_history",
                Effect::ClearHistory,
            )),
            _ => self.change_field(field, Step::Next, ctx),
        }
    }

    pub(crate) fn captures_text(&self) -> bool {
        self.typed.is_some()
    }

    /// The footer button under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }

    /// Handles keyboard focus, tabs, setting changes and the typed sound-row field.
    pub fn handle(&mut self, key: &KeyEvent, action: Option<Action>, ctx: &ViewCtx<'_>) -> Effect {
        self.repair_focus(ctx);
        if key.kind != KeyEventKind::Release {
            self.genre_refused = false;
        }
        if self.typed.is_some() {
            return self.edit_typed(key, ctx);
        }
        let Some(field) = self.focused_field() else {
            return Effect::None;
        };
        if field.is_sound_row()
            && !is_unavailable_field(field, ctx)
            && !is_blocked(field, ctx)
            && let Some(current) = sound_rows::channel_settings(field, ctx.settings)
        {
            match sound_row::handle_key(key, action, current, true) {
                KeyOutcome::StartTyping(text) => {
                    self.typed = Some(TypedValue::new(field, text));
                    return Effect::None;
                }
                KeyOutcome::Changed(next) => {
                    return sound_rows::with_channel_settings(field, ctx.settings, next)
                        .map_or(Effect::None, Effect::Apply);
                }
                KeyOutcome::Consumed => return Effect::None,
                KeyOutcome::Ignored => {}
            }
        }
        match action {
            Some(Action::Back) => Effect::Goto(Screen::MainMenu),
            Some(Action::Listen) => self.listen(ctx),
            Some(Action::Left) => self.change_field(Some(field), Step::Previous, ctx),
            Some(Action::Right) => self.change_field(Some(field), Step::Next, ctx),
            Some(Action::Select) => self.activate_field(Some(field), ctx),
            Some(Action::FocusNext | Action::NextTab) => {
                self.switch_tab(self.tab.next());
                Effect::None
            }
            Some(Action::FocusPrevious | Action::PrevTab) => {
                self.switch_tab(self.tab.previous());
                Effect::None
            }
            Some(Action::Down) => {
                self.move_focus(true, ctx);
                Effect::None
            }
            Some(Action::Up) => {
                self.move_focus(false, ctx);
                Effect::None
            }
            None
            | Some(
                Action::PageUp
                | Action::PageDown
                | Action::Home
                | Action::End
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
                | Action::Search
                | Action::ToggleFavourite
                | Action::ToggleUndo
                | Action::ToggleWinnable
                | Action::CheckWinnable
                | Action::CheckAllWinnable,
            ) => Effect::None,
        }
    }

    pub(super) fn start_typing(&mut self, index: usize, ctx: &ViewCtx<'_>) -> Effect {
        let Some(field) = self.active_fields().get(index).copied() else {
            return Effect::None;
        };
        if is_blocked(field, ctx) {
            return Effect::None;
        }
        self.focus[self.tab.index()] = index;
        if !field.is_sound_row() || is_unavailable_field(field, ctx) {
            return self.activate_field(Some(field), ctx);
        }
        let Some(current) = sound_rows::channel_settings(field, ctx.settings) else {
            return Effect::None;
        };
        self.typed = Some(TypedValue::new(field, current.level.to_string()));
        Effect::None
    }

    pub(super) fn set_sound_level(&mut self, field: Field, value: u8, ctx: &ViewCtx<'_>) -> Effect {
        self.typed = None;
        let Some(current) = sound_rows::channel_settings(field, ctx.settings) else {
            return Effect::None;
        };
        let next = ChannelSettings {
            enabled: true,
            level: value.min(100),
        };
        if next == current {
            return Effect::None;
        }
        sound_rows::with_channel_settings(field, ctx.settings, next)
            .map_or(Effect::None, Effect::Apply)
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
                self.set_sound_level(field, value, ctx)
            }
        }
    }
}
