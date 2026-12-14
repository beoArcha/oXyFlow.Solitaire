//! Whether a row of the Sound tab has a listen button, the sample it plays, and why not.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::dependencies::dependent_switch;
use super::options::{Field, SoundField, SoundSlider};
use super::tabs::Tab;
use super::values::unavailable_reason_key;
use super::{Effect, SettingsScreen, ViewCtx};
use crate::action::SettingsCommand;
use crate::audio::{AudioChannel, AudioStatus, SoundSample};
use crate::i18n::t;
use crate::input::primary_key;
use crate::settings::Settings;
use crate::theme::Token;
use crate::widgets::footer::Segment;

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

fn button_sample(field: Field, settings: &Settings) -> Option<SoundSample> {
    let Field::Sound(sound) = field else {
        return None;
    };
    match sound {
        SoundField::Style
        | SoundField::Slider(SoundSlider::Channel(AudioChannel::Music))
        | SoundField::Genre(_)
        | SoundField::FadesOnWin
        | SoundField::Celebration => Some(sound.sample(settings)),
        SoundField::Slider(SoundSlider::Master | SoundSlider::Channel(_))
        | SoundField::MusicPlace => None,
    }
}

fn channels_silent(sample: SoundSample, settings: &Settings) -> bool {
    let audio = &settings.audio;
    match sample {
        SoundSample::Overall => audio.game.level == 0 && audio.win.level == 0,
        SoundSample::Game => audio.game.level == 0,
        SoundSample::Menu => audio.menu.level == 0,
        SoundSample::Win(_) => audio.win.level == 0,
        SoundSample::Music(_) => audio.music.level == 0,
        SoundSample::FadeOnWin { .. } => audio.music.level == 0 && audio.win.level == 0,
    }
}

/// The one answer drawing, the footer, the key `p`, a click and the reason line all share.
pub(super) fn listen_decision(
    field: Field,
    settings: &Settings,
    status: AudioStatus,
) -> ListenDecision {
    let Field::Sound(_) = field else {
        return ListenDecision::NoButton;
    };
    if let Some(key) = unavailable_reason_key(status) {
        return ListenDecision::Silent(key);
    }
    if !settings.audio.enabled {
        return ListenDecision::Silent("settings.audio.off");
    }
    if settings.audio.master == 0 {
        return ListenDecision::Silent("settings.audio.level_zero");
    }
    let Some(sample) = button_sample(field, settings) else {
        return ListenDecision::NoButton;
    };
    let blocked = dependent_switch(
        field,
        settings.audio.enabled,
        settings.audio.music.enabled,
        settings.aura_style,
        settings.quick_move,
    )
    .is_some();
    if blocked {
        return ListenDecision::NoButton;
    }
    if channels_silent(sample, settings) {
        return ListenDecision::Silent("settings.audio.level_zero");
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
    let word = if ctx.playing_sample == Some((field, sample)) {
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
    ) -> Option<(Field, SoundSample)> {
        if self.tab != Tab::Sound {
            return None;
        }
        let field = self.focused_field()?;
        match listen_decision(field, settings, status) {
            ListenDecision::Play(sample) => Some((field, sample)),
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
