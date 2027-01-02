//! Every default value of the settings, one group after another. The first start and
//! [`Settings::reset`] both read this table, and nothing else repeats a value of it.
//!
//! A new value here is for new players. When you change one, name the value it had in the reader of
//! saved settings (`settings/file.rs` or `audio/file.rs`): a save that does not name the setting
//! was made with that value and keeps it.

use super::Settings;
use super::seasons::Seasons;
use crate::audio::AudioOptions;
use crate::caps::TerminalCaps;
use crate::glyph_mode::GlyphMode;
use crate::layout::InterfaceSize;

/// Language, colours, symbols and what makes the interface easier to read.
pub(crate) mod look {
    use crate::glyph_mode::GlyphMode;
    use crate::i18n::Locale;
    use crate::layout::InterfaceSize;
    use crate::settings::{ColorMode, MousePointer};
    use crate::theme::{ColorVision, ThemeId};

    pub(crate) const LANGUAGE: Locale = Locale::EnUs;
    pub(crate) const THEME: ThemeId = ThemeId::Dark;
    /// The symbols of a terminal that shows Unicode; [`super::glyphs_for`] answers for the others.
    pub(crate) const GLYPHS: GlyphMode = GlyphMode::Unicode;
    pub(crate) const COLOR_DEPTH: ColorMode = ColorMode::Auto;
    pub(crate) const COLOR_VISION: ColorVision = ColorVision::Normal;
    pub(crate) const LOW_VISION: bool = false;
    pub(crate) const INTERFACE_SIZE: InterfaceSize = InterfaceSize::M;
    pub(crate) const REDUCED_MOTION: bool = false;
    pub(crate) const MOUSE_POINTER: MousePointer = MousePointer::System;
}

/// The cards, the table they lie on and the marks around them.
pub(crate) mod cards {
    use crate::settings::{AuraColour, AuraMode, AuraSize, AuraStyle, CardSizeSetting};
    use crate::theme::{CardBack, CardFaceTint, TableColour, TableFeel};

    pub(crate) const FRONT_STYLE: &str = "international";
    pub(crate) const BACK_STYLE: &str = "lattice";
    pub(crate) const SIZE: CardSizeSetting = CardSizeSetting::Auto;
    pub(crate) const FACE_COLOUR: CardFaceTint = CardFaceTint::Theme;
    pub(crate) const FOUR_COLOUR_DECK: bool = false;
    pub(crate) const BACK_COLOUR: CardBack = CardBack::Theme;
    pub(crate) const TABLE_COLOUR: TableColour = TableColour::Theme;
    pub(crate) const TABLE_TEXTURE: TableFeel = TableFeel::Plain;
    pub(crate) const AURA_SCOPE: AuraMode = AuraMode::Full;
    pub(crate) const AURA_STYLE: AuraStyle = AuraStyle::Halo;
    pub(crate) const AURA_COLOUR: AuraColour = AuraColour::Theme;
    pub(crate) const AURA_SIZE: AuraSize = AuraSize::Thin;
    pub(crate) const TARGET_MARKS: bool = true;
}

/// The window, the panels beside the board and the font of the classic Windows console.
pub(crate) mod screen {
    use crate::settings::{ConsoleFace, DockSide, FullScreen, WindowSize};

    pub(crate) const FULL_SCREEN: FullScreen = FullScreen::Auto;
    pub(crate) const WINDOW_SIZE: WindowSize = WindowSize::Small;
    pub(crate) const GUIDE_PANEL: bool = true;
    pub(crate) const MOVES_PANEL: bool = false;
    pub(crate) const HELP_PLACE: DockSide = DockSide::Centre;
    pub(crate) const CONSOLE_FONT: bool = false;
    pub(crate) const CONSOLE_FACE: ConsoleFace = ConsoleFace::Default;
    /// The size the console has.
    pub(crate) const CONSOLE_FONT_SIZE: u8 = 0;
}

/// Sound, music and the win celebration. While Sound is on, the music and effects are heard too.
/// A channel plays at its own level times the level of Sound; menu cues are trimmed relative to
/// board cues inside the effects channel.
pub(crate) mod sound {
    use crate::audio::{ChannelSettings, EqualizerOptions, MusicGenres};
    use crate::celebration::CelebrationFamilies;
    use crate::settings::SeasonWin;

