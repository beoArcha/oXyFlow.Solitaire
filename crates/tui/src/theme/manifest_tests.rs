use ratatui::style::Color;

use super::manifest::{builtin_toml, parse_palette, validate_contrast};
use super::palette::swatch;
use super::{Palette, Theme, ThemeError, ThemeId, Token, UserTheme};
use crate::caps::ColorDepth;
use crate::settings::{CardBack, ColorVision, TableColour};

mod valentines_day;

use valentines_day::{expected_chocolate_box, expected_rose_garden};

fn expected_dark() -> Palette {
    Palette {
        background: swatch(24, 28, 38, Color::Black),
        surface: swatch(36, 42, 58, Color::Black),
        text: swatch(232, 236, 244, Color::White),
        text_muted: swatch(184, 194, 214, Color::Gray),
        accent: swatch(140, 190, 255, Color::LightCyan),
        border: swatch(110, 122, 150, Color::Gray),
        border_focus: swatch(255, 214, 102, Color::LightYellow),
        focus_fg: swatch(20, 24, 32, Color::Black),
        focus_bg: swatch(255, 214, 102, Color::LightYellow),
        error: swatch(255, 160, 150, Color::LightRed),
        success: swatch(150, 230, 160, Color::LightGreen),
        table: swatch(40, 120, 80, Color::Black),
        table_text: swatch(236, 246, 240, Color::White),
        slot: swatch(170, 220, 190, Color::LightGreen),
        card_face: swatch(250, 250, 244, Color::White),
        card_back: swatch(184, 208, 248, Color::White),
        card_back_mark: swatch(16, 20, 40, Color::Black),
        card_red: swatch(166, 20, 20, Color::Red),
        card_black: swatch(16, 16, 20, Color::Black),
        target: swatch(255, 214, 102, Color::LightYellow),
        selection: swatch(150, 220, 255, Color::LightCyan),
        hint: swatch(255, 196, 110, Color::LightYellow),
        aura_focus: swatch(255, 246, 184, Color::LightYellow),
        aura_carry: swatch(210, 244, 255, Color::LightCyan),
        field_edge: false,
    }
}

fn expected_light() -> Palette {
    Palette {
        background: swatch(244, 246, 248, Color::White),
        surface: swatch(255, 255, 255, Color::White),
        text: swatch(24, 28, 36, Color::Black),
        text_muted: swatch(96, 104, 116, Color::DarkGray),
        accent: swatch(18, 76, 160, Color::Blue),
        border: swatch(140, 146, 158, Color::DarkGray),
        border_focus: swatch(0, 12, 40, Color::Black),
        focus_fg: swatch(255, 255, 255, Color::White),
        focus_bg: swatch(28, 92, 196, Color::Blue),
        error: swatch(180, 24, 24, Color::Red),
        success: swatch(20, 116, 48, Color::Blue),
        table: swatch(32, 114, 70, Color::Black),
        table_text: swatch(245, 252, 248, Color::White),
        slot: swatch(200, 230, 210, Color::LightGreen),
        card_face: swatch(255, 255, 255, Color::White),
        card_back: swatch(0, 14, 46, Color::Blue),
        card_back_mark: swatch(230, 240, 255, Color::White),
        card_red: swatch(176, 24, 24, Color::Red),
        card_black: swatch(20, 20, 24, Color::Black),
        target: swatch(255, 214, 102, Color::Yellow),
        selection: swatch(80, 200, 255, Color::LightCyan),
        hint: swatch(255, 186, 70, Color::LightYellow),
        aura_focus: swatch(255, 236, 140, Color::Yellow),
        aura_carry: swatch(172, 240, 255, Color::LightCyan),
        field_edge: false,
    }
}

