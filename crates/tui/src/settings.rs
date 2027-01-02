//! Player settings. Stored through `Storage` as one value. Every default value stands in
//! `defaults`; what a save without a field loads as is decided by its reader in `file`, so an
//! older save keeps loading after the struct grows.

use serde::{Deserialize, Serialize};

mod aids;
mod card_size;
mod carry_navigation;
mod celebration;
mod console_face;
pub(crate) mod defaults;
mod dock;
mod file;
mod full_screen;
mod hint_mode;
mod interface;
mod low_vision;
mod modes;
mod priority;
pub mod seasons;
mod sound_field;
mod waste_key;
mod window_size;
mod wrong_drop;
pub use crate::celebration::CelebrationFamilies;
pub(crate) use crate::celebration::CelebrationFamily;
pub use crate::glyph_mode::GlyphMode;
pub use crate::theme::TableColour;
pub use crate::theme::card_back::CardBack;
pub use crate::theme::card_face::CardFaceTint;
pub use crate::theme::color_vision::ColorVision;
pub use crate::theme::table_feel::TableFeel;
pub(crate) use aids::{Aid, AidBlocker, Aids};
pub use card_size::CardSizeSetting;
pub(crate) use card_size::{Zoom, Zoomed, step as zoom_step};
pub use carry_navigation::CarryNavigation;
pub use celebration::{CelebrationChoice, SeasonWin};
pub(crate) use console_face::{CONSOLE_FONT_SIZES, ConsoleFace};
pub use dock::DockSide;
pub use full_screen::TerminalKind;
pub(crate) use full_screen::{Decision, FullScreen, decide};
pub use hint_mode::HintMode;
pub(crate) use hint_mode::{clamp_stock_memory, step_stock_memory};
pub(crate) use interface::{AuraColour, AuraStyle};
pub use interface::{AuraSize, InterfaceSize};
#[cfg(test)]
pub(crate) use low_vision::LOW_VISION_MIN_FONT_SIZE;
pub(crate) use low_vision::LowVisionBackup;
pub(crate) use modes::{AuraMode, MousePointer};
pub use modes::{ColorMode, GameGroup};
pub use priority::ProcessPriority;
pub(crate) use sound_field::{SoundField, SoundSlider};
pub use waste_key::WasteKey;
pub(crate) use waste_key::{
    QUICK_ACTION_KEY, QUICK_FOUNDATION_ACTION_KEY, QUICK_GUIDE_KEY, QUICK_MOVES_KEY,
    QUICK_RULES_KEY, WASTE_QUICK_RULES_KEY,
};
pub(crate) use window_size::WindowSize;
pub(crate) use wrong_drop::WrongDrop;

