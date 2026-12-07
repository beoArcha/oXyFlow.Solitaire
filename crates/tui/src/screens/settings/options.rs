//! The options of the settings screen: their order and the texts that name them. What a row shows
//! is in `values`, how one step changes [`Settings`] is in `change`, and which tab owns each row
//! is in `tabs`. Front and back styles are the folders found under `assets/cards`; the sound styles
//! are the list the application passes in.

use super::sound_rows;
use crate::audio::{AudioChannel, MusicGenre};
use crate::card_style::CardStyles;
use crate::settings::{
    Aid, AuraColour, AuraSize, AuraStyle, CardBack, ColorMode, FullScreen, GlyphMode, WindowSize,
};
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
    FontFace,
    FontSize,
    CardSize,
    InterfaceSize,
    ReducedMotion,
    AuraColour,
    AuraStyle,
    AuraSize,
    Priority,
    SoundStyle,
    Master,
    Channel(AudioChannel),
    Genre(MusicGenre),
    MusicPlace,
    FadesOnWin,
    Celebration,
    Aura,
    TargetMarks,
    GuidePanel,
    MovesPanel,
    AutoFinish,
    QuickMove,
    WasteKey,
    KlondikePasses,
    KlondikeEmptyColumn,
    SpiderDeal,
    FreeCellCells,
    GolfWrap,
    GolfKingStops,
    TriPeaksWrap,
    ClearHistory,
}

/// Every setting, in canonical tab order (Cards, Screen, Sound, then Gameplay).
pub const FIELDS: [Field; 53] = [
    Field::FrontStyle,
    Field::CardFace,
    Field::FourColorDeck,
    Field::BackStyle,
    Field::CardBack,
    Field::CardSize,
    Field::TableColour,
    Field::TableFeel,
    Field::AuraStyle,
    Field::AuraColour,
    Field::AuraSize,
    Field::Aura,
    Field::TargetMarks,
    Field::Language,
    Field::LowVision,
    Field::Theme,
    Field::ColorVision,
    Field::InterfaceSize,
    Field::ReducedMotion,
    Field::Glyphs,
    Field::Colors,
    Field::FullScreen,
    Field::WindowSize,
    Field::ConsoleFont,
    Field::FontFace,
    Field::FontSize,
    Field::Priority,
    Field::Master,
    Field::SoundStyle,
    Field::Channel(AudioChannel::Music),
    Field::MusicPlace,
    Field::Genre(MusicGenre::Jazz),
    Field::Genre(MusicGenre::Pop),
    Field::Genre(MusicGenre::Electro),
    Field::Genre(MusicGenre::Calm),
    Field::FadesOnWin,
    Field::Channel(AudioChannel::Game),
    Field::Channel(AudioChannel::Win),
    Field::Channel(AudioChannel::Menu),
    Field::Celebration,
    Field::GuidePanel,
    Field::MovesPanel,
    Field::AutoFinish,
    Field::QuickMove,
    Field::WasteKey,
    Field::KlondikePasses,
    Field::KlondikeEmptyColumn,
    Field::SpiderDeal,
    Field::FreeCellCells,
    Field::GolfWrap,
    Field::GolfKingStops,
    Field::TriPeaksWrap,
    Field::ClearHistory,
];

/// Which way a change moves through the options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Next,
    Previous,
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

/// The theme choices offered in Settings, with `Custom` appended when a valid user theme exists.
pub(super) fn theme_options(has_custom: bool) -> &'static [ThemeId] {
    if has_custom {
        &ThemeId::ALL_WITH_CUSTOM
    } else {
        &ThemeId::ALL
    }
}

impl Field {
    /// The aid a row switches, for the gameplay aids shared with the quick options dialog.
    pub const fn aid(self) -> Option<Aid> {
        match self {
            Field::Aura => Some(Aid::Aura),
            Field::TargetMarks => Some(Aid::TargetMarks),
            Field::GuidePanel => Some(Aid::GuidePanel),
            Field::MovesPanel => Some(Aid::MovesPanel),
            Field::AutoFinish => Some(Aid::AutoFinish),
            Field::QuickMove => Some(Aid::QuickMove),
            Field::WasteKey => Some(Aid::WasteKey),
            _ => None,
        }
    }

    /// Columns a row's label is indented under the switch above it. The indent is part of the
    /// label, so the dot leaders and the value column stay aligned with the other rows.
    pub fn indent(self) -> usize {
        match self {
            Field::AuraColour
            | Field::AuraSize
            | Field::Aura
            | Field::MusicPlace
            | Field::Genre(_)
            | Field::FadesOnWin => 2,
            _ => 0,
        }
    }

    /// Whether the row's changes show at once and are kept only after confirmation: the interface
    /// look rows and Process priority, whose saved values belong to `Settings::with_interface_of`.
    /// Holds whether the field is changed in its canonical tab or as a Popular alias.
    pub const fn is_interface(self) -> bool {
        matches!(
            self,
            Field::LowVision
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
                | Field::FontFace
                | Field::FontSize
                | Field::CardSize
                | Field::InterfaceSize
                | Field::AuraColour
                | Field::AuraStyle
                | Field::AuraSize
                | Field::Priority
        )
    }

    /// Whether the row needs the sound output.
    pub fn is_audio(self) -> bool {
        sound_rows::needs_output(self)
    }

    /// Whether this row is a combined sound row (switch, track and typed percentage).
    pub fn is_sound_row(self) -> bool {
        self.sound_row_index().is_some()
    }

    /// Stable slot of this sound row in the settings screen, independent of its tab.
    pub fn sound_row_index(self) -> Option<usize> {
        match self {
            Field::Master => Some(0),
            Field::Channel(AudioChannel::Music) => Some(1),
            Field::Channel(AudioChannel::Game) => Some(2),
            Field::Channel(AudioChannel::Win) => Some(3),
            Field::Channel(AudioChannel::Menu) => Some(4),
            _ => None,
        }
    }

    /// Whether the row runs an action instead of cycling a stored setting.
    pub const fn is_action(self) -> bool {
        matches!(self, Field::ClearHistory)
    }

    /// Localization key of the row label.
    pub fn label_key(self) -> &'static str {
        if let Some(aid) = self.aid() {
            return aid.label_key();
        }
        if let Some(key) = sound_rows::label_key(self) {
            return key;
        }
        match self {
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
            Field::FontFace => "settings.row.font_face",
            Field::FontSize => "settings.row.font_size",
            Field::Colors => "settings.row.colors",
            Field::CardSize => "settings.row.card_size",
            Field::InterfaceSize => "settings.row.interface_size",
            Field::ReducedMotion => "settings.row.reduced_motion",
            Field::AuraColour => "settings.row.aura_colour",
            Field::AuraStyle => "settings.row.aura_style",
            Field::AuraSize => "settings.row.aura_size",
            Field::Priority => "settings.row.priority",
            Field::FullScreen => "settings.row.full_screen",
            Field::WindowSize => "settings.row.window_size",
            Field::KlondikePasses => "settings.row.klondike_passes",
            Field::KlondikeEmptyColumn => "settings.row.klondike_empty_column",
            Field::SpiderDeal => "settings.row.spider_deal",
            Field::FreeCellCells => "settings.row.freecell_cells",
            Field::GolfWrap => "settings.row.golf_wrap",
            Field::GolfKingStops => "settings.row.golf_king_stops",
            Field::TriPeaksWrap => "settings.row.tripeaks_wrap",
            Field::ClearHistory => "settings.row.clear_history",
            _ => "settings.row.language",
        }
    }
}