fn expected_high_contrast() -> Palette {
    Palette {
        background: swatch(0, 0, 0, Color::Black),
        surface: swatch(16, 16, 16, Color::Black),
        text: swatch(255, 255, 255, Color::White),
        text_muted: swatch(255, 255, 255, Color::White),
        accent: swatch(0, 255, 255, Color::Cyan),
        border: swatch(255, 255, 255, Color::White),
        border_focus: swatch(255, 255, 0, Color::Yellow),
        focus_fg: swatch(0, 0, 0, Color::Black),
        focus_bg: swatch(255, 255, 0, Color::Yellow),
        error: swatch(255, 128, 128, Color::LightMagenta),
        success: swatch(0, 255, 0, Color::LightGreen),
        table: swatch(0, 0, 0, Color::Black),
        table_text: swatch(255, 255, 255, Color::White),
        slot: swatch(255, 255, 255, Color::White),
        card_face: swatch(255, 255, 255, Color::White),
        card_back: swatch(0, 160, 255, Color::LightCyan),
        card_back_mark: swatch(0, 0, 0, Color::Black),
        card_red: swatch(160, 0, 0, Color::Red),
        card_black: swatch(0, 0, 0, Color::Black),
        target: swatch(0, 255, 0, Color::LightGreen),
        selection: swatch(0, 255, 255, Color::LightCyan),
        hint: swatch(255, 255, 0, Color::LightYellow),
        aura_focus: swatch(255, 255, 0, Color::Yellow),
        aura_carry: swatch(0, 255, 255, Color::LightCyan),
        field_edge: true,
    }
}

fn expected_monokai() -> Palette {
    Palette {
        background: swatch(39, 40, 34, Color::Black),
        surface: swatch(46, 47, 39, Color::Black),
        text: swatch(248, 248, 242, Color::White),
        text_muted: swatch(185, 182, 164, Color::Gray),
        accent: swatch(102, 217, 239, Color::LightCyan),
        border: swatch(130, 126, 105, Color::Gray),
        border_focus: swatch(230, 219, 116, Color::LightYellow),
        focus_fg: swatch(39, 40, 34, Color::Black),
        focus_bg: swatch(230, 219, 116, Color::LightYellow),
        error: swatch(255, 110, 150, Color::LightRed),
        success: swatch(166, 226, 46, Color::LightGreen),
        table: swatch(46, 128, 70, Color::Black),
        table_text: swatch(255, 255, 255, Color::White),
        slot: swatch(166, 226, 46, Color::LightGreen),
        card_face: swatch(248, 248, 242, Color::White),
        card_back: swatch(30, 31, 26, Color::DarkGray),
        card_back_mark: swatch(230, 219, 116, Color::LightYellow),
        card_red: swatch(180, 24, 48, Color::Red),
        card_black: swatch(39, 40, 34, Color::Black),
        target: swatch(230, 219, 116, Color::LightYellow),
        selection: swatch(118, 224, 244, Color::LightCyan),
        hint: swatch(255, 198, 70, Color::LightYellow),
        aura_focus: swatch(255, 255, 180, Color::LightYellow),
        aura_carry: swatch(210, 255, 255, Color::LightCyan),
        field_edge: false,
    }
}

fn expected_dracula() -> Palette {
    Palette {
        background: swatch(40, 42, 54, Color::Black),
        surface: swatch(68, 71, 90, Color::Black),
        text: swatch(248, 248, 242, Color::White),
        text_muted: swatch(190, 195, 225, Color::Gray),
        accent: swatch(139, 233, 253, Color::LightCyan),
        border: swatch(155, 165, 205, Color::Gray),
        border_focus: swatch(241, 250, 140, Color::LightYellow),
        focus_fg: swatch(40, 42, 54, Color::Black),
        focus_bg: swatch(241, 250, 140, Color::LightYellow),
        error: swatch(255, 155, 155, Color::LightRed),
        success: swatch(80, 250, 123, Color::LightGreen),
        table: swatch(40, 130, 94, Color::Black),
        table_text: swatch(255, 255, 255, Color::White),
        slot: swatch(140, 245, 180, Color::LightGreen),
        card_face: swatch(248, 248, 242, Color::White),
        card_back: swatch(30, 32, 42, Color::Blue),
        card_back_mark: swatch(139, 233, 253, Color::White),
        card_red: swatch(185, 25, 30, Color::Red),
        card_black: swatch(40, 42, 54, Color::Black),
        target: swatch(80, 250, 123, Color::LightGreen),
        selection: swatch(139, 233, 253, Color::LightCyan),
        hint: swatch(241, 250, 140, Color::LightYellow),
        aura_focus: swatch(255, 255, 185, Color::LightYellow),
        aura_carry: swatch(230, 255, 255, Color::LightCyan),
        field_edge: false,
    }
}

