//! Sound-tab rows and their changes, kept separate from the settings screen and shared widget.

use super::change::{cycle, cycle_str};
use super::options::{Field, Step};
use crate::audio::{AudioChannel, ChannelSettings, MusicPlace, StyleInfo};
use crate::i18n::t;
use crate::settings::Settings;
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row;

pub(super) fn needs_output(field: Field) -> bool {
    matches!(
        field,
        Field::SoundStyle | Field::Master | Field::Channel(_) | Field::Genre(_) | Field::MusicPlace
    )
}

pub(super) fn label_key(field: Field) -> Option<&'static str> {
    match field {
        Field::SoundStyle => Some("settings.row.sound_style"),
        Field::Master => Some("settings.row.master"),
        Field::Channel(channel) => Some(match channel {
            AudioChannel::Music => "settings.row.music_enabled",
            AudioChannel::Game => "settings.row.game_enabled",
            AudioChannel::Win => "settings.row.win_enabled",
            AudioChannel::Menu => "settings.row.menu_enabled",
        }),
        Field::Genre(genre) => Some(genre.label_key()),
        Field::MusicPlace => Some("settings.row.music_place"),
        Field::Celebration(family) => Some(family.label_key()),
        _ => None,
    }
}

pub(super) fn description_key(field: Field) -> Option<&'static str> {
    match field {
        Field::SoundStyle => Some("settings.desc.sound_style"),
        Field::Master => Some("settings.desc.master"),
        Field::Channel(AudioChannel::Music) => Some("settings.desc.music_enabled"),
        Field::Channel(_) => Some("settings.desc.channel_enabled"),
        Field::Genre(_) => Some("settings.desc.genre"),
        Field::MusicPlace => Some("settings.desc.music_place"),
        Field::Celebration(_) => Some("settings.desc.celebration"),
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
        Field::Genre(genre) => Some(switch_text(audio.genres.contains(genre))),
        Field::MusicPlace => Some(
            t(match audio.music_place {
                MusicPlace::InGameOnly => "settings.value.in_game_only",
                MusicPlace::Everywhere => "settings.value.everywhere",
            })
            .into_owned(),
        ),
        Field::Celebration(family) => Some(switch_text(settings.celebrations.contains(family))),
        _ => None,
    }
}

pub(super) fn channel_settings(field: Field, settings: &Settings) -> Option<ChannelSettings> {
    match field {
        Field::Master => Some(ChannelSettings {
            enabled: settings.audio.enabled,
            level: settings.audio.master.min(100),
        }),
        Field::Channel(channel) => {
            let entry = settings.audio.channel(channel);
            Some(ChannelSettings {
                enabled: entry.enabled,
                level: entry.level.min(100),
            })
        }
        _ => None,
    }
}

pub(super) fn row_value(
    field: Field,
    settings: &Settings,
    unicode: bool,
    typed: Option<&str>,
) -> Option<String> {
    channel_settings(field, settings)
        .map(|entry| sound_row::value_text(entry, TRACK_WIDTH, unicode, typed))
}

#[cfg(test)]
pub(super) fn level(field: Field, settings: &Settings) -> Option<u8> {
    channel_settings(field, settings).map(|entry| entry.level)
}

pub(super) fn with_channel_settings(
    field: Field,
    settings: &Settings,
    value: ChannelSettings,
) -> Option<Settings> {
    let clamped = ChannelSettings {
        enabled: value.enabled,
        level: value.level.min(100),
    };
    let mut next = settings.clone();
    match field {
        Field::Master => {
            next.audio.enabled = clamped.enabled;
            next.audio.master = clamped.level;
        }
        Field::Channel(channel) => match channel {
            AudioChannel::Music => next.audio.music = clamped,
            AudioChannel::Game => next.audio.game = clamped,
            AudioChannel::Win => next.audio.win = clamped,
            AudioChannel::Menu => next.audio.menu = clamped,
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
        Field::Master | Field::Channel(_) => {
            let current = channel_settings(field, settings)?;
            let updated = sound_row::step_value(current, step == Step::Next);
            return with_channel_settings(field, settings, updated);
        }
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
        _ => return None,
    }
    Some(next)
}
