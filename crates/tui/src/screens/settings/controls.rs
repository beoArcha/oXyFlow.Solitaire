use ratatui::crossterm::event::{KeyEvent, KeyEventKind};

use super::SettingsScreen;
use super::dependencies::is_blocked;
use super::options::{Field, SoundField, SoundSlider, Step};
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
        if let Field::Sound(SoundField::Genre(..)) = field
            && settings == *ctx.settings
        {
            self.genre_refused = true;
            self.refused = true;
            return Effect::None;
        }
        if settings.is_interface_change(ctx.settings) {
            Effect::Preview(settings)
        } else {
            Effect::Apply(settings)
        }
    }

    pub(super) fn activate_field(&mut self, field: Option<Field>, ctx: &ViewCtx<'_>) -> Effect {
        match field {
            None => Effect::None,
            Some(field) if is_blocked(field, ctx) => Effect::None,
            Some(Field::ClearHistory) => Effect::Open(Modal::confirm(
                "settings.confirm.clear_history",
                Effect::ClearHistory,
            )),
            Some(field) => self.change_field(Some(field), Step::Next, ctx),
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
        if let Field::Sound(SoundField::Slider(slider)) = field
            && !is_unavailable_field(field, ctx)
            && !is_blocked(field, ctx)
        {
            let current = slider.channel_settings(ctx.settings);
            match sound_row::handle_key(key, action, current, true) {
                KeyOutcome::StartTyping(text) => {
                    self.typed = Some(TypedValue::new(slider, text));
                    return Effect::None;
                }
                KeyOutcome::Changed(next) => {
                    return Effect::Apply(slider.with_channel_settings(ctx.settings, next));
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
        let Field::Sound(SoundField::Slider(slider)) = field else {
            return self.activate_field(Some(field), ctx);
        };
        if is_unavailable_field(field, ctx) {
            return self.activate_field(Some(field), ctx);
        }
        let current = slider.channel_settings(ctx.settings);
        self.typed = Some(TypedValue::new(slider, current.level.to_string()));
        Effect::None
    }

    pub(super) fn set_sound_level(
        &mut self,
        slider: SoundSlider,
        value: u8,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        self.typed = None;
        let current = slider.channel_settings(ctx.settings);
        let next = ChannelSettings {
            enabled: true,
            level: value.min(100),
        };
        if next == current {
            return Effect::None;
        }
        Effect::Apply(slider.with_channel_settings(ctx.settings, next))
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
                let slider = typed.slider();
                self.set_sound_level(slider, value, ctx)
            }
        }
    }
}
