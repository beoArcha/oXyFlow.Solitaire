//! Ground-luminance side tests and the colour-vision colours of marks and auras on a light table.

use ratatui::style::Color;

use super::contrast::relative_luminance;
use super::palette::{Palette, Swatch, Token, swatch};

/// Table luminance above which marks and auras are drawn in dark colours.
const LIGHT_TABLE_LUMINANCE: f32 = 0.5;
/// Background luminance above which screen text uses the light-background remap.
const LIGHT_BACKGROUND_LUMINANCE: f32 = 0.5;

/// Whether the table of `palette` is a light ground and takes the dark-coloured table marks.
pub(super) fn has_light_table(palette: &Palette) -> bool {
    relative_luminance(palette.table.rgb) > LIGHT_TABLE_LUMINANCE
}

/// Whether the screen background of `palette` is a light ground.
pub(super) fn has_light_background(palette: &Palette) -> bool {
    relative_luminance(palette.background.rgb) > LIGHT_BACKGROUND_LUMINANCE
}

const RED_GREEN_MARKS: [(Token, Swatch); 5] = [
    (Token::Target, swatch(170, 70, 0, Color::Red)),
    (Token::Selection, swatch(0, 90, 120, Color::Blue)),
    (Token::Hint, swatch(140, 30, 100, Color::Magenta)),
    (Token::AuraFocus, swatch(50, 35, 110, Color::DarkGray)),
    (Token::AuraCarry, swatch(0, 90, 100, Color::Blue)),
];

const TRITANOPIA_MARKS: [(Token, Swatch); 5] = [
    (Token::Target, swatch(170, 75, 10, Color::Red)),
    (Token::Selection, swatch(0, 80, 125, Color::Blue)),
    (Token::Hint, swatch(130, 30, 110, Color::Magenta)),
    (Token::AuraFocus, swatch(45, 35, 105, Color::DarkGray)),
    (Token::AuraCarry, swatch(0, 85, 95, Color::Blue)),
];

/// The fixed colour for `token` on a light table under the red-green or tritanopia remap.
pub(super) fn fixed_mark(palette: &Palette, token: Token, tritanopia: bool) -> Option<Swatch> {
    if !has_light_table(palette) {
        return None;
    }
    let table = if tritanopia {
        &TRITANOPIA_MARKS
    } else {
        &RED_GREEN_MARKS
    };
    table
        .iter()
        .find(|(candidate, _)| *candidate == token)
        .map(|(_, colour)| *colour)
}

/// Replaces the marks and auras of a monochrome palette on a light table with dark grays.
pub(super) fn monochrome_marks(palette: &Palette, gray: &mut Palette) {
    if !has_light_table(palette) {
        return;
    }
    gray.target = swatch(0, 0, 0, Color::Black);
    gray.selection = swatch(102, 102, 102, Color::DarkGray);
    gray.hint = swatch(84, 84, 84, Color::DarkGray);
    gray.aura_focus = swatch(0, 0, 0, Color::Black);
    gray.aura_carry = swatch(102, 102, 102, Color::DarkGray);
}
