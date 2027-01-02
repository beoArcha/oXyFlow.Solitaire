use super::options::Field;
use super::rules_rows;
use crate::console::{CardFontState, FontFacts};
use crate::game_ui::option_ui::option_ui;
use crate::i18n::t;
use crate::settings::TerminalKind;

fn window_size_key(facts: FontFacts) -> &'static str {
    match facts.terminal {
        TerminalKind::WindowsTerminal | TerminalKind::Linux | TerminalKind::MacOs => {
            "settings.desc.window_size_terminal"
        }
        TerminalKind::ClassicConsole if !facts.owns_window => "settings.desc.window_size_not_owned",
        TerminalKind::ClassicConsole if facts.full_screen_active => {
            "settings.desc.window_size_full_screen"
        }
        TerminalKind::ClassicConsole => Field::WindowSize.description_key(),
    }
}

/// The sentence for the console font row: what to do in Windows Terminal, in another terminal and
/// when the font is missing or refused.
fn console_font_key(facts: FontFacts) -> &'static str {
    match facts.terminal {
        TerminalKind::WindowsTerminal => "settings.desc.console_font_wt",
        TerminalKind::ClassicConsole | TerminalKind::Linux | TerminalKind::MacOs => {
            match facts.card_font {
                CardFontState::Unavailable => "settings.desc.console_font_other",
                CardFontState::NotRegistered => "settings.desc.console_font_missing",
                CardFontState::Refused => "settings.desc.console_font_refused",
                CardFontState::Off | CardFontState::Active => Field::ConsoleFont.description_key(),
            }
        }
    }
}

fn low_vision_key(facts: FontFacts) -> &'static str {
    match facts.terminal {
        TerminalKind::ClassicConsole if facts.owns_window => "settings.desc.low_vision_console",
        TerminalKind::WindowsTerminal => "settings.desc.low_vision_wt",
        TerminalKind::ClassicConsole | TerminalKind::Linux | TerminalKind::MacOs => {
            Field::LowVision.description_key()
        }
    }
}

impl Field {
    /// The sentence that explains the row when it is focused.
    pub fn describe(self, facts: FontFacts) -> String {
        let key = match self {
            Field::Season(season) => return season.describe(),
            Field::GameOption(option) => return rules_rows::option_description(option),
            Field::WinnableOnly => return rules_rows::winnable_description(),
            Field::LowVision => low_vision_key(facts),
            Field::ConsoleFont => console_font_key(facts),
            Field::Font(font) => font.description_key_for(facts),
            Field::WindowSize => window_size_key(facts),
            Field::Aid(..)
            | Field::Sound(..)
            | Field::Language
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
            | Field::Colors
            | Field::CardSize
            | Field::InterfaceSize
            | Field::MousePointer
            | Field::ReducedMotion
            | Field::AuraColour
            | Field::AuraStyle
            | Field::AuraSize
            | Field::Priority
            | Field::WrongDrop
            | Field::CarryNavigation
            | Field::ExportView
            | Field::ExportFormat
            | Field::FullScreen
            | Field::ResetAll
            | Field::ClearHistory => self.description_key(),
        };
        t(key).into_owned()
    }

    /// Localization key of the sentence that explains the row when it is focused.
    pub const fn description_key(self) -> &'static str {
        match self {
            Field::Aid(aid) => aid.description_key(),
            Field::Sound(sound) => sound.description_key(),
            Field::GameOption(option) => option_ui(option).description_key,
            Field::Font(font) => font.description_key(),
            Field::Season(season) => season.description_key(),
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
            Field::Colors => "settings.desc.colors",
            Field::CardSize => "settings.desc.card_size",
            Field::InterfaceSize => "settings.desc.interface_size",
            Field::MousePointer => "settings.desc.mouse_pointer",
            Field::ReducedMotion => "settings.desc.reduced_motion",
            Field::AuraColour => "settings.desc.aura_colour",
            Field::AuraStyle => "settings.desc.aura_style",
            Field::AuraSize => "settings.desc.aura_size",
            Field::Priority => "settings.desc.priority",
            Field::WinnableOnly => "settings.desc.winnable_only",
            Field::WrongDrop => "settings.desc.wrong_drop",
            Field::CarryNavigation => "settings.desc.carry_navigation",
            Field::ExportView => "settings.desc.export_view",
            Field::ExportFormat => "settings.desc.export_format",
            Field::FullScreen => "settings.desc.full_screen",
            Field::WindowSize => "settings.desc.window_size",
            Field::ResetAll => "settings.desc.reset_all",
            Field::ClearHistory => "settings.desc.clear_history",
        }
    }
}