    pub(crate) const SOUND: ChannelSettings = on_at(80);
    pub(crate) const GAME_MUSIC: ChannelSettings = on_at(40);
    pub(crate) const MENU_MUSIC: ChannelSettings = on_at(40);
    pub(crate) const WIN_MUSIC: ChannelSettings = on_at(100);
    pub(crate) const EFFECTS: ChannelSettings = on_at(100);
    /// The folder of the timbre named Soft.
    pub(crate) const TIMBRE: &str = "default";
    pub(crate) const GENRES: MusicGenres = MusicGenres::CLASSIC;
    pub(crate) const FADES_ON_WIN: bool = true;
    pub(crate) const EQUALIZER: EqualizerOptions = EqualizerOptions::FLAT;
    pub(crate) const CELEBRATIONS: CelebrationFamilies = CelebrationFamilies::CLASSIC;
    pub(crate) const SEASON_WIN: SeasonWin = SeasonWin::Season;

    const fn on_at(level: u8) -> ChannelSettings {
        ChannelSettings {
            enabled: true,
            level,
        }
    }
}

/// How a game is played and which help it gives.
pub(crate) mod play {
    use oxysol_core::HintKnowledge;

    use crate::settings::{CarryNavigation, HintMode, WasteKey, WrongDrop};

    pub(crate) const AUTO_FINISH: bool = true;
    pub(crate) const QUICK_MOVE: bool = true;
    pub(crate) const WASTE_KEY: WasteKey = WasteKey::Automatic;
    pub(crate) const WRONG_DROP: WrongDrop = WrongDrop::Back;
    pub(crate) const CARRY_NAVIGATION: CarryNavigation = CarryNavigation::TargetsOnly;
    pub(crate) const NO_MOVES_DIALOG: bool = true;
    pub(crate) const HINT_KNOWLEDGE: HintMode = HintMode::Player;
    pub(crate) const STOCK_MEMORY: u8 = HintKnowledge::DEFAULT_STOCK_MEMORY;
    pub(crate) const BEST_MOVE: bool = true;
    pub(crate) const UNDO_ALLOWED: bool = true;
    pub(crate) const WINNABLE_ONLY: bool = false;
}

/// The seasons of the year. None is on at a first start.
pub(crate) mod seasons {
    use crate::settings::seasons::{SeasonStart, SeasonsAsked};

    pub(crate) const START: SeasonStart = SeasonStart::Ask;
    pub(crate) const ASKED: SeasonsAsked = SeasonsAsked::Local;
}

/// The rules of the games. The engine owns these values, because it must not depend on the TUI.
pub(crate) mod rules {
    use oxysol_core::GameOptions;

    pub(crate) const GAME_OPTIONS: GameOptions = GameOptions::DEFAULT;
}

/// The file that `x` writes on the board.
pub(crate) mod export {
    use crate::export::{ExportFormat, ExportView};

    pub(crate) const VIEW: ExportView = ExportView::Player;
    pub(crate) const FORMAT: ExportFormat = ExportFormat::Json;
}

/// What the game asks of the computer.
pub(crate) mod computer {
    use crate::settings::ProcessPriority;

    pub(crate) const PRIORITY: ProcessPriority = ProcessPriority::Normal;
}

/// The symbols a terminal can show: ASCII where Unicode is not available.
const fn glyphs_for(caps: &TerminalCaps) -> GlyphMode {
    if caps.unicode {
        look::GLYPHS
    } else {
        GlyphMode::Ascii
    }
}

impl Settings {
    /// The settings of a first start in this terminal.
    pub fn for_caps(caps: &TerminalCaps) -> Self {
        Self {
            glyph_mode: glyphs_for(caps),
            ..Self::default()
        }
    }

