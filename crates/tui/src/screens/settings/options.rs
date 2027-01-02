//! The options of the settings screen: their row families and the labels that name them. What a
//! row shows is in `values`, how one step changes [`Settings`] is in `change`, and which tab owns
//! each row and in what order is in `tab_fields`. Front and back styles are the folders found
//! under `assets/cards`; the sound styles are the list the application passes in.

use oxysol_core::OptionId;

pub use super::font_rows::FontField;
pub use super::season_rows::SeasonField;
use crate::card_style::CardStyles;
use crate::export::{ExportFormat, ExportView};
use crate::game_ui::option_ui::option_ui;
use crate::settings::{
    Aid, AuraColour, AuraSize, AuraStyle, CardBack, ColorMode, FullScreen, GlyphMode, MousePointer,
    WindowSize,
};
pub(crate) use crate::settings::{SoundField, SoundSlider, Step};
use crate::theme::ThemeId;

/// One setting row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Field {
    Language,
    Colors,
    FullScreen,
    WindowSize,
    LowVision,
    Theme,
    ColorVision,
    CardBack,
    CardFace,
    FourColorDeck,
    TableColour,
    TableFeel,
    FrontStyle,
    BackStyle,
    Glyphs,
    ConsoleFont,
    CardSize,
    InterfaceSize,
    MousePointer,
    ReducedMotion,
    AuraColour,
    AuraStyle,
    AuraSize,
    Priority,
    WinnableOnly,
    WrongDrop,
    CarryNavigation,
    ExportView,
    ExportFormat,
    Sound(SoundField),
    Aid(Aid),
    GameOption(OptionId),
    Font(FontField),
    Season(SeasonField),
    ResetAll,
    ClearHistory,
}

/// The ids of the front styles found, the default first.
pub fn front_styles() -> Vec<&'static str> {
    CardStyles::embedded()
        .fronts()
        .iter()
        .map(|style| style.id.as_str())
        .collect()
}

/// The ids of the back styles found, the default first.
pub fn back_styles() -> Vec<&'static str> {
    CardStyles::embedded()
        .backs()
        .iter()
        .map(|style| style.id.as_str())
        .collect()
}

/// Columns a nested row's label is indented under its blocking switch.
pub(super) const NESTED_INDENT_COLUMNS: usize = 2;

pub(super) const AURA_COLOURS: [AuraColour; 4] = AuraColour::ALL;
pub(super) const AURA_STYLES: [AuraStyle; 3] = AuraStyle::ALL;
pub(super) const AURA_SIZES: [AuraSize; 2] = AuraSize::ALL;

pub(super) const CARD_BACKS: [CardBack; 3] =
    [CardBack::Theme, CardBack::Monokai, CardBack::Dracula];

pub(super) const GLYPH_MODES: [GlyphMode; 3] =
    [GlyphMode::Unicode, GlyphMode::Ascii, GlyphMode::Font];
pub(super) const COLOR_MODES: [ColorMode; 4] = [
    ColorMode::Auto,
    ColorMode::Ansi16,
    ColorMode::Ansi256,
    ColorMode::TrueColor,
];
pub(super) const FULL_SCREEN_MODES: [FullScreen; 3] =
    [FullScreen::Auto, FullScreen::On, FullScreen::Off];
pub(super) const WINDOW_SIZES: [WindowSize; 3] = WindowSize::ALL;
pub(super) const EXPORT_VIEWS: [ExportView; 2] = [ExportView::Player, ExportView::Full];
pub(super) const EXPORT_FORMATS: [ExportFormat; 2] = [ExportFormat::Json, ExportFormat::Toml];
pub(super) const MOUSE_POINTERS: [MousePointer; 2] = [MousePointer::System, MousePointer::Block];

/// The theme choices offered in Settings, with `Custom` appended when a valid user theme exists.
pub(super) fn theme_options(has_custom: bool) -> &'static [ThemeId] {
    if has_custom {
        &ThemeId::ALL_WITH_CUSTOM
    } else {
        &ThemeId::ALL
    }
}

impl Field {
    /// Columns a row's label is indented under the switch above it. The indent is part of the
    /// label, so the dot leaders and the value column stay aligned with the other rows.
    pub const fn indent(self) -> usize {
        match self {
            Field::AuraColour | Field::AuraSize => NESTED_INDENT_COLUMNS,
            Field::Aid(aid) => aid.indent(),
            Field::Sound(sound) => sound.indent(),
            Field::Font(font) => font.indent(),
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
            | Field::Season(..)
            | Field::ResetAll
            | Field::ClearHistory => 0,
        }
    }