fn expected_nord() -> Palette {
    Palette {
        background: swatch(46, 52, 64, Color::Black),
        surface: swatch(59, 66, 82, Color::Black),
        text: swatch(236, 239, 244, Color::White),
        text_muted: swatch(216, 222, 233, Color::Gray),
        accent: swatch(136, 192, 208, Color::LightCyan),
        border: swatch(129, 161, 193, Color::Gray),
        border_focus: swatch(235, 203, 139, Color::LightYellow),
        focus_fg: swatch(46, 52, 64, Color::Black),
        focus_bg: swatch(136, 192, 208, Color::LightCyan),
        error: swatch(217, 162, 168, Color::LightRed),
        success: swatch(163, 190, 140, Color::LightGreen),
        table: swatch(67, 76, 94, Color::Black),
        table_text: swatch(236, 239, 244, Color::White),
        slot: swatch(129, 161, 193, Color::Blue),
        card_face: swatch(236, 239, 244, Color::White),
        card_back: swatch(216, 222, 233, Color::Gray),
        card_back_mark: swatch(46, 52, 64, Color::Black),
        card_red: swatch(174, 71, 80, Color::Red),
        card_black: swatch(46, 52, 64, Color::Black),
        target: swatch(163, 190, 140, Color::LightGreen),
        selection: swatch(136, 192, 208, Color::LightCyan),
        hint: swatch(235, 203, 139, Color::LightYellow),
        aura_focus: swatch(236, 239, 244, Color::White),
        aura_carry: swatch(235, 203, 139, Color::LightYellow),
        field_edge: true,
    }
}

fn expected_gruvbox() -> Palette {
    Palette {
        background: swatch(40, 40, 40, Color::Black),
        surface: swatch(50, 48, 47, Color::Black),
        text: swatch(235, 219, 178, Color::White),
        text_muted: swatch(213, 196, 161, Color::Gray),
        accent: swatch(142, 192, 124, Color::LightGreen),
        border: swatch(146, 131, 116, Color::Gray),
        border_focus: swatch(254, 128, 25, Color::LightYellow),
        focus_fg: swatch(40, 40, 40, Color::Black),
        focus_bg: swatch(250, 189, 47, Color::LightYellow),
        error: swatch(252, 111, 95, Color::LightRed),
        success: swatch(184, 187, 38, Color::LightGreen),
        table: swatch(60, 56, 54, Color::Black),
        table_text: swatch(235, 219, 178, Color::White),
        slot: swatch(168, 153, 132, Color::DarkGray),
        card_face: swatch(251, 241, 199, Color::White),
        card_back: swatch(213, 196, 161, Color::Gray),
        card_back_mark: swatch(40, 40, 40, Color::Black),
        card_red: swatch(204, 36, 29, Color::Red),
        card_black: swatch(40, 40, 40, Color::Black),
        target: swatch(184, 187, 38, Color::LightGreen),
        selection: swatch(131, 165, 152, Color::LightCyan),
        hint: swatch(250, 189, 47, Color::LightYellow),
        aura_focus: swatch(251, 241, 199, Color::White),
        aura_carry: swatch(142, 192, 124, Color::LightGreen),
        field_edge: true,
    }
}

