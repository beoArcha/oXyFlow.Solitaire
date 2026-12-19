//! The line under the description: why an input was refused, what waits for confirmation and why
//! there is no sound.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::SettingsScreen;
use super::listen::{ListenDecision, listen_decision};
use super::options::Field;
use super::tabs::Tab;
use super::typed_value::TypedValue;
use super::values::unavailable_reason_key;
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::theme::Token;
use crate::theme::table::{felt_in, hex};

impl SettingsScreen {
    pub(super) fn draw_reason(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let Some(text) = self.reason(ctx) else {
            return;
        };
        let style = ctx.theme.style(Token::TextMuted, Token::Background);
        let line = Line::styled(text, style);
        frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
    }

    /// The Sound tab names its silence before the preview note, so an open preview never hides why
    /// the focused row cannot play its sample.
    fn reason(&self, ctx: &ViewCtx<'_>) -> Option<String> {
        if self.typed.as_ref().is_some_and(TypedValue::invalid) {
            return Some(t("settings.value.invalid_level").into_owned());
        }
        if self.genre_refused {
            return Some(t("settings.value.last_genre").into_owned());
        }
        if self.tab == Tab::Sound
            && let Some(field) = self.focused_field()
            && let ListenDecision::Silent(key) =
                listen_decision(field, ctx.settings, ctx.audio_status)
        {
            return Some(t(key).into_owned());
        }
        if let Some(note) = table_note(self.focused_field(), ctx) {
            return Some(note);
        }
        if self.previewing {
            return Some(t("settings.preview.note").into_owned());
        }
        let focused = self.focused_field();
        let on_sound_row = matches!(focused, Some(Field::Sound(_)));
        on_sound_row
            .then(|| unavailable_reason_key(ctx.audio_status))
            .flatten()
            .map(|key| t(key).into_owned())
    }
}

fn table_note(focus: Option<Field>, ctx: &ViewCtx<'_>) -> Option<String> {
    if focus != Some(Field::TableColour) {
        return None;
    }
    let choice = felt_in(
        ctx.settings.theme,
        ctx.theme.custom_palette(),
        ctx.settings.table_colour,
    );
    choice.shifted.then(|| {
        tf(
            "settings.table.reason",
            &[("shade", &hex(choice.swatch.rgb))],
        )
    })
}
