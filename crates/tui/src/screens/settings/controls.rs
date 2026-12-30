use ratatui::crossterm::event::{KeyEvent, KeyEventKind};

use super::SettingsScreen;
use super::dependencies::is_blocked;
use super::list::{next_section_focus, previous_section_focus};
use super::options::{Field, SeasonField, SoundField, SoundSlider, Step};
use super::reset::{is_changed, reset_field};
use super::season_rows::switched;
use super::sound_rows::MAX_LEVEL;
use super::tabs::Tab;
use super::typed_value::{TypedOutcome, TypedValue};
use super::values::changed_for_facts;
use super::view::is_unavailable_field;
use crate::action::{Action, Nav, Screen, SettingsCommand, SettingsInput};
use crate::audio::ChannelSettings;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::view::ViewCtx;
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
        Effect::Apply(settings)
    }

    pub(super) fn reset_row(&mut self, field: Field, ctx: &ViewCtx<'_>) -> Effect {
        if field.is_action() || is_unavailable_field(field, ctx) || is_blocked(field, ctx) {
            return Effect::None;
        }
        if !is_changed(field, ctx.settings, ctx.caps) {
            return Effect::None;
        }
        let next = reset_field(field, ctx.settings, ctx.caps);
        if next == *ctx.settings {
            if let Field::Sound(SoundField::Genre(..)) = field {
                self.genre_refused = true;
                self.refused = true;
            }
            return Effect::None;
        }
        Effect::Apply(next)
    }

    pub(super) fn activate_field(&mut self, field: Option<Field>, ctx: &ViewCtx<'_>) -> Effect {
        match field {
            None => Effect::None,
            Some(field) if is_blocked(field, ctx) => Effect::None,
            Some(Field::ResetAll) => Effect::Open(DialogRequest::confirm(
                "settings.confirm.reset_all",
                Effect::ResetSettings,
            )),
            Some(Field::ClearHistory) => Effect::Open(DialogRequest::confirm(
                "settings.confirm.clear_history",
                Effect::ClearHistory,
            )),
            Some(Field::Season(SeasonField::One(season))) => {
                Effect::Apply(switched(season, ctx.settings))
            }
            Some(Field::Sound(SoundField::Player)) => Effect::Open(DialogRequest::Player),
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
    pub fn handle(
        &mut self,
        key: &KeyEvent,
        action: Option<SettingsInput>,
        ctx: &ViewCtx<'_>,
    ) -> Effect {
        self.ensure_rules_lines(ctx);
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
        let nav = match action {
            Some(SettingsInput::Nav(nav)) => Some(nav),
            Some(SettingsInput::Command(_)) | None => None,
        };
        if let Field::Sound(SoundField::Slider(slider)) = field
            && !is_unavailable_field(field, ctx)
            && !is_blocked(field, ctx)
        {
            let current = slider.channel_settings(ctx.settings);
            match sound_row::handle_key_with_ends(key, nav, current, true, false) {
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
            Some(SettingsInput::Nav(nav)) => match nav {
                Nav::Back => Effect::Goto(Screen::MainMenu),
                Nav::Left => self.change_field(Some(field), Step::Previous, ctx),
                Nav::Right => self.change_field(Some(field), Step::Next, ctx),
                Nav::Select => self.activate_field(Some(field), ctx),
                Nav::FocusNext => {
                    self.switch_tab(self.tab.next());
                    Effect::None
                }
                Nav::FocusPrevious => {
                    self.switch_tab(self.tab.previous());
                    Effect::None
                }
                Nav::Down => {
                    self.move_focus(true, ctx);
                    Effect::None
                }
                Nav::Up => {
                    self.move_focus(false, ctx);
                    Effect::None
                }
                Nav::Home => {
                    self.focus_edge(true, ctx);
                    Effect::None
                }
                Nav::End => {
                    self.focus_edge(false, ctx);
                    Effect::None
                }
                Nav::PageUp => {
                    self.focus_section(false, ctx);
                    Effect::None
                }
                Nav::PageDown => {
                    self.focus_section(true, ctx);
                    Effect::None
                }
                Nav::Quit | Nav::ForceQuit | Nav::Help | Nav::Rules => Effect::None,
            },
            Some(SettingsInput::Command(cmd)) => match cmd {
                SettingsCommand::Listen => self.listen(ctx),
                SettingsCommand::Timbre => {
                    if self.tab == Tab::Sound {
                        self.change_field(Some(Field::Sound(SoundField::Style)), Step::Next, ctx)
                    } else {
                        Effect::None
                    }
                }
                SettingsCommand::NextTab => {
                    self.switch_tab(self.tab.next());
                    Effect::None
                }
                SettingsCommand::PrevTab => {
                    self.switch_tab(self.tab.previous());
                    Effect::None
                }
                SettingsCommand::ResetRow => self.reset_row(field, ctx),
            },
            None => Effect::None,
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
            level: value.min(MAX_LEVEL),
        };
        if next == current {
            return Effect::None;
        }
        Effect::Apply(slider.with_channel_settings(ctx.settings, next))
    }

    fn focus_section(&mut self, forward: bool, ctx: &ViewCtx<'_>) {
        self.repair_focus(ctx);
        let fields = self.active_fields();
        let starts = self.active_lines().section_starts();
        let current = self.focus_index();
        let reachable = |index: usize| {
            fields
                .get(index)
                .is_some_and(|field| !is_blocked(*field, ctx))
        };
        let target = if forward {
            next_section_focus(starts, current, fields.len(), reachable)
        } else {
            previous_section_focus(starts, current, fields.len(), reachable)
        };
        if let Some(target) = target {
            self.focus[self.tab.index()] = target;
        }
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
