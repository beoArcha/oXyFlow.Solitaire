//! The line under the description: why an input was refused, what waits for confirmation and why
//! there is no sound.

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::SettingsScreen;
use super::listen::silence_reason_key;
use super::options::Field;
use super::tabs::Tab;
use super::typed_value::TypedValue;
use super::values::unavailable_reason_key;
use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::theme::table::{felt, felt_for, hex};
use crate::theme::{ThemeId, Token};

impl SettingsScreen {
    pub(super) fn draw_reason(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let Some(text) = self.reason(ctx) else {
            return;
        };
        let style = ctx.theme.style(Token::TextMuted, Token::Background);
        let line = Line::styled(text, style);
        frame.render_widget(Paragraph::new(line).alignment(Alignment::Center), area);
    }

    /// The Sound tab names its silence before an open preview: its button refers to this line.
    fn reason(&self, ctx: &ViewCtx<'_>) -> Option<String> {
        if self.typed.as_ref().is_some_and(TypedValue::invalid) {
            return Some(t("settings.value.invalid_level").into_owned());
        }
        if self.genre_refused {
            return Some(t("settings.value.last_genre").into_owned());
        }
        if self.tab == Tab::Sound
            && let Some(key) = silence_reason_key(ctx.settings, ctx.audio_status)
        {
            return Some(t(key).into_owned());
        }
        if self.previewing {
            return Some(t("settings.preview.note").into_owned());
        }
        table_note(self.focused_field(), ctx)
            .or_else(|| unavailable_reason_key(ctx.audio_status).map(|key| t(key).into_owned()))
    }
}

fn table_note(focus: Option<Field>, ctx: &ViewCtx<'_>) -> Option<String> {
    if focus != Some(Field::TableColour) {
        return None;
    }
    let choice = match (ctx.settings.theme, ctx.theme.custom_palette()) {
        (ThemeId::Custom, Some(palette)) => {
            felt(ThemeId::Custom, palette, ctx.settings.table_colour)
        }
        _ => felt_for(ctx.settings.theme, ctx.settings.table_colour),
    };
    choice.shifted.then(|| {
        tf(
            "settings.table.reason",
            &[("shade", &hex(choice.swatch.rgb))],
        )
    })
}
