//! Player settings. Stored through `Storage` as one value; unknown or missing fields fall back to
//! their defaults so an older save keeps loading after the struct grows.

use serde::{Deserialize, Serialize};

mod aids;
mod card_size;
mod celebration;
mod console_face;
mod dock;
mod file;
mod full_screen;
mod hint_mode;
mod interface;
mod low_vision;
mod modes;
mod priority;
mod sound_field;
mod waste_key;
mod window_size;
pub use crate::celebration::{CelebrationFamilies, CelebrationFamily};
pub use crate::glyph_mode::GlyphMode;
pub use crate::theme::{CardBack, CardFaceTint, ColorVision, TableColour, TableFeel};
pub(crate) use aids::AidBlocker;
pub use aids::{Aid, Aids};
pub use card_size::{CardSizeSetting, Zoom, Zoomed, step as zoom_step};
pub use celebration::CelebrationChoice;
pub use console_face::{CONSOLE_FONT_SIZES, ConsoleFace};
pub use dock::DockSide;
pub use full_screen::{Decision, FullScreen, TerminalKind, decide};
pub use hint_mode::HintMode;
pub(crate) use hint_mode::{DEFAULT_STOCK_MEMORY, clamp_stock_memory, step_stock_memory};
pub use interface::{AuraColour, AuraSize, AuraStyle, InterfaceSize};
pub use low_vision::{LOW_VISION_MIN_FONT_SIZE, LowVisionBackup};
pub use modes::{AuraMode, ColorMode, GameGroup};
pub use priority::ProcessPriority;
pub(crate) use sound_field::{SoundField, SoundSlider};
pub(crate) use waste_key::{
    QUICK_ACTION_KEY, QUICK_FOUNDATION_ACTION_KEY, QUICK_GUIDE_KEY, QUICK_MOVES_KEY,
    QUICK_RULES_KEY, WASTE_QUICK_RULES_KEY,
};
pub use waste_key::{WasteKey, WasteKeyDisplay};
pub use window_size::WindowSize;

use crate::audio::{AudioOptions, AudioSettings, SILENT};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::card_style::{DEFAULT_BACK, DEFAULT_FRONT};
use crate::export::{ExportFormat, ExportView};
use crate::i18n::Locale;
use crate::theme::ThemeId;
use file::SettingsFile;

/// The sound style used when none is saved or the saved one no longer exists.
pub const DEFAULT_SOUND_STYLE: &str = "default";
/// Localization key for the "On" label shared by switches across settings, game selection and
/// sound rows.
pub(crate) const VALUE_ON_KEY: &str = "settings.value.on";
/// Localization key for the "Off" label shared by switches across settings, game selection and
/// sound rows.
pub(crate) const VALUE_OFF_KEY: &str = "settings.value.off";

/// Which way a change moves through the options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Next,
    Previous,
}

