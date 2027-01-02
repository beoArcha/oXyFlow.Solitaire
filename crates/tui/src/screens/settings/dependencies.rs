//! Switch dependencies between settings rows: one rule names the switch that blocks a row, and
//! every check of the screen (drawing, focus skipping, clicks and focus repair) queries it. The
//! rules of the sound rows and the aids are in `settings`, where quick options ask them too.

use super::options::Field;
use super::values::is_unavailable;
use crate::console::FontFacts;
use crate::settings::{AidBlocker, AuraStyle, HintMode, Settings};
use crate::view::ViewCtx;

/// The switch row whose setting blocks `field`, regardless of device availability.
const fn dependent_switch(
    field: Field,
    sound_enabled: bool,
    game_music_enabled: bool,
    menu_music_enabled: bool,
    aura_style: AuraStyle,
    quick_move: bool,
    hint_mode: HintMode,
) -> Option<Field> {
    match field {
        Field::Sound(sound) => {
            match sound.blocker(sound_enabled, game_music_enabled, menu_music_enabled) {
                Some(switch) => Some(Field::Sound(switch)),
                None => None,
            }
        }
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
        | Field::MousePointer
        | Field::ReducedMotion
        | Field::AuraStyle
        | Field::Priority
        | Field::WinnableOnly
        | Field::WrongDrop
        | Field::CarryNavigation
        | Field::ExportView
        | Field::ExportFormat
        | Field::GameOption(..)
        | Field::Font(..)
        | Field::Season(..)
        | Field::ResetAll
        | Field::ClearHistory => None,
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
        settings.audio.game_music.enabled,
        settings.audio.menu_music.enabled,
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
