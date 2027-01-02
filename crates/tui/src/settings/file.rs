use oxysol_core::{GameOptions, Variant};
use serde::Deserialize;

use super::seasons::{Seasons, SeasonsAsked};
use super::{
    AuraColour, AuraMode, AuraSize, AuraStyle, CardBack, CardFaceTint, CardSizeSetting,
    CarryNavigation, CelebrationFamilies, ColorMode, ColorVision, ConsoleFace, DockSide,
    FullScreen, GameGroup, GlyphMode, HintMode, InterfaceSize, LowVisionBackup, MousePointer,
    ProcessPriority, SeasonWin, Settings, TableColour, TableFeel, WasteKey, WindowSize, WrongDrop,
    clamp_stock_memory,
};
use crate::audio::AudioOptions;
use crate::caps::TerminalCaps;
use crate::export::{ExportFormat, ExportView};
use crate::i18n::Locale;
use crate::theme::ThemeId;

/// The possible moves panel of a save that does not name it. Such saves come from versions that
/// opened the panel by default; this is not the default of a new player.
const MOVES_PANEL_BEFORE: bool = true;

/// On-disk representation. A field a save does not name takes the value the game used when the save
/// was made: the default, or a value named here or in `audio/file.rs` where the default has changed
/// since. The three legacy audio fields exist only while loading an old file.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct SettingsFile {
    locale: Option<Locale>,
    theme: Option<ThemeId>,
    front_style: Option<String>,
    back_style: Option<String>,
    glyph_mode: Option<GlyphMode>,
    font_confirmed: Option<bool>,
    console_font: Option<bool>,
    console_face: Option<ConsoleFace>,
    console_font_size: Option<u8>,
    color_mode: Option<ColorMode>,
    sound_style: Option<String>,
    audio: Option<AudioOptions>,
    volume: Option<u8>,
    cues: Option<bool>,
    music: Option<bool>,
    guide_panel: Option<bool>,
    moves_panel: Option<bool>,
    help_dock: Option<DockSide>,
    undo_allowed: Option<bool>,
    winnable_only: Option<bool>,
    auto_finish: Option<bool>,
    quick_move: Option<bool>,
    waste_key: Option<WasteKey>,
    wrong_drop: Option<WrongDrop>,
    carry_navigation: Option<CarryNavigation>,
    no_moves_dialog: Option<bool>,
    hint_mode: Option<HintMode>,
    stock_memory: Option<u8>,
    best_move: Option<bool>,
    export_view: Option<ExportView>,
    export_format: Option<ExportFormat>,
    aura: Option<AuraMode>,
    target_marks: Option<bool>,
    full_screen: Option<FullScreen>,
    window_size: Option<WindowSize>,
    card_back: Option<CardBack>,
    card_face: Option<CardFaceTint>,
    color_vision: Option<ColorVision>,
    four_color_deck: Option<bool>,
    table_colour: Option<TableColour>,
    table_feel: Option<TableFeel>,
    card_size: Option<CardSizeSetting>,
    interface_size: Option<InterfaceSize>,
    mouse_pointer: Option<MousePointer>,
    aura_colour: Option<AuraColour>,
    aura_style: Option<AuraStyle>,
    aura_size: Option<AuraSize>,
    process_priority: Option<ProcessPriority>,
    low_vision: Option<bool>,
    low_vision_offered: Option<bool>,
    low_vision_saved: Option<Option<LowVisionBackup>>,
    favourites: Option<Vec<Variant>>,
    game_options: Option<GameOptions>,
    folded_families: Option<Vec<GameGroup>>,
    celebrations: Option<CelebrationFamilies>,
    season_win: Option<SeasonWin>,
    reduced_motion: Option<bool>,
    seasons: Option<Seasons>,
    seasons_asked: Option<SeasonsAsked>,
}

impl Settings {
    /// The settings of a player whose version stored none because they never changed one: the
    /// values that version used, with the symbols this terminal can show.
    pub(crate) fn for_upgrade(caps: &TerminalCaps) -> Self {
        Self {
            glyph_mode: Self::for_caps(caps).glyph_mode,
            ..SettingsFile::default().into()
        }
    }
}