fn expected_snowy_holidays() -> Palette {
    Palette {
        background: swatch(232, 242, 252, Color::White),
        surface: swatch(250, 253, 255, Color::White),
        text: swatch(16, 32, 52, Color::Black),
        text_muted: swatch(68, 88, 112, Color::DarkGray),
        accent: swatch(0, 92, 68, Color::Blue),
        border: swatch(100, 122, 150, Color::DarkGray),
        border_focus: swatch(140, 92, 10, Color::DarkGray),
        focus_fg: swatch(26, 22, 8, Color::Black),
        focus_bg: swatch(242, 190, 70, Color::LightYellow),
        error: swatch(162, 24, 38, Color::Red),
        success: swatch(0, 110, 72, Color::Blue),
        table: swatch(62, 108, 152, Color::Black),
        table_text: swatch(244, 250, 255, Color::White),
        slot: swatch(208, 232, 255, Color::White),
        card_face: swatch(255, 255, 255, Color::White),
        card_back: swatch(0, 20, 52, Color::Blue),
        card_back_mark: swatch(236, 246, 255, Color::White),
        card_red: swatch(172, 24, 40, Color::Red),
        card_black: swatch(18, 28, 44, Color::Black),
        target: swatch(255, 222, 120, Color::Yellow),
        selection: swatch(140, 225, 255, Color::LightCyan),
        hint: swatch(255, 200, 120, Color::LightYellow),
        aura_focus: swatch(255, 244, 190, Color::LightYellow),
        aura_carry: swatch(200, 248, 255, Color::LightCyan),
        field_edge: false,
    }
}

fn expected_fireworks_eve() -> Palette {
    Palette {
        background: swatch(6, 10, 24, Color::Black),
        surface: swatch(16, 24, 52, Color::Black),
        text: swatch(238, 242, 255, Color::White),
        text_muted: swatch(172, 188, 222, Color::Gray),
        accent: swatch(250, 214, 120, Color::LightYellow),
        border: swatch(96, 116, 158, Color::Gray),
        border_focus: swatch(255, 214, 102, Color::LightYellow),
        focus_fg: swatch(10, 16, 34, Color::Black),
        focus_bg: swatch(255, 214, 102, Color::LightYellow),
        error: swatch(255, 130, 145, Color::LightRed),
        success: swatch(112, 230, 170, Color::LightGreen),
        table: swatch(20, 38, 82, Color::Black),
        table_text: swatch(234, 242, 255, Color::White),
        slot: swatch(120, 176, 206, Color::LightCyan),
        card_face: swatch(250, 248, 242, Color::White),
        card_back: swatch(32, 128, 104, Color::DarkGray),
        card_back_mark: swatch(246, 252, 248, Color::White),
        card_red: swatch(190, 32, 48, Color::Red),
        card_black: swatch(20, 22, 34, Color::Black),
        target: swatch(255, 214, 102, Color::LightYellow),
        selection: swatch(140, 225, 255, Color::LightCyan),
        hint: swatch(255, 150, 170, Color::LightMagenta),
        aura_focus: swatch(255, 240, 176, Color::LightYellow),
        aura_carry: swatch(188, 240, 255, Color::LightCyan),
        field_edge: true,
    }
}

fn expected_tokyo_night() -> Palette {
    Palette {
        background: swatch(26, 27, 38, Color::Black),
        surface: swatch(41, 46, 66, Color::Black),
        text: swatch(192, 202, 245, Color::White),
        text_muted: swatch(169, 177, 214, Color::Gray),
        accent: swatch(122, 162, 247, Color::LightBlue),
        border: swatch(115, 122, 162, Color::Gray),
        border_focus: swatch(224, 175, 104, Color::LightYellow),
        focus_fg: swatch(26, 27, 38, Color::Black),
        focus_bg: swatch(122, 162, 247, Color::LightBlue),
        error: swatch(247, 118, 142, Color::LightRed),
        success: swatch(158, 206, 106, Color::LightGreen),
        table: swatch(22, 22, 30, Color::Black),
        table_text: swatch(192, 202, 245, Color::White),
        slot: swatch(125, 207, 255, Color::LightCyan),
        card_face: swatch(225, 230, 250, Color::White),
        card_back: swatch(122, 162, 247, Color::LightBlue),
        card_back_mark: swatch(26, 27, 38, Color::Black),
        card_red: swatch(159, 36, 56, Color::Red),
        card_black: swatch(26, 27, 38, Color::Black),
        target: swatch(224, 175, 104, Color::LightYellow),
        selection: swatch(125, 207, 255, Color::LightCyan),
        hint: swatch(255, 0, 124, Color::LightMagenta),
        aura_focus: swatch(180, 249, 248, Color::LightCyan),
        aura_carry: swatch(187, 154, 247, Color::LightMagenta),
        field_edge: true,
    }
}