    /// Whether the row needs the sound output.
    #[cfg(test)]
    pub const fn is_audio(self) -> bool {
        match self {
            Field::Sound(sound) => sound.needs_output(),
            Field::Aid(..)
            | Field::GameOption(..)
            | Field::Font(..)
            | Field::Season(..)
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
            | Field::MousePointer
            | Field::ReducedMotion
            | Field::AuraColour
            | Field::AuraStyle
            | Field::AuraSize
            | Field::Priority
            | Field::WinnableOnly
            | Field::WrongDrop
            | Field::CarryNavigation
            | Field::ExportView
            | Field::ExportFormat
            | Field::ResetAll
            | Field::ClearHistory => false,
        }
    }

    /// Whether this row is a combined sound row (switch, track and typed percentage).
    pub const fn is_sound_row(self) -> bool {
        match self {
            Field::Sound(sound) => sound.is_slider(),
            Field::Aid(..)
            | Field::GameOption(..)
            | Field::Font(..)
            | Field::Season(..)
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
            | Field::MousePointer
            | Field::ReducedMotion
            | Field::AuraColour
            | Field::AuraStyle
            | Field::AuraSize
            | Field::Priority
            | Field::WinnableOnly
            | Field::WrongDrop
            | Field::CarryNavigation
            | Field::ExportView
            | Field::ExportFormat
            | Field::ResetAll
            | Field::ClearHistory => false,
        }
    }

    /// Whether Enter works the switch of the row while the arrows step another value of it.
    pub const fn has_switch(self) -> bool {
        if let Field::Season(season) = self {
            season.has_switch()
        } else {
            self.is_sound_row()
        }
    }

    /// Whether the row runs an action instead of cycling a stored setting.
    pub const fn is_action(self) -> bool {
        match self {
            Field::ResetAll | Field::ClearHistory => true,
            Field::Sound(sound) => sound.is_action(),
            Field::Aid(..)
            | Field::GameOption(..)
            | Field::Font(..)
            | Field::Season(..)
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
            | Field::MousePointer
            | Field::ReducedMotion
            | Field::AuraColour
            | Field::AuraStyle
            | Field::AuraSize
            | Field::Priority
            | Field::WinnableOnly
            | Field::WrongDrop
            | Field::CarryNavigation
            | Field::ExportView
            | Field::ExportFormat => false,
        }
    }

    /// Localization key of the row label.
    pub const fn label_key(self) -> &'static str {
        match self {
            Field::Aid(aid) => aid.label_key(),
            Field::Sound(sound) => sound.label_key(),
            Field::GameOption(option) => option_ui(option).label_key,
            Field::Font(font) => font.label_key(),
            Field::Season(season) => season.label_key(),
            Field::Language => "settings.row.language",
            Field::LowVision => "settings.row.low_vision",
            Field::Theme => "settings.row.theme",
            Field::ColorVision => "settings.row.color_vision",
            Field::CardBack => "settings.row.card_back",
            Field::CardFace => "settings.row.card_face",
            Field::FourColorDeck => "settings.row.four_color_deck",
            Field::TableColour => "settings.row.table_colour",
            Field::TableFeel => "settings.row.table_feel",
            Field::FrontStyle => "settings.row.front_style",
            Field::BackStyle => "settings.row.back_style",
            Field::Glyphs => "settings.row.glyphs",
            Field::ConsoleFont => "settings.row.console_font",
            Field::Colors => "settings.row.colors",
            Field::CardSize => "settings.row.card_size",
            Field::InterfaceSize => "settings.row.interface_size",
            Field::MousePointer => "settings.row.mouse_pointer",
            Field::ReducedMotion => "settings.row.reduced_motion",
            Field::AuraColour => "settings.row.aura_colour",
            Field::AuraStyle => "settings.row.aura_style",
            Field::AuraSize => "settings.row.aura_size",
            Field::Priority => "settings.row.priority",
            Field::WinnableOnly => "settings.row.winnable_only",
            Field::WrongDrop => "settings.row.wrong_drop",
            Field::CarryNavigation => "settings.row.carry_navigation",
            Field::ExportView => "settings.row.export_view",
            Field::ExportFormat => "settings.row.export_format",
            Field::FullScreen => "settings.row.full_screen",
            Field::WindowSize => "settings.row.window_size",
            Field::ResetAll => "settings.row.reset_all",
            Field::ClearHistory => "settings.row.clear_history",
        }
    }
}
