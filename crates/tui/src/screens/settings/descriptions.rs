use super::options::Field;
use super::sound_rows;
use crate::app::{CardFontState, FontFacts};
use crate::i18n::t;
use crate::settings::TerminalKind;

fn window_size_key(facts: FontFacts) -> &'static str {
    if facts.terminal != TerminalKind::ClassicConsole {
        "settings.desc.window_size_terminal"
    } else if !facts.owns_window {
        "settings.desc.window_size_not_owned"
    } else if facts.full_screen_active {
        "settings.desc.window_size_full_screen"
    } else {
        "settings.desc.window_size"
    }
}

/// The sentence for the console font row: what to do in Windows Terminal, in another terminal and
/// when the font is missing or refused.
fn console_font_key(facts: FontFacts) -> &'static str {
    match (facts.card_font, facts.terminal) {
        (_, TerminalKind::WindowsTerminal) => "settings.desc.console_font_wt",
        (CardFontState::Unavailable, _) => "settings.desc.console_font_other",
        (CardFontState::NotRegistered, _) => "settings.desc.console_font_missing",
        (CardFontState::Refused, _) => "settings.desc.console_font_refused",
        _ => "settings.desc.console_font",
    }
}

/// The sentence for the font face and font size rows: only the classic console lets the game change
/// the font; elsewhere the rows say that the terminal draws its font and why the game cannot.
fn font_row_key(field: Field, facts: FontFacts) -> &'static str {
    match (field, facts.terminal, facts.card_font, facts.face) {
        (_, TerminalKind::WindowsTerminal, _, _) => "settings.desc.font_terminal_wt",
        (_, TerminalKind::Linux | TerminalKind::MacOs, _, _) => "settings.desc.font_terminal_other",
        (Field::FontFace, _, CardFontState::Active, _) => "settings.desc.font_face_card",
        (Field::FontFace, _, _, CardFontState::NotRegistered) => "settings.desc.font_face_missing",
        (Field::FontFace, _, _, CardFontState::Refused) => "settings.desc.font_face_refused",
        (Field::FontFace, ..) => "settings.desc.font_face",
        _ => "settings.desc.font_size",
    }
}

fn low_vision_key(facts: FontFacts) -> &'static str {
    match facts.terminal {
        TerminalKind::ClassicConsole if facts.owns_window => "settings.desc.low_vision_console",
        TerminalKind::WindowsTerminal => "settings.desc.low_vision_wt",
        _ => "settings.desc.low_vision_other",
    }
}

impl Field {
    /// The sentence that explains the row when it is focused. The console font row says what to do
    /// in Windows Terminal, in another terminal and when the font is missing or refused.
    pub fn describe(self, facts: FontFacts) -> String {
        match self {
            Field::LowVision => t(low_vision_key(facts)).into_owned(),
            Field::ConsoleFont => t(console_font_key(facts)).into_owned(),
            Field::FontFace | Field::FontSize => t(font_row_key(self, facts)).into_owned(),
            Field::WindowSize => t(window_size_key(facts)).into_owned(),
            _ => t(self.description_key()).into_owned(),
        }
    }

    /// Localization key of the sentence that explains the row when it is focused.
    pub fn description_key(self) -> &'static str {
        if let Some(aid) = self.aid() {
            return aid.description_key();
        }
        if let Some(key) = sound_rows::description_key(self) {
            return key;
        }
        match self {
            Field::Language => "settings.desc.language",
            Field::LowVision => "settings.desc.low_vision_other",
            Field::Theme => "settings.desc.theme",
            Field::ColorVision => "settings.desc.color_vision",
            Field::CardBack => "settings.desc.card_back",
            Field::CardFace => "settings.desc.card_face",
            Field::FourColorDeck => "settings.desc.four_color_deck",
            Field::TableColour => "settings.desc.table_colour",
            Field::TableFeel => "settings.desc.table_feel",
            Field::FrontStyle => "settings.desc.front_style",
            Field::BackStyle => "settings.desc.back_style",
            Field::Glyphs => "settings.desc.glyphs",
            Field::ConsoleFont => "settings.desc.console_font",
            Field::FontFace => "settings.desc.font_face",
            Field::FontSize => "settings.desc.font_size",
            Field::Colors => "settings.desc.colors",
            Field::CardSize => "settings.desc.card_size",
            Field::InterfaceSize => "settings.desc.interface_size",
            Field::ReducedMotion => "settings.desc.reduced_motion",
            Field::AuraColour => "settings.desc.aura_colour",
            Field::AuraStyle => "settings.desc.aura_style",
            Field::AuraSize => "settings.desc.aura_size",
            Field::Priority => "settings.desc.priority",
            Field::FullScreen => "settings.desc.full_screen",
            Field::WindowSize => "settings.desc.window_size",
            Field::KlondikePasses => "settings.desc.klondike_passes",
            Field::KlondikeEmptyColumn => "settings.desc.klondike_empty_column",
            Field::SpiderDeal => "settings.desc.spider_deal",
            Field::FreeCellCells => "settings.desc.freecell_cells",
            Field::GolfWrap => "settings.desc.golf_wrap",
            Field::GolfKingStops => "settings.desc.golf_king_stops",
            Field::TriPeaksWrap => "settings.desc.tripeaks_wrap",
            Field::ClearHistory => "settings.desc.clear_history",
            _ => "settings.desc.language",
        }
    }
}