fn expected_miami_day() -> Palette {
    Palette {
        background: swatch(255, 241, 226, Color::White),
        surface: swatch(255, 255, 255, Color::White),
        text: swatch(36, 27, 77, Color::Black),
        text_muted: swatch(90, 74, 120, Color::DarkGray),
        accent: swatch(194, 24, 91, Color::Red),
        border: swatch(110, 90, 158, Color::DarkGray),
        border_focus: swatch(59, 42, 122, Color::DarkGray),
        focus_fg: swatch(255, 255, 255, Color::White),
        focus_bg: swatch(194, 24, 91, Color::Red),
        error: swatch(194, 65, 12, Color::Red),
        success: swatch(0, 121, 107, Color::Blue),
        table: swatch(255, 248, 237, Color::White),
        table_text: swatch(36, 27, 77, Color::Black),
        slot: swatch(0, 122, 135, Color::Blue),
        card_face: swatch(255, 255, 255, Color::White),
        card_back: swatch(194, 24, 91, Color::Red),
        card_back_mark: swatch(255, 241, 226, Color::White),
        card_red: swatch(179, 18, 63, Color::Red),
        card_black: swatch(36, 27, 77, Color::Black),
        target: swatch(211, 84, 0, Color::Red),
        selection: swatch(0, 122, 135, Color::Blue),
        hint: swatch(194, 24, 91, Color::Magenta),
        aura_focus: swatch(59, 42, 122, Color::DarkGray),
        aura_carry: swatch(0, 95, 107, Color::Blue),
        field_edge: true,
    }
}

fn expected_rio_by_day() -> Palette {
    Palette {
        background: swatch(255, 245, 214, Color::White),
        surface: swatch(255, 253, 243, Color::White),
        text: swatch(18, 46, 42, Color::Black),
        text_muted: swatch(88, 88, 62, Color::DarkGray),
        accent: swatch(0, 104, 60, Color::Blue),
        border: swatch(138, 116, 58, Color::DarkGray),
        border_focus: swatch(168, 30, 98, Color::DarkGray),
        focus_fg: swatch(28, 26, 6, Color::Black),
        focus_bg: swatch(255, 200, 20, Color::LightYellow),
        error: swatch(178, 28, 28, Color::Red),
        success: swatch(0, 108, 64, Color::Blue),
        table: swatch(0, 108, 122, Color::Black),
        table_text: swatch(248, 255, 250, Color::White),
        slot: swatch(190, 236, 228, Color::White),
        card_face: swatch(255, 255, 255, Color::White),
        card_back: swatch(255, 206, 48, Color::Blue),
        card_back_mark: swatch(0, 92, 58, Color::White),
        card_red: swatch(188, 20, 62, Color::Red),
        card_black: swatch(16, 40, 44, Color::Black),
        target: swatch(255, 226, 110, Color::Yellow),
        selection: swatch(160, 240, 255, Color::LightCyan),
        hint: swatch(255, 186, 206, Color::LightYellow),
        aura_focus: swatch(255, 244, 180, Color::LightYellow),
        aura_carry: swatch(196, 248, 255, Color::LightCyan),
        field_edge: false,
    }
}

