//! The felt of the table for the table colour setting. A preset must pass the contrast tests of
//! everything drawn on the table; a preset that fails is drawn in the nearest shade that passes,
//! and the player is told so.

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

use super::ThemeId;
use super::contrast::{MIN_GRAPHIC_CONTRAST, contrast_ratio};
use super::palette::{GRAPHIC_PAIRS, MARK_PAIRS, Palette, Swatch, TEXT_PAIRS, Token, swatch};

/// The colour of the table. `Theme` keeps the felt of the theme; the others bring their own felt,
/// which the theme module shades when a preset fails the contrast tests on that table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableColour {
    Theme,
    Green,
    Blue,
    Red,
    Grey,
    Brown,
    Black,
}

impl TableColour {
    /// Every colour, in the order of the settings screen.
    pub const ALL: [TableColour; 7] = [
        TableColour::Theme,
        TableColour::Green,
        TableColour::Blue,
        TableColour::Red,
        TableColour::Grey,
        TableColour::Brown,
        TableColour::Black,
    ];

    /// Localization key of the colour name.
    pub const fn label_key(self) -> &'static str {
        match self {
            TableColour::Theme => "settings.table_colour.theme",
            TableColour::Green => "settings.table_colour.green",
            TableColour::Blue => "settings.table_colour.blue",
            TableColour::Red => "settings.table_colour.red",
            TableColour::Grey => "settings.table_colour.grey",
            TableColour::Brown => "settings.table_colour.brown",
            TableColour::Black => "settings.table_colour.black",
        }
    }
}

#[cfg(test)]
mod tests;

/// Full mix weight in percent for linear channel blending.
pub(super) const FULL_MIX_PERCENT: i32 = 100;

/// The search takes `SHADE_STEPS` steps of `SHADE_STEP_PERCENT` from a failing preset toward white
/// or black, and stops at the first shade that passes.
const SHADE_STEPS: i32 = 20;
const SHADE_STEP_PERCENT: i32 = 5;
const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

/// The felt the table is drawn in, and whether it is a shade of the colour asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Felt {
    pub swatch: Swatch,
    /// `true` when the colour asked for fails the contrast tests here and `swatch` is the nearest
    /// shade that passes (or the theme's felt when no shade does).
    pub shifted: bool,
}

/// The felt of a preset, or `None` for the theme's own felt.
pub fn preset(colour: TableColour) -> Option<Swatch> {
    match colour {
        TableColour::Theme => None,
        TableColour::Green => Some(swatch(40, 120, 80, Color::Green)),
        TableColour::Blue => Some(swatch(36, 74, 150, Color::Blue)),
        TableColour::Red => Some(swatch(138, 34, 44, Color::Red)),
        TableColour::Grey => Some(swatch(104, 108, 116, Color::Gray)),
        TableColour::Brown => Some(swatch(118, 76, 44, Color::Yellow)),
        TableColour::Black => Some(swatch(24, 24, 28, Color::Black)),
    }
}

/// Whether a felt of `rgb` passes every contrast test of the table for `text_target`: the text
/// drawn on the felt reaches `text_target`, and the cards, slots and auras reach 3:1.
pub fn passes_target(text_target: f32, palette: &Palette, rgb: [u8; 3]) -> bool {
    let probe = Palette {
        table: Swatch {
            rgb,
            ..palette.table
        },
        ..*palette
    };
    let text_ok = TEXT_PAIRS
        .iter()
        .filter(|(_, bg)| *bg == Token::Table)
        .all(|(fg, _)| contrast_ratio(probe.swatch(*fg).rgb, rgb) >= text_target);
    let graphic_ok = GRAPHIC_PAIRS
        .iter()
        .chain(MARK_PAIRS.iter())
        .filter(|(_, bg)| *bg == Token::Table)
        .all(|(fg, _)| contrast_ratio(probe.swatch(*fg).rgb, rgb) >= MIN_GRAPHIC_CONTRAST);
    text_ok && graphic_ok
}

/// Whether a felt of `rgb` passes every contrast test of the table in `id`.
#[cfg(test)]
pub fn passes(id: ThemeId, palette: &Palette, rgb: [u8; 3]) -> bool {
    passes_target(id.contrast_target(), palette, rgb)
}

/// The felt for `colour` with the given `text_target`: the preset when it passes, else the nearest
/// shade that passes, searched in steps toward white and toward black. The theme's own felt is
/// never shifted.
pub fn felt_with_target(text_target: f32, palette: &Palette, colour: TableColour) -> Felt {
    let Some(requested) = preset(colour) else {
        return Felt {
            swatch: palette.table,
            shifted: false,
        };
    };
    if passes_target(text_target, palette, requested.rgb) {
        return Felt {
            swatch: requested,
            shifted: false,
        };
    }
    let shade = (1..=SHADE_STEPS)
        .flat_map(|step| {
            let percent = step * SHADE_STEP_PERCENT;
            [WHITE, BLACK].map(|toward| mix(requested.rgb, toward, percent))
        })
        .find(|rgb| passes_target(text_target, palette, *rgb));
    Felt {
        swatch: shade.map_or(palette.table, |rgb| Swatch { rgb, ..requested }),
        shifted: true,
    }
}

/// The felt for `colour` in the theme `id`: the preset when it passes, else the nearest shade that
/// passes, searched in steps toward white and toward black. The theme's own felt is never shifted.
pub fn felt(id: ThemeId, palette: &Palette, colour: TableColour) -> Felt {
    felt_with_target(id.contrast_target(), palette, colour)
}

/// The felt for `colour` in the theme `id`, with the theme's own palette.
pub fn felt_for(id: ThemeId, colour: TableColour) -> Felt {
    felt(id, &id.palette(), colour)
}

/// The felt for `colour` in `id`, reading `custom` when `id` is [`ThemeId::Custom`] and a user
/// palette is loaded.
pub fn felt_in(id: ThemeId, custom: Option<&Palette>, colour: TableColour) -> Felt {
    match (id, custom) {
        (ThemeId::Custom, Some(palette)) => felt(ThemeId::Custom, palette, colour),
        (ThemeId::Custom, None)
        | (
            ThemeId::Dark
            | ThemeId::Light
            | ThemeId::HighContrast
            | ThemeId::Monokai
            | ThemeId::Dracula
            | ThemeId::Nord
            | ThemeId::Gruvbox
            | ThemeId::SnowyHolidays
            | ThemeId::FireworksEve
            | ThemeId::TokyoNight
            | ThemeId::MiamiDay
            | ThemeId::RioByDay
            | ThemeId::VeniceByNight
            | ThemeId::RoseGarden
            | ThemeId::ChocolateBox,
            _,
        ) => felt_for(id, colour),
    }
}

/// `#RRGGBB`, for the note that names the shade the table is drawn in.
pub fn hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

/// `from` moved `percent` of the way toward the colour `toward`, channel by channel. For `percent`
/// in `0..=100`, every channel stays between its start and its target, so it is always a valid
/// channel.
pub(super) fn mix(from: [u8; 3], toward: [u8; 3], percent: i32) -> [u8; 3] {
    std::array::from_fn(|index| {
        let start = i32::from(from[index]);
        let end = i32::from(toward[index]);
        let moved = start + (end - start) * percent / FULL_MIX_PERCENT;
        u8::try_from(moved).unwrap_or(from[index])
    })
}
