//! The key line of the settings screen.

use super::dependencies::is_blocked;
use super::options::{Field, SoundField};
use super::reset::is_changed;
use super::tabs::Tab;
use super::view::is_unavailable_field;
use super::{SettingsScreen, listen};
use crate::action::{Nav, SettingsCommand};
use crate::i18n::t;
use crate::screens::ViewCtx;
use crate::widgets::controls::keys::{CHOOSE_KEY, KeyLine};

const CHANGE_KEY: &str = "settings.footer.change";

/// What Enter does on the row of `field`.
pub(super) fn enter_key(field: Field) -> &'static str {
    if field == Field::Sound(SoundField::Player) {
        "settings.footer.open"
    } else if field.has_switch() {
        "settings.footer.toggle"
    } else {
        CHANGE_KEY
    }
}

impl SettingsScreen {
    /// The keys that act on the focused row. A row that cannot be used now names none of its own.
    pub(super) fn key_line(&self, ctx: &ViewCtx<'_>) -> KeyLine {
        let help = t("help.action.help");
        if self.typed.is_some() {
            return KeyLine::default()
                .one(Nav::Select, &t("settings.footer.apply"))
                .one(Nav::Back, &t("settings.footer.cancel"))
                .one_beside_text(Nav::Help, &help);
        }
        let usable = self
            .focused_field()
            .filter(|field| !is_unavailable_field(*field, ctx));
        let mut line = KeyLine::default().several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY));
        let enter = usable.map(enter_key);
        let changes = usable.is_some_and(|field| !field.is_action());
        let share_label = changes && enter == Some(CHANGE_KEY);
        if changes && !share_label {
            line = line.several(&[Nav::Left, Nav::Right], &t(CHANGE_KEY));
        }
        line = line.may_drop();
        if share_label {
            line = line.sideways_and_enter(&t(CHANGE_KEY));
        }
        line = line.one(Nav::FocusNext, &t("help.tab.next"));
        if let Some(label) = enter.filter(|_| !share_label) {
            line = line.one(Nav::Select, &t(label));
        }
        if self.tab == Tab::Sound
            && let Some(word) = listen::word(ctx, self.focused_field())
        {
            line = line.one(SettingsCommand::Listen, &t(word));
        }
        if usable.is_some_and(|field| can_reset(field, ctx)) {
            line = line.one(SettingsCommand::ResetRow, &t("settings.footer.reset_row"));
        }
        line.one(Nav::Back, &t("help.action.back"))
            .one(Nav::Help, &help)
    }
}

pub(super) fn can_reset(field: Field, ctx: &ViewCtx<'_>) -> bool {
    !field.is_action() && !is_blocked(field, ctx) && is_changed(field, ctx.settings, ctx.caps)
}