impl From<SettingsFile> for Settings {
    fn from(file: SettingsFile) -> Self {
        let defaults = Self::default();
        let audio = file
            .audio
            .unwrap_or_else(|| AudioOptions::from_legacy(file.volume, file.cues, file.music));
        Self {
            locale: file.locale.unwrap_or(defaults.locale),
            theme: file.theme.unwrap_or(defaults.theme),
            front_style: file.front_style.unwrap_or(defaults.front_style),
            back_style: file.back_style.unwrap_or(defaults.back_style),
            glyph_mode: file.glyph_mode.unwrap_or(defaults.glyph_mode),
            font_confirmed: file.font_confirmed.unwrap_or(defaults.font_confirmed),
            console_font: file.console_font.unwrap_or(defaults.console_font),
            console_face: file.console_face.unwrap_or(defaults.console_face),
            console_font_size: file.console_font_size.unwrap_or(defaults.console_font_size),
            color_mode: file.color_mode.unwrap_or(defaults.color_mode),
            sound_style: file.sound_style.unwrap_or(defaults.sound_style),
            audio,
            guide_panel: file.guide_panel.unwrap_or(defaults.guide_panel),
            moves_panel: file.moves_panel.unwrap_or(MOVES_PANEL_BEFORE),
            help_dock: file.help_dock.unwrap_or(defaults.help_dock),
            undo_allowed: file.undo_allowed.unwrap_or(defaults.undo_allowed),
            winnable_only: file.winnable_only.unwrap_or(defaults.winnable_only),
            auto_finish: file.auto_finish.unwrap_or(defaults.auto_finish),
            quick_move: file.quick_move.unwrap_or(defaults.quick_move),
            waste_key: file.waste_key.unwrap_or(defaults.waste_key),
            wrong_drop: file.wrong_drop.unwrap_or(defaults.wrong_drop),
            carry_navigation: file.carry_navigation.unwrap_or(defaults.carry_navigation),
            no_moves_dialog: file.no_moves_dialog.unwrap_or(defaults.no_moves_dialog),
            hint_mode: file.hint_mode.unwrap_or(defaults.hint_mode),
            stock_memory: file
                .stock_memory
                .map(clamp_stock_memory)
                .unwrap_or(defaults.stock_memory),
            best_move: file.best_move.unwrap_or(defaults.best_move),
            export_view: file.export_view.unwrap_or(defaults.export_view),
            export_format: file.export_format.unwrap_or(defaults.export_format),
            aura: file.aura.unwrap_or(defaults.aura),
            target_marks: file.target_marks.unwrap_or(defaults.target_marks),
            full_screen: file.full_screen.unwrap_or(defaults.full_screen),
            window_size: file.window_size.unwrap_or(defaults.window_size),
            card_back: file.card_back.unwrap_or(defaults.card_back),
            card_face: file.card_face.unwrap_or(defaults.card_face),
            color_vision: file.color_vision.unwrap_or(defaults.color_vision),
            four_color_deck: file.four_color_deck.unwrap_or(defaults.four_color_deck),
            table_colour: file.table_colour.unwrap_or(defaults.table_colour),
            table_feel: file.table_feel.unwrap_or(defaults.table_feel),
            card_size: file.card_size.unwrap_or(defaults.card_size),
            interface_size: file.interface_size.unwrap_or(defaults.interface_size),
            mouse_pointer: file.mouse_pointer.unwrap_or(defaults.mouse_pointer),
            aura_colour: file.aura_colour.unwrap_or(defaults.aura_colour),
            aura_style: file.aura_style.unwrap_or(defaults.aura_style),
            aura_size: file.aura_size.unwrap_or(defaults.aura_size),
            process_priority: file.process_priority.unwrap_or(defaults.process_priority),
            low_vision: file.low_vision.unwrap_or(defaults.low_vision),
            low_vision_offered: file
                .low_vision_offered
                .unwrap_or(defaults.low_vision_offered),
            low_vision_saved: file.low_vision_saved.unwrap_or(defaults.low_vision_saved),
            favourites: file.favourites.unwrap_or(defaults.favourites),
            game_options: file.game_options.unwrap_or(defaults.game_options),
            folded_families: file.folded_families.unwrap_or(defaults.folded_families),
            celebrations: file.celebrations.unwrap_or(defaults.celebrations),
            season_win: file.season_win.unwrap_or(defaults.season_win),
            reduced_motion: file.reduced_motion.unwrap_or(defaults.reduced_motion),
            seasons: file.seasons.unwrap_or(defaults.seasons),
            seasons_asked: file.seasons_asked.unwrap_or(defaults.seasons_asked),
        }
    }
}
