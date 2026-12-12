//! The sample the Sound tab plays for its focused row, and why it cannot play one.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::options::Field;
use super::tabs::Tab;
use super::values::unavailable_reason_key;
use super::{Effect, SettingsScreen, ViewCtx};
use crate::action::SettingsCommand;
use crate::audio::{AudioStatus, SoundSample};
use crate::i18n::t;
use crate::input::primary_key;
use crate::settings::Settings;
use crate::theme::Token;
use crate::widgets::footer::Segment;

fn sample_of(field: Field, settings: &Settings) -> Option<SoundSample> {
    match field {
        Field::Sound(sound) => Some(sound.sample(settings)),
        Field::Aid(..)
        | Field::GameOption(..)
        | Field::Font(..)
        | Field::Language
        | Field::Colors
        | Field::FullScreen
        | Field::WindowSize
        | Field::LowVision
        | Field::Theme
        | Field::ColorVision
        | Field::CardBack
        | Field::CardFace
        | Field::FourColorDeck
        | Field::TableColour
        | Field::TableFeel
        | Field::FrontStyle
        | Field::BackStyle
        | Field::Glyphs
        | Field::ConsoleFont
        | Field::CardSize
        | Field::InterfaceSize
        | Field::ReducedMotion
        | Field::AuraColour
        | Field::AuraStyle
        | Field::AuraSize
        | Field::Priority
        | Field::WinnableOnly
        | Field::ExportView
        | Field::ExportFormat
        | Field::ClearHistory => None,
    }
}

/// Localization key of the reason why no sample can be heard; `None` when one can.
pub(super) fn silence_reason_key(settings: &Settings, status: AudioStatus) -> Option<&'static str> {
    unavailable_reason_key(status)
        .or_else(|| (!settings.audio.enabled).then_some("settings.audio.off"))
}

/// The footer button of the sample; plain text in parentheses, as the value of a blocked row, while
/// nothing can be heard.
pub(super) fn segment(ctx: &ViewCtx<'_>) -> Segment {
    let key = primary_key(SettingsCommand::Listen).unwrap_or_default();
    let text = format!("{key} {}", t("settings.footer.listen"));
    if silence_reason_key(ctx.settings, ctx.audio_status).is_some() {
        Segment::plain(format!("({text})"))
    } else {
        Segment::button(SettingsCommand::Listen, text)
    }
}

/// The sample `field` plays on the Sound tab; `None` while nothing can be heard or the row has none.
pub(super) fn sample_for(
    field: Field,
    settings: &Settings,
    status: AudioStatus,
) -> Option<SoundSample> {
    if silence_reason_key(settings, status).is_some() {
        return None;
    }
    sample_of(field, settings)
}

/// Draws the listen button of one row into `icon`: the play sign while silent, the stop sign in the
/// accent color while this row's sample plays.
pub(super) fn draw_icon(
    frame: &mut Frame,
    icon: Rect,
    playing: bool,
    focused: bool,
    row_style: Style,
    ctx: &ViewCtx<'_>,
) {
    let on = |background| {
        ctx.theme
            .style(Token::Accent, background)
            .add_modifier(Modifier::BOLD)
    };
    let style = match (playing, focused) {
        (false, _) => row_style,
        (true, true) => on(Token::FocusBg),
        (true, false) => on(Token::Background),
    };
    let text = format!("[{}]", ctx.glyphs.listen_icon(playing));
    frame.render_widget(Paragraph::new(Line::styled(text, style)), icon);
}

impl SettingsScreen {
    /// The focused row of the Sound tab with its sample; `None` on another tab and while nothing can
    /// be heard.
    pub(crate) fn sample(
        &self,
        settings: &Settings,
        status: AudioStatus,
    ) -> Option<(Field, SoundSample)> {
        if self.tab != Tab::Sound {
            return None;
        }
        let field = self.focused_field()?;
        Some((field, sample_for(field, settings, status)?))
    }

    pub(super) fn listen(&mut self, ctx: &ViewCtx<'_>) -> Effect {
        if self.sample(ctx.settings, ctx.audio_status).is_some() {
            return Effect::Listen;
        }
        self.refused = self.tab == Tab::Sound;
        Effect::None
    }
}