/// Everything the player can change in the settings screen. Styles are folder ids.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SettingsFile")]
pub struct Settings {
    pub locale: Locale,
    pub theme: ThemeId,
    pub front_style: String,
    pub back_style: String,
    pub glyph_mode: GlyphMode,
    /// Whether the player confirmed that the oXySol card font shows right (the graphics check).
    /// `Font` glyph mode draws the card font only with this set; without it the Unicode glyphs
    /// are drawn. An older saved value without the field loads as `false`.
    pub font_confirmed: bool,
    /// Whether the classic Windows console is asked to use the oXySol font ("Use the oXySol font in
    /// this console"). An older saved value without the field loads as `false`.
    pub console_font: bool,
    /// The font face asked of the classic Windows console. An older saved value without the field
    /// loads as `Default` (the face the console had).
    pub console_face: ConsoleFace,
    /// The font height in pixels asked of the classic Windows console; `0` is the size it had. An
    /// older saved value without the field loads as `0`.
    pub console_font_size: u8,
    pub color_mode: ColorMode,
    pub sound_style: String,
    pub audio: AudioOptions,
    /// The choice of the player among the celebration families; [`Settings::win_families`] says which
    /// of them a win draws from.
    pub celebrations: CelebrationFamilies,
    /// Whether celebrations show a static frame instead of motion.
    pub reduced_motion: bool,
    /// Whether the board shows the guide panel beside it (when the terminal is wide enough).
    pub guide_panel: bool,
    /// Whether the board shows the possible moves panel beside it when the terminal is wide enough
    /// (below that width it opens as a window). An older saved value without the field loads as
    /// `true`.
    pub moves_panel: bool,
    /// Where the help window sits: centred, or docked to the right or left side. An older saved
    /// value without the field loads as centred.
    pub help_dock: DockSide,
    /// The undo mode offered in the game selection and used for the next game: `true` allows undo
    /// and redo. An older saved value without the field loads as `true`.
    pub undo_allowed: bool,
    /// Whether a new game with a fresh seed searches for a deal the solver proves winnable.
    /// An older saved value without the field loads as `false`.
    pub winnable_only: bool,
    /// Whether a forced win is played out automatically move by move. An older saved value without
    /// the field loads as `true`.
    pub auto_finish: bool,
    /// Whether `a` and a double click move a card to its best target (quick move). When off they do
    /// nothing and the moves window says why. An older saved value without the field loads as `true`.
    pub quick_move: bool,
    /// What `e` does on the board: off, semi-automatic (to the focused pile), or automatic. An
    /// older saved value without the field loads as `Automatic`.
    pub waste_key: WasteKey,
    /// Whether the no-moves-left dialog opens by itself when a game has no legal moves. An older
    /// saved value without the field loads as `true`.
    pub no_moves_dialog: bool,
    /// What a hint in play may know: the whole deal, the player's knowledge, or the rules alone.
    /// An older saved value without the field loads as the player's.
    pub hint_mode: HintMode,
    /// How many stock cards a hint with the player's knowledge remembers (1 to 24). An older
    /// saved value without the field loads as 3.
    pub stock_memory: u8,
    /// Whether the Best move action (`b`) is enabled. An older saved value without the field loads
    /// as `true`.
    pub best_move: bool,
    /// What the export of the game shows: the player view, as at the table, or the full view for
    /// a fault report. An older saved value without the field loads as `Player`.
    pub export_view: ExportView,
    /// The text format of the exported file. An older saved value without the field loads as
    /// `Json`.
    pub export_format: ExportFormat,
    /// Which halos the board draws. An older saved value without the field loads as `Full`.
    pub aura: AuraMode,
    /// Whether the board marks the places a carried run can go (`+` and the target halo). An older
    /// saved value without the field loads as `true`.
    pub target_marks: bool,
    /// Whether the game fills the whole screen. An older saved value without the field loads as
    /// `Auto`.
    pub full_screen: FullScreen,
    /// The window size requested for a console window the game owns, when windowed. An older
    /// saved value without the field loads as `Small`.
    pub window_size: WindowSize,
    /// Which pattern and palette face-down cards use.
    pub card_back: CardBack,
    /// The color of face-up cards; the suit colors adapt to it. An older saved value without the
    /// field loads as `Theme`.
    pub card_face: CardFaceTint,
    /// Color vision mode: adapts meaning tokens to a palette safe for that deficiency. An older
    /// saved value without the field loads as `Normal`.
    pub color_vision: ColorVision,
    /// Whether face-up cards use four suit colors (spades black, hearts red, diamonds blue, clubs
    /// green) in every color vision mode. An older saved value without the field loads as `false`.
    pub four_color_deck: bool,
    /// The colour of the table the cards lie on. An older saved value without the field loads as
    /// `Theme`.
    pub table_colour: TableColour,
    /// The texture of the table. An older saved value without the field loads as `Plain`.
    pub table_feel: TableFeel,
    /// The card size on the board. An older saved value without the field loads as `Auto`.
    pub card_size: CardSizeSetting,
    /// The interface scale step (`S`, `M`, `L`, `XL`). An older saved value without the field
    /// loads as `M`.
    pub interface_size: InterfaceSize,
    /// The colour of the aura. An older saved value without the field loads as `Theme`.
    pub aura_colour: AuraColour,
    /// How the aura is drawn. An older saved value without the field loads as `Halo`.
    pub aura_style: AuraStyle,
    /// How wide the aura is. An older saved value without the field loads as `Thin`.
    pub aura_size: AuraSize,
    /// The process priority asked of the system. An older saved value without the field loads as
    /// `Normal`; `--priority` overrides it for one run.
    pub process_priority: ProcessPriority,
    /// Low-vision mode: 7:1 contrast, largest fitting cards, thick aura, bold card text, wider fan
    /// steps, and raised console font size on an owned classic console. An older saved value without
    /// the field loads as `false`.
    pub low_vision: bool,
    /// Whether the first-start low-vision banner on the main menu has already been answered. An
    /// older saved value without the field loads as `false`.
    pub low_vision_offered: bool,
    /// Values saved when low-vision mode turned on so turning it off restores them. An older saved
    /// value without the field loads as `None`.
    pub low_vision_saved: Option<LowVisionBackup>,
    pub favourites: Vec<oxysol_core::Variant>,
    /// The rule options of the next game; each game reads only its own fields. An older saved
    /// value without the field loads as the default rules.
    pub game_options: oxysol_core::GameOptions,
    /// Which game-menu groups are folded. An older saved value without the field loads as empty
    /// (every family open).
    pub folded_families: Vec<GameGroup>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: Locale::EnUs,
            theme: ThemeId::Dark,
            front_style: DEFAULT_FRONT.to_owned(),
            back_style: DEFAULT_BACK.to_owned(),
            glyph_mode: GlyphMode::Unicode,
            font_confirmed: false,
            console_font: false,
            console_face: ConsoleFace::Default,
            console_font_size: 0,
            color_mode: ColorMode::Auto,
            sound_style: DEFAULT_SOUND_STYLE.to_owned(),
            audio: AudioOptions::default(),
            celebrations: CelebrationFamilies::CLASSIC,
            reduced_motion: false,
            guide_panel: true,
            moves_panel: true,
            help_dock: DockSide::Centre,
            undo_allowed: true,
            winnable_only: false,
            auto_finish: true,
            quick_move: true,
            waste_key: WasteKey::Automatic,
            no_moves_dialog: true,
            hint_mode: HintMode::Player,
            stock_memory: DEFAULT_STOCK_MEMORY,
            best_move: true,
            export_view: ExportView::Player,
            export_format: ExportFormat::Json,
            aura: AuraMode::Full,
            target_marks: true,
            full_screen: FullScreen::Auto,
            window_size: WindowSize::Small,
            card_back: CardBack::Theme,
            card_face: CardFaceTint::Theme,
            color_vision: ColorVision::Normal,
            four_color_deck: false,
            table_colour: TableColour::Theme,
            table_feel: TableFeel::Plain,
            card_size: CardSizeSetting::Auto,
            interface_size: InterfaceSize::M,
            aura_colour: AuraColour::Theme,
            aura_style: AuraStyle::Halo,
            aura_size: AuraSize::Thin,
            process_priority: ProcessPriority::Normal,
            low_vision: false,
            low_vision_offered: false,
            low_vision_saved: None,
            favourites: Vec::new(),
            game_options: oxysol_core::GameOptions::DEFAULT,
            folded_families: Vec::new(),
        }
    }
}

