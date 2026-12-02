//! Sound-tab rows and their changes, kept separate from the settings screen and slider widget.

use super::change::{cycle, cycle_str};
use super::options::{Field, Step};
use crate::audio::{AudioChannel, MusicPlace, StyleInfo};
use crate::i18n::t;
use crate::settings::Settings;

pub(super) fn needs_output(field: Field) -> bool {
    matches!(
        field,
        Field::SoundStyle
            | Field::Master
            | Field::ChannelEnabled(_)
            | Field::ChannelLevel(_)
            | Field::Genre(_)
            | Field::MusicPlace
    )
}

pub(super) fn label_key(field: Field) -> Option<&'static str> {
    match field {
        Field::SoundStyle => Some("settings.row.sound_style"),
        Field::Master => Some("settings.row.master"),
        Field::ChannelEnabled(channel) => Some(match channel {
            AudioChannel::Music => "settings.row.music_enabled",
            AudioChannel::Game => "settings.row.game_enabled",
            AudioChannel::Win => "settings.row.win_enabled",
            AudioChannel::Menu => "settings.row.menu_enabled",
        }),
        Field::ChannelLevel(channel) => Some(match channel {
            AudioChannel::Music => "settings.row.music_level",
            AudioChannel::Game => "settings.row.game_level",
            AudioChannel::Win => "settings.row.win_level",
            AudioChannel::Menu => "settings.row.menu_level",
        }),
        Field::Genre(genre) => Some(genre.label_key()),
        Field::MusicPlace => Some("settings.row.music_place"),
        Field::Celebration(family) => Some(family.label_key()),
        Field::WinAnimation => Some("settings.row.win_animation"),
        Field::ReducedMotion => Some("settings.row.reduced_motion"),
        _ => None,
    }
}

pub(super) fn description_key(field: Field) -> Option<&'static str> {
    match field {
        Field::SoundStyle => Some("settings.desc.sound_style"),
        Field::Master => Some("settings.desc.master"),
        Field::ChannelEnabled(AudioChannel::Music) => Some("settings.desc.music_enabled"),
        Field::ChannelEnabled(_) => Some("settings.desc.channel_enabled"),
        Field::ChannelLevel(_) => Some("settings.desc.channel_level"),
        Field::Genre(_) => Some("settings.desc.genre"),
        Field::MusicPlace => Some("settings.desc.music_place"),
        Field::Celebration(_) => Some("settings.desc.celebration"),
        Field::WinAnimation => Some("settings.desc.win_animation"),
        Field::ReducedMotion => Some("settings.desc.reduced_motion"),
        _ => None,
    }
}

fn switch_text(on: bool) -> String {
    t(if on {
        "settings.value.on"
    } else {
        "settings.value.off"
    })
    .into_owned()
}

pub(super) fn value(
    field: Field,
    settings: &Settings,
    sound_styles: &[StyleInfo],
) -> Option<String> {
    let audio = settings.audio;
    match field {
        Field::SoundStyle => Some(
            sound_styles
                .iter()
                .find(|style| style.id == settings.sound_style)
                .map_or(settings.sound_style.clone(), |style| style.name.clone()),
        ),
        Field::ChannelEnabled(channel) => Some(switch_text(audio.channel(channel).enabled)),
        Field::Genre(genre) => Some(switch_text(audio.genres.contains(genre))),
        Field::MusicPlace => Some(
            t(match audio.music_place {
                MusicPlace::InGameOnly => "settings.value.in_game_only",
                MusicPlace::Everywhere => "settings.value.everywhere",
            })
            .into_owned(),
        ),
        Field::Celebration(family) => Some(switch_text(settings.celebrations.contains(family))),
        Field::WinAnimation => Some(switch_text(settings.win_animation)),
        Field::ReducedMotion => Some(switch_text(settings.reduced_motion)),
        _ => None,
    }
}

pub(super) fn level(field: Field, settings: &Settings) -> Option<u8> {
    match field {
        Field::Master => Some(settings.audio.master),
        Field::ChannelLevel(channel) => Some(settings.audio.channel(channel).level),
        _ => None,
    }
}

pub(super) fn with_level(field: Field, settings: &Settings, value: u8) -> Option<Settings> {
    let mut next = settings.clone();
    match field {
        Field::Master => next.audio.master = value.min(100),
        Field::ChannelLevel(channel) => match channel {
            AudioChannel::Music => next.audio.music.level = value.min(100),
            AudioChannel::Game => next.audio.game.level = value.min(100),
            AudioChannel::Win => next.audio.win.level = value.min(100),
            AudioChannel::Menu => next.audio.menu.level = value.min(100),
        },
        _ => return None,
    }
    Some(next)
}

pub(super) fn changed(
    field: Field,
    settings: &Settings,
    step: Step,
    sound_styles: &[StyleInfo],
) -> Option<Settings> {
    let mut next = settings.clone();
    match field {
        Field::SoundStyle => {
            let ids: Vec<&str> = sound_styles.iter().map(|style| style.id.as_str()).collect();
            next.sound_style = cycle_str(&ids, &settings.sound_style, step);
        }
        Field::Master | Field::ChannelLevel(_) => {
            let current = level(field, settings)?;
            let key = match step {
                Step::Next => ratatui::crossterm::event::KeyCode::Right,
                Step::Previous => ratatui::crossterm::event::KeyCode::Left,
            };
            let event = ratatui::crossterm::event::KeyEvent::new(
                key,
                ratatui::crossterm::event::KeyModifiers::NONE,
            );
            return crate::widgets::slider::key_value(&event, current)
                .and_then(|value| with_level(field, settings, value));
        }
        Field::ChannelEnabled(channel) => match channel {
            AudioChannel::Music => next.audio.music.enabled = !next.audio.music.enabled,
            AudioChannel::Game => next.audio.game.enabled = !next.audio.game.enabled,
            AudioChannel::Win => next.audio.win.enabled = !next.audio.win.enabled,
            AudioChannel::Menu => next.audio.menu.enabled = !next.audio.menu.enabled,
        },
        Field::Genre(genre) => {
            let enabled = !next.audio.genres.contains(genre);
            next.audio.genres.set(genre, enabled);
        }
        Field::MusicPlace => {
            next.audio.music_place = cycle(
                &[MusicPlace::InGameOnly, MusicPlace::Everywhere],
                settings.audio.music_place,
                step,
            );
        }
        Field::Celebration(family) => next.celebrations = next.celebrations.toggled(family),
        Field::WinAnimation => next.win_animation = !next.win_animation,
        Field::ReducedMotion => next.reduced_motion = !next.reduced_motion,
        _ => return None,
    }
    Some(next)
}