fn expected_venice_by_night() -> Palette {
    Palette {
        background: swatch(18, 8, 20, Color::Black),
        surface: swatch(40, 18, 40, Color::Black),
        text: swatch(252, 242, 228, Color::White),
        text_muted: swatch(208, 184, 198, Color::Gray),
        accent: swatch(238, 198, 112, Color::LightYellow),
        border: swatch(152, 112, 140, Color::Gray),
        border_focus: swatch(246, 208, 120, Color::LightYellow),
        focus_fg: swatch(32, 12, 26, Color::Black),
        focus_bg: swatch(246, 208, 120, Color::LightYellow),
        error: swatch(255, 142, 132, Color::LightRed),
        success: swatch(134, 224, 176, Color::LightGreen),
        table: swatch(92, 20, 48, Color::Black),
        table_text: swatch(255, 242, 234, Color::White),
        slot: swatch(222, 168, 158, Color::LightCyan),
        card_face: swatch(253, 247, 235, Color::White),
        card_back: swatch(104, 190, 184, Color::DarkGray),
        card_back_mark: swatch(46, 10, 38, Color::White),
        card_red: swatch(180, 20, 44, Color::Red),
        card_black: swatch(34, 18, 36, Color::Black),
        target: swatch(250, 212, 110, Color::LightYellow),
        selection: swatch(142, 228, 250, Color::LightCyan),
        hint: swatch(255, 170, 214, Color::LightMagenta),
        aura_focus: swatch(255, 238, 184, Color::LightYellow),
        aura_carry: swatch(192, 242, 255, Color::LightCyan),
        field_edge: true,
    }
}

#[test]
fn every_builtin_toml_parses_passes_contrast_and_matches_previous_table_token_by_token() {
    let expected = [
        (ThemeId::Dark, expected_dark()),
        (ThemeId::Light, expected_light()),
        (ThemeId::HighContrast, expected_high_contrast()),
        (ThemeId::Monokai, expected_monokai()),
        (ThemeId::Dracula, expected_dracula()),
        (ThemeId::Nord, expected_nord()),
        (ThemeId::Gruvbox, expected_gruvbox()),
        (ThemeId::SnowyHolidays, expected_snowy_holidays()),
        (ThemeId::FireworksEve, expected_fireworks_eve()),
        (ThemeId::TokyoNight, expected_tokyo_night()),
        (ThemeId::MiamiDay, expected_miami_day()),
        (ThemeId::RioByDay, expected_rio_by_day()),
        (ThemeId::VeniceByNight, expected_venice_by_night()),
        (ThemeId::RoseGarden, expected_rose_garden()),
        (ThemeId::ChocolateBox, expected_chocolate_box()),
    ];
    for (id, prev) in expected {
        let parsed = parse_palette(builtin_toml(id));
        assert!(parsed.is_ok(), "{id:?} failed to parse: {parsed:?}");
        let Ok(parsed) = parsed else {
            continue;
        };
        assert!(
            validate_contrast(&parsed, id.contrast_target()).is_ok(),
            "{id:?} failed contrast"
        );
        for token in Token::ALL {
            assert_eq!(parsed.swatch(token), prev.swatch(token), "{id:?} {token:?}");
        }
        assert_eq!(parsed.field_edge, prev.field_edge, "{id:?} field_edge");
        assert_eq!(id.palette(), prev, "{id:?}");
    }
}

#[test]
fn valid_user_theme_loads_and_renders_with_its_colors() {
    let custom_toml = builtin_toml(ThemeId::Dark).replace(
        "background = { rgb = [24, 28, 38], ansi16 = \"black\" }",
        "background = { rgb = [18, 22, 34], ansi16 = \"black\" }",
    );
    let user = UserTheme::from_toml("theme.toml", &custom_toml);
    let Some(&palette) = user.palette() else {
        panic!("expected valid user theme, got {user:?}");
    };
    assert_eq!(palette.background.rgb, [18, 22, 34]);
    let theme = Theme::for_settings(ThemeId::Custom, Some(palette), ColorDepth::TrueColor);
    assert_eq!(theme.id(), ThemeId::Custom);
    assert!(theme.has_custom());
    assert_eq!(theme.color(Token::Background), Color::Rgb(18, 22, 34));
    assert_eq!(
        theme
            .card_back_style(CardBack::Theme, (Token::CardBackMark, Token::CardBack))
            .bg,
        Some(Color::Rgb(184, 208, 248))
    );
    let with_vision = theme.with_color_vision(ColorVision::Protanopia);
    assert_eq!(with_vision.color(Token::Background), Color::Rgb(18, 22, 34));
    let with_lv = theme.with_low_vision(true);
    assert_eq!(with_lv.palette().text_muted, with_lv.palette().text);
    let with_table = theme.with_table(TableColour::Blue);
    assert_eq!(with_table.color(Token::Background), Color::Rgb(18, 22, 34));
}

