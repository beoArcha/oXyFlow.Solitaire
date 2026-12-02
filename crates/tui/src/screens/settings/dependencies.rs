//! Switch dependencies between settings rows: one rule names the switch that blocks a row, and
//! every check (drawing, focus skipping, clicks, focus repair and quick options) queries it.

use super::options::Field;
use super::values::is_unavailable;
use crate::app::FontFacts;
use crate::audio::AudioChannel;
use crate::screens::ViewCtx;
use crate::settings::{AuraStyle, Settings};

/// The switch row whose setting blocks `field`, regardless of device availability.
pub(crate) const fn dependent_switch(
    field: Field,
    sound_enabled: bool,
    music_enabled: bool,
    aura_style: AuraStyle,
) -> Option<Field> {
    match field {
        Field::SoundStyle
        | Field::Channel(
            AudioChannel::Music | AudioChannel::Game | AudioChannel::Win | AudioChannel::Menu,
        )
        | Field::MusicPlace
        | Field::Genre(_)
            if !sound_enabled =>
        {
            Some(Field::Master)
        }
        Field::MusicPlace | Field::Genre(_) if !music_enabled => {
            Some(Field::Channel(AudioChannel::Music))
        }
        Field::AuraColour | Field::AuraSize | Field::Aura
            if matches!(aura_style, AuraStyle::MarksOnly) =>
        {
            Some(Field::AuraStyle)
        }
        _ => None,
    }
}

/// The switch row that blocks `field` under these settings and device capabilities. Unavailable
/// rows stay reachable so their description explains why and are never blocked at the same time.
pub(super) fn blocking_switch(
    field: Field,
    settings: &Settings,
    audio_available: bool,
    facts: FontFacts,
) -> Option<Field> {
    if is_unavailable(field, audio_available, facts) {
        return None;
    }
    dependent_switch(
        field,
        settings.audio.enabled,
        settings.audio.music.enabled,
        settings.aura_style,
    )
}

/// The switch row that blocks `field` in the current view context, if any.
pub(super) fn blocking_switch_for(field: Field, ctx: &ViewCtx<'_>) -> Option<Field> {
    blocking_switch(field, ctx.settings, ctx.audio_status.is_ready(), ctx.font)
}

/// Whether `field` is currently blocked by a switch above it.
pub(super) fn is_blocked(field: Field, ctx: &ViewCtx<'_>) -> bool {
    blocking_switch_for(field, ctx).is_some()
}
