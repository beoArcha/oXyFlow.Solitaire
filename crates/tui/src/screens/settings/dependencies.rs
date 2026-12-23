//! Switch dependencies between settings rows: one rule names the switch that blocks a row, and
//! every check (drawing, focus skipping, clicks, focus repair and quick options) queries it.

use super::options::{Field, SoundField};
use super::values::is_unavailable;
use crate::audio::AudioChannel;
use crate::console::FontFacts;
use crate::screens::ViewCtx;
use crate::settings::{Aid, AidBlocker, Aids, AuraStyle, HintMode, Settings};

const fn dependent_sound_switch(
    sound: SoundField,
    sound_enabled: bool,
    music_enabled: bool,
) -> Option<Field> {
    match sound {
        SoundField::Style => {
            if sound_enabled {
                None
            } else {
                Some(Field::Sound(SoundField::MASTER))
            }
        }
        SoundField::Slider(super::options::SoundSlider::Master)
        | SoundField::Celebration
        | SoundField::Player => None,
        SoundField::Slider(super::options::SoundSlider::Channel(
            AudioChannel::Music | AudioChannel::Game | AudioChannel::Win | AudioChannel::Menu,
        )) => {
            if sound_enabled {
                None
            } else {
                Some(Field::Sound(SoundField::MASTER))
            }
        }
        SoundField::MusicPlace | SoundField::Genre(..) | SoundField::FadesOnWin => {
            if !sound_enabled {
                Some(Field::Sound(SoundField::MASTER))
            } else if !music_enabled {
                Some(Field::Sound(SoundField::MUSIC))
            } else {
                None
            }
        }
    }
}

/// The switch row whose setting blocks `field`, regardless of device availability.
pub(crate) const fn dependent_switch_with_hint(
    field: Field,
    sound_enabled: bool,
    music_enabled: bool,
    aura_style: AuraStyle,
    quick_move: bool,
    hint_mode: HintMode,
) -> Option<Field> {
    match field {
        Field::Sound(sound) => dependent_sound_switch(sound, sound_enabled, music_enabled),
        Field::AuraColour | Field::AuraSize => match aura_style {
            AuraStyle::MarksOnly => Some(Field::AuraStyle),
            AuraStyle::Halo | AuraStyle::Frame => None,
        },
        Field::Aid(aid) => match aid.blocker(aura_style, quick_move, hint_mode) {
            Some(AidBlocker::AuraStyle) => Some(Field::AuraStyle),
            Some(AidBlocker::Aid(switch)) => Some(Field::Aid(switch)),
            None => None,
        },
        Field::Language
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
        | Field::AuraStyle
        | Field::Priority
        | Field::WinnableOnly
        | Field::ExportView
        | Field::ExportFormat
        | Field::GameOption(..)
        | Field::Font(..)
        | Field::ClearHistory => None,
    }
}

pub(crate) const fn dependent_switch(
    field: Field,
    sound_enabled: bool,
    music_enabled: bool,
    aura_style: AuraStyle,
    quick_move: bool,
) -> Option<Field> {
    dependent_switch_with_hint(
        field,
        sound_enabled,
        music_enabled,
        aura_style,
        quick_move,
        HintMode::Player,
    )
}

/// The switch row that blocks `field` from raw switch values and device capabilities.
pub(crate) fn blocking_switch_parts(
    field: Field,
    (sound_enabled, music_enabled, aura_style, quick_move): (bool, bool, AuraStyle, bool),
    audio_available: bool,
    facts: FontFacts,
) -> Option<Field> {
    if is_unavailable(field, audio_available, facts) {
        return None;
    }
    dependent_switch(field, sound_enabled, music_enabled, aura_style, quick_move)
}

/// The aid switch that blocks `aid`, using the same rule as Settings.
pub(crate) const fn blocking_aid(aid: Aid, aids: &Aids) -> Option<Aid> {
    match aid.blocker(AuraStyle::Halo, aids.quick_move, aids.hint_mode) {
        Some(AidBlocker::Aid(switch)) => Some(switch),
        Some(AidBlocker::AuraStyle) | None => None,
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
    dependent_switch_with_hint(
        field,
        settings.audio.enabled,
        settings.audio.music.enabled,
        settings.aura_style,
        settings.quick_move,
        settings.hint_mode,
    )
}

pub(super) fn blocking_switch_for(field: Field, ctx: &ViewCtx<'_>) -> Option<Field> {
    blocking_switch(field, ctx.settings, ctx.audio_status.is_ready(), ctx.font)
}

pub(super) fn is_blocked(field: Field, ctx: &ViewCtx<'_>) -> bool {
    blocking_switch_for(field, ctx).is_some()
}
