//! The values of the two Valentine's Day themes.

use ratatui::style::Color;

use crate::theme::Palette;
use crate::theme::palette::swatch;

pub(super) fn expected_rose_garden() -> Palette {
    Palette {
        background: swatch(255, 238, 242, Color::White),
        surface: swatch(255, 250, 251, Color::White),
        text: swatch(58, 20, 38, Color::Black),
        text_muted: swatch(116, 74, 90, Color::DarkGray),
        accent: swatch(168, 22, 84, Color::Magenta),
        border: swatch(168, 116, 136, Color::DarkGray),
        border_focus: swatch(28, 88, 60, Color::DarkGray),
        focus_fg: swatch(255, 255, 255, Color::Black),
        focus_bg: swatch(34, 96, 66, Color::LightGreen),
        error: swatch(170, 44, 8, Color::Red),
        success: swatch(20, 104, 62, Color::Blue),
        table: swatch(156, 58, 92, Color::Black),
        table_text: swatch(255, 246, 248, Color::White),
        slot: swatch(248, 206, 218, Color::White),
        card_face: swatch(255, 255, 255, Color::White),
        card_back: swatch(206, 236, 198, Color::Green),
        card_back_mark: swatch(28, 84, 56, Color::Black),
        card_red: swatch(186, 16, 30, Color::Red),
        card_black: swatch(44, 18, 32, Color::Black),
        target: swatch(255, 228, 122, Color::Yellow),
        selection: swatch(172, 240, 255, Color::LightCyan),
        hint: swatch(255, 204, 158, Color::LightYellow),
        aura_focus: swatch(255, 244, 190, Color::LightYellow),
        aura_carry: swatch(206, 248, 255, Color::LightCyan),
        field_edge: false,
    }
}

pub(super) fn expected_chocolate_box() -> Palette {
    Palette {
        background: swatch(28, 17, 13, Color::Black),
        surface: swatch(50, 32, 26, Color::Black),
        text: swatch(255, 241, 230, Color::White),
        text_muted: swatch(214, 186, 172, Color::Gray),
        accent: swatch(255, 160, 186, Color::LightMagenta),
        border: swatch(164, 124, 106, Color::Gray),
        border_focus: swatch(255, 186, 206, Color::LightMagenta),
        focus_fg: swatch(44, 14, 24, Color::Black),
        focus_bg: swatch(255, 186, 206, Color::LightMagenta),
        error: swatch(255, 150, 112, Color::LightRed),
        success: swatch(162, 224, 158, Color::LightGreen),
        table: swatch(82, 48, 34, Color::Black),
        table_text: swatch(255, 243, 232, Color::White),
        slot: swatch(218, 174, 150, Color::Gray),
        card_face: swatch(255, 250, 242, Color::White),
        card_back: swatch(240, 142, 172, Color::LightMagenta),
        card_back_mark: swatch(60, 16, 32, Color::Black),
        card_red: swatch(186, 18, 30, Color::Red),
        card_black: swatch(44, 24, 18, Color::Black),
        target: swatch(255, 218, 122, Color::LightYellow),
        selection: swatch(150, 232, 240, Color::LightCyan),
        hint: swatch(218, 192, 255, Color::LightBlue),
        aura_focus: swatch(255, 238, 184, Color::LightYellow),
        aura_carry: swatch(196, 244, 250, Color::LightCyan),
        field_edge: true,
    }
}