use crate::audio::{AudioOptions, AudioSettings, SILENT};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::export::{ExportFormat, ExportView};
use crate::i18n::Locale;
use crate::theme::ThemeId;
use file::SettingsFile;
use seasons::{Seasons, SeasonsAsked};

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
    /// are drawn.
    pub font_confirmed: bool,
    /// Whether the classic Windows console is asked to use the oXySol font ("Use the oXySol font in
    /// this console").
    pub console_font: bool,
    /// The font face asked of the classic Windows console.
    pub console_face: ConsoleFace,
    /// The font height in pixels asked of the classic Windows console; `0` is the size it had.
    pub console_font_size: u8,
    pub color_mode: ColorMode,
    pub sound_style: String,
    pub audio: AudioOptions,
    /// The player's own choice among the classic celebration families; [`Settings::win_families`]
    /// says which families a win draws from.
    pub celebrations: CelebrationFamilies,
    /// The choice among the celebration families while at least one season with wins is on.
    /// Always serialized so multi-window merges overwrite an earlier value when the last such
    /// season goes off.
    pub season_win: SeasonWin,
    /// Whether celebrations show a static frame instead of motion.
    pub reduced_motion: bool,
    /// Which seasons are on. They lie over the look of the player only in the running application;
    /// a save holds the values of the player.
    pub seasons: Seasons,
    /// Which seasons the game asks about when they begin.
    pub seasons_asked: SeasonsAsked,
    /// Whether the board shows the guide panel beside it (when the terminal is wide enough).
    pub guide_panel: bool,
    /// Whether the board shows the possible moves panel beside it when the terminal is wide enough
    /// (below that width it opens as a window).
    pub moves_panel: bool,
    /// Where the help window sits: centred, or docked to the right or left side.
    pub help_dock: DockSide,
    /// The undo mode offered in the game selection and used for the next game: `true` allows undo
    /// and redo.
    pub undo_allowed: bool,
    /// Whether a new game with a fresh seed searches for a deal the solver proves winnable.
    pub winnable_only: bool,
    /// Whether a forced win is played out automatically move by move.
    pub auto_finish: bool,
    /// Whether `a` and a double click move a card to its best target (quick move). When off they do
    /// nothing and the moves window says why.
    pub quick_move: bool,
    /// What `e` does on the board: off, semi-automatic (to the focused pile), or automatic.
    pub waste_key: WasteKey,
    /// Where a dragged card goes when it is let go where it may not lie.
    pub wrong_drop: WrongDrop,
    /// How `Left`, `Right`, `Tab` and `Shift+Tab` move while a card or pair is carried.
    pub carry_navigation: CarryNavigation,
    /// Whether the no-moves-left dialog opens by itself when a game has no legal moves.
    pub no_moves_dialog: bool,
    /// What a hint in play may know: the whole deal, the player's knowledge, or the rules alone.
    pub hint_mode: HintMode,
    /// How many stock cards a hint with the player's knowledge remembers (1 to 24).
    pub stock_memory: u8,
    /// Whether the Best move action (`b`) is enabled.
    pub best_move: bool,
    /// What the export of the game shows: the player view, as at the table, or the full view for
    /// a fault report.
    pub export_view: ExportView,
    /// The text format of the exported file.
    pub export_format: ExportFormat,
    /// Which halos the board draws.
    pub aura: AuraMode,
    /// Whether the board marks the places a carried run can go (`+` and the target halo).
    pub target_marks: bool,
    /// Whether the game fills the whole screen.
    pub full_screen: FullScreen,
    /// The window size requested for a console window the game owns, when windowed.
    pub window_size: WindowSize,
    /// Which pattern and palette face-down cards use.
    pub card_back: CardBack,
    /// The color of face-up cards; the suit colors adapt to it.
    pub card_face: CardFaceTint,
    /// Color vision mode: adapts meaning tokens to a palette safe for that deficiency.
    pub color_vision: ColorVision,
    /// Whether face-up cards use four suit colors (spades black, hearts red, diamonds blue, clubs
    /// green) in every color vision mode.
    pub four_color_deck: bool,
    /// The colour of the table the cards lie on.
    pub table_colour: TableColour,
    /// The texture of the table.
    pub table_feel: TableFeel,
    /// The card size on the board.
    pub card_size: CardSizeSetting,
    /// The interface scale step (`S`, `M`, `L`, `XL`).
    pub interface_size: InterfaceSize,
    /// Whether the pointer is the terminal's or a block drawn on the cell under the mouse.
    pub mouse_pointer: MousePointer,
    /// The colour of the aura.
    pub aura_colour: AuraColour,
    /// How the aura is drawn.
    pub aura_style: AuraStyle,
    /// How wide the aura is.
    pub aura_size: AuraSize,
    /// The process priority asked of the system; `--priority` overrides it for one run.
    pub process_priority: ProcessPriority,
    /// Low-vision mode: 7:1 contrast, largest fitting cards, thick aura, bold card text, wider fan
    /// steps, and raised console font size on an owned classic console.
    pub low_vision: bool,
    /// Whether the first-start low-vision banner on the main menu has already been answered.
    pub low_vision_offered: bool,
    /// Values saved when low-vision mode turned on so turning it off restores them.
    pub low_vision_saved: Option<LowVisionBackup>,
    pub favourites: Vec<oxysol_core::Variant>,
    /// The rule options of the next game; each game reads only its own fields.
    pub game_options: oxysol_core::GameOptions,
    /// Which game-menu groups are folded; a family that is not here is open.
    pub folded_families: Vec<GameGroup>,
}

impl Settings {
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