#[test]
fn unparsable_and_low_contrast_user_themes_are_rejected_with_specific_reasons() {
    let bad_toml = "not valid toml = [";
    assert!(matches!(
        UserTheme::from_toml("C:/data/theme.toml", bad_toml),
        UserTheme::Unreadable { ref path, .. } if path == "C:/data/theme.toml"
    ));

    let low_text = builtin_toml(ThemeId::Dark).replace(
        "text = { rgb = [232, 236, 244], ansi16 = \"white\" }",
        "text = { rgb = [40, 44, 54], ansi16 = \"gray\" }",
    );
    assert!(matches!(
        UserTheme::from_toml("C:/data/theme.toml", &low_text),
        UserTheme::LowContrast {
            fg: Token::Text,
            bg: Token::Background,
            ratio,
            required,
            ..
        } if ratio < required && (required - 4.5).abs() < f32::EPSILON
    ));

    let low_edge = builtin_toml(ThemeId::Dark).replace(
        "table = { rgb = [40, 120, 80], ansi16 = \"black\" }",
        "table = { rgb = [24, 28, 38], ansi16 = \"black\" }",
    );
    assert!(matches!(
        UserTheme::from_toml("C:/data/theme.toml", &low_edge),
        UserTheme::LowContrast {
            bg: Token::Background,
            required,
            ..
        } if (required - 3.0).abs() < f32::EPSILON
    ));

    let low_frame = builtin_toml(ThemeId::Dark).replace(
        "border_focus = { rgb = [255, 214, 102], ansi16 = \"light_yellow\" }",
        "border_focus = { rgb = [36, 42, 58], ansi16 = \"black\" }",
    );
    assert!(matches!(
        UserTheme::from_toml("C:/data/theme.toml", &low_frame),
        UserTheme::LowContrast {
            fg: Token::BorderFocus,
            bg: Token::Surface,
            ratio,
            required,
            ..
        } if ratio < required && (required - 3.0).abs() < f32::EPSILON
    ));
}

#[test]
fn invalid_ansi16_in_user_theme_is_rejected() {
    let bad_ansi = builtin_toml(ThemeId::Dark).replace(
        "background = { rgb = [24, 28, 38], ansi16 = \"black\" }",
        "background = { rgb = [24, 28, 38], ansi16 = \"reset\" }",
    );
    assert!(matches!(
        UserTheme::from_toml("theme.toml", &bad_ansi),
        UserTheme::Unreadable { .. }
    ));
    assert!(matches!(
        parse_palette(&bad_ansi),
        Err(ThemeError::Parse(_))
    ));
}

#[test]
fn a_light_custom_theme_keeps_its_contrast_in_every_colour_vision_mode() {
    let light = ThemeId::Light.palette();
    for vision in [
        ColorVision::Normal,
        ColorVision::Protanopia,
        ColorVision::Deuteranopia,
        ColorVision::Tritanopia,
        ColorVision::Monochrome,
    ] {
        let theme = Theme::for_settings(ThemeId::Custom, Some(light), ColorDepth::TrueColor)
            .with_color_vision(vision);
        assert!(
            validate_contrast(theme.palette(), 4.5).is_ok(),
            "{vision:?} breaks the contrast of a light custom theme"
        );
    }
}