    /// The settings of a first start in this terminal, with everything kept that is not a
    /// preference: the starred games, the folded groups, the answered low-vision offer, the
    /// confirmed card font, the language and low vision. Low vision that is on gets its preset
    /// anew, over the first-start values; the larger console font only where a size is set. Every
    /// season goes off and gets the default choice for its beginning, and is stored so, because a merge of the saved settings removes no key.
    #[must_use]
    pub fn reset(&self, caps: &TerminalCaps) -> Self {
        let sets_console_font = self.console_font_size != screen::CONSOLE_FONT_SIZE;
        Self {
            locale: self.locale,
            font_confirmed: self.font_confirmed,
            low_vision_offered: self.low_vision_offered,
            favourites: self.favourites.clone(),
            folded_families: self.folded_families.clone(),
            seasons: self.seasons.reset(),
            ..Self::for_caps(caps).with_low_vision(self.low_vision, sets_console_font)
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: look::LANGUAGE,
            theme: look::THEME,
            glyph_mode: look::GLYPHS,
            color_mode: look::COLOR_DEPTH,
            color_vision: look::COLOR_VISION,
            low_vision: look::LOW_VISION,
            interface_size: look::INTERFACE_SIZE,
            reduced_motion: look::REDUCED_MOTION,
            mouse_pointer: look::MOUSE_POINTER,

            front_style: cards::FRONT_STYLE.to_owned(),
            back_style: cards::BACK_STYLE.to_owned(),
            card_size: cards::SIZE,
            card_face: cards::FACE_COLOUR,
            four_color_deck: cards::FOUR_COLOUR_DECK,
            card_back: cards::BACK_COLOUR,
            table_colour: cards::TABLE_COLOUR,
            table_feel: cards::TABLE_TEXTURE,
            aura: cards::AURA_SCOPE,
            aura_style: cards::AURA_STYLE,
            aura_colour: cards::AURA_COLOUR,
            aura_size: cards::AURA_SIZE,
            target_marks: cards::TARGET_MARKS,

            full_screen: screen::FULL_SCREEN,
            window_size: screen::WINDOW_SIZE,
            guide_panel: screen::GUIDE_PANEL,
            moves_panel: screen::MOVES_PANEL,
            help_dock: screen::HELP_PLACE,
            console_font: screen::CONSOLE_FONT,
            console_face: screen::CONSOLE_FACE,
            console_font_size: screen::CONSOLE_FONT_SIZE,

            audio: AudioOptions::default(),
            sound_style: sound::TIMBRE.to_owned(),
            celebrations: sound::CELEBRATIONS,
            season_win: sound::SEASON_WIN,

            seasons: Seasons::default(),
            seasons_asked: seasons::ASKED,

            auto_finish: play::AUTO_FINISH,
            quick_move: play::QUICK_MOVE,
            waste_key: play::WASTE_KEY,
            wrong_drop: play::WRONG_DROP,
            carry_navigation: play::CARRY_NAVIGATION,
            no_moves_dialog: play::NO_MOVES_DIALOG,
            hint_mode: play::HINT_KNOWLEDGE,
            stock_memory: play::STOCK_MEMORY,
            best_move: play::BEST_MOVE,
            undo_allowed: play::UNDO_ALLOWED,
            winnable_only: play::WINNABLE_ONLY,

            game_options: rules::GAME_OPTIONS,

            export_view: export::VIEW,
            export_format: export::FORMAT,

            process_priority: computer::PRIORITY,

            font_confirmed: false,
            low_vision_offered: false,
            low_vision_saved: None,
            favourites: Vec::new(),
            folded_families: Vec::new(),
        }
    }
}

impl Default for AudioOptions {
    fn default() -> Self {
        Self {
            enabled: sound::SOUND.enabled,
            master: sound::SOUND.level,
            game_music: sound::GAME_MUSIC,
            menu_music: sound::MENU_MUSIC,
            win_music: sound::WIN_MUSIC,
            effects: sound::EFFECTS,
            genres: sound::GENRES,
            fades_on_win: sound::FADES_ON_WIN,
            equalizer: sound::EQUALIZER,
        }
    }
}

impl Default for InterfaceSize {
    fn default() -> Self {
        look::INTERFACE_SIZE
    }
}

#[cfg(test)]
#[path = "defaults_tests.rs"]
mod tests;
