//! Whether a row of the Sound tab has a listen button, the sample it plays, and why not.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::options::Field;
use super::tabs::Tab;
use super::{Effect, SettingsScreen, ViewCtx};
use crate::action::SettingsCommand;
use crate::audio::{AudioStatus, SoundSample};
use crate::i18n::t;
use crate::input::primary_key;
use crate::settings::{Settings, SoundField};
use crate::theme::Token;
use crate::widgets::footer::Segment;

/// Localization key of the reason for a sound whose level is 0%.
pub(crate) const LEVEL_ZERO_KEY: &str = "settings.audio.level_zero";

/// What listening offers on one row: its sample, or nothing, with the reason where one is owed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ListenDecision {
    /// The row has a listen button playing this sample.
    Play(SoundSample),
    /// The row has no button and nothing can be heard: the key is the reason line's text.
    Silent(&'static str),
    /// The row never has a button, or its switch blocks it.
    NoButton,
}

fn channels_silent(sample: SoundSample, settings: &Settings) -> bool {
    let audio = &settings.audio;
    match sample {
        SoundSample::Overall => audio.effects.level == 0 && audio.win_music.level == 0,
        SoundSample::Win(_) => audio.win_music.level == 0,
        SoundSample::Music(_) | SoundSample::Genre(_) => audio.game_music.level == 0,
        SoundSample::FadeOnWin { .. } => audio.game_music.level == 0 && audio.win_music.level == 0,
    }
}

/// Why nothing at all can be heard now: the key of the reason, or `None` when the output works and
/// Sound is on at an audible level.
pub(crate) fn output_silence(settings: &Settings, status: AudioStatus) -> Option<&'static str> {
    if let Some(key) = status.unavailable_reason_key() {
        return Some(key);
    }
    if !settings.audio.enabled {
        return Some("settings.audio.off");
    }
    (settings.audio.master == 0).then_some(LEVEL_ZERO_KEY)
}

/// The one answer drawing, the footer, the key `p`, a click and the reason line all share.
pub(super) fn listen_decision(
    field: Field,
    settings: &Settings,
    status: AudioStatus,
) -> ListenDecision {
    let Field::Sound(sound) = field else {
        return ListenDecision::NoButton;
    };
    if let Some(key) = output_silence(settings, status) {
        return ListenDecision::Silent(key);
    }
    let Some(sample) = sound.sample(settings) else {
        return ListenDecision::NoButton;
    };
    let audio = &settings.audio;
    if sound
        .blocker(
            audio.enabled,
            audio.game_music.enabled,
            audio.menu_music.enabled,
        )
        .is_some()
    {
        return ListenDecision::NoButton;
    }
    if channels_silent(sample, settings) {
        return ListenDecision::Silent(LEVEL_ZERO_KEY);
    }
    ListenDecision::Play(sample)
}

/// The footer button of the focused row's sample: Listen, or Stop while it plays.
pub(super) fn segment(ctx: &ViewCtx<'_>, focused: Option<Field>) -> Option<Segment> {
    let field = focused?;
    let ListenDecision::Play(sample) = listen_decision(field, ctx.settings, ctx.audio_status)
    else {
        return None;
    };
    let key = primary_key(SettingsCommand::Listen).unwrap_or_default();
    let word = if ctx
        .playing_sample
        .is_some_and(|playing| Field::Sound(playing.field) == field && playing.sample == sample)
    {
        t("settings.footer.stop")
    } else {
        t("settings.footer.listen")
    };
    Some(Segment::button(
        SettingsCommand::Listen,
        format!("{key} {word}"),
    ))
}

/// Draws the listen button of one row into `icon`: the play sign while silent. While this row's
/// sample plays the sign is bold in the row's own style on the focused row, and in the accent color
/// on a row without the focus.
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
        (true, true) => row_style.add_modifier(Modifier::BOLD),
        (true, false) => on(Token::Background),
    };
    let text = format!("[{}]", ctx.glyphs.listen_icon(playing));
    frame.render_widget(Paragraph::new(Line::styled(text, style)), icon);
}

impl SettingsScreen {
    /// The focused row of the Sound tab with its sample; `None` on another tab and on a row
    /// without a listen button.
    pub(crate) fn sample(
        &self,
        settings: &Settings,
        status: AudioStatus,
    ) -> Option<(SoundField, SoundSample)> {
        if self.tab != Tab::Sound {
            return None;
        }
        let Field::Sound(sound) = self.focused_field()? else {
            return None;
        };
        match listen_decision(Field::Sound(sound), settings, status) {
            ListenDecision::Play(sample) => Some((sound, sample)),
            ListenDecision::Silent(_) | ListenDecision::NoButton => None,
        }
    }

    pub(super) fn listen(&mut self, ctx: &ViewCtx<'_>) -> Effect {
        if self.sample(ctx.settings, ctx.audio_status).is_some() {
            return Effect::Listen;
        }
        self.refused = self.tab == Tab::Sound;
        Effect::None
    }
}