impl Settings {
    /// Defaults adapted to a terminal: ASCII glyphs where Unicode is not available.
    pub fn for_caps(caps: &TerminalCaps) -> Self {
        let glyph_mode = if caps.unicode {
            GlyphMode::Unicode
        } else {
            GlyphMode::Ascii
        };
        Self {
            glyph_mode,
            ..Self::default()
        }
    }

    /// The glyph mode to draw with: `Font` only when the player confirmed the oXySol font or the
    /// console shows it (`console_shows_font`), else the Unicode glyphs, so the Private Use Area
    /// code points never show as squares.
    pub fn drawn_glyph_mode(&self, console_shows_font: bool) -> GlyphMode {
        match self.glyph_mode {
            GlyphMode::Font if !self.font_confirmed && !console_shows_font => GlyphMode::Unicode,
            GlyphMode::Font | GlyphMode::Unicode | GlyphMode::Ascii => self.glyph_mode,
        }
    }

    /// The color depth to render with: the forced mode, or the detected one.
    pub fn color_depth(&self, caps: &TerminalCaps) -> ColorDepth {
        match self.color_mode {
            ColorMode::Auto => caps.color,
            ColorMode::Ansi16 => ColorDepth::Ansi16,
            ColorMode::Ansi256 => ColorDepth::Ansi256,
            ColorMode::TrueColor => ColorDepth::TrueColor,
        }
    }

    /// The waste key as it works now: `Off` whenever quick move is disabled. The board keeps this
    /// value, so nothing else has to ask the quick move switch again.
    pub const fn effective_waste_key(&self) -> WasteKey {
        if self.quick_move {
            self.waste_key
        } else {
            WasteKey::Off
        }
    }

    /// The part of the settings the audio output needs. While the sound is off the master level is 0,
    /// so nothing that plays has to look at the switch.
    pub fn audio(&self) -> AudioSettings {
        let mut audio = self.audio.clamped();
        if !audio.enabled {
            audio.master = SILENT;
        }
        AudioSettings {
            style: self.sound_style.clone(),
            audio,
        }
    }
}

#[cfg(test)]
mod audio_tests;
#[cfg(test)]
mod tests;
