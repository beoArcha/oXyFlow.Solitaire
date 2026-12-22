//! The texture of the felt for the table feel: a sparse dot (`Felt`) or faint rules (`Lined`). It
//! is drawn right after the felt and before the cards, auras and text, and only on blank cells, so
//! it never sits under a card, a frame or a line of text.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use serde::{Deserialize, Serialize};

use super::Theme;
use super::palette::swatch;
use super::table::mix;

/// The texture of the felt: none, a sparse dot or shade texture, or faint ruled lines. The texture
/// is drawn only on empty felt, so it never sits under a card, a frame or text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableFeel {
    #[default]
    Plain,
    Felt,
    Lined,
}

impl TableFeel {
    /// Every feel, in the order of the settings screen.
    pub const ALL: [TableFeel; 3] = [TableFeel::Plain, TableFeel::Felt, TableFeel::Lined];

    /// Localization key of the feel name.
    pub const fn label_key(self) -> &'static str {
        match self {
            TableFeel::Plain => "settings.table_feel.plain",
            TableFeel::Felt => "settings.table_feel.felt",
            TableFeel::Lined => "settings.table_feel.lined",
        }
    }
}

/// The share of the text colour mixed into the felt for the texture: low contrast on purpose.
const TEXTURE_PERCENT: i32 = 12;

/// One dot in five cells of a `Felt` table, staggered diagonally across rows.
const DOT_EVERY: u32 = 5;
const DOT_ROW_SHIFT: u32 = 2;

/// A rule on every third row of a `Lined` table, starting at the second row.
const RULE_EVERY: u16 = 3;
const RULE_OFFSET: u16 = 1;

/// Draws the texture of `feel` on the blank cells of `area`. `Plain` draws nothing; `unicode` picks
/// the dot and the rule glyphs of the Unicode set, else their ASCII forms.
pub fn draw(buffer: &mut Buffer, area: Rect, theme: &Theme, feel: TableFeel, unicode: bool) {
    let style = texture_style(theme);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let glyph = match feel {
                TableFeel::Plain => continue,
                TableFeel::Felt if dot_at(x, y) => dot(unicode),
                TableFeel::Felt => continue,
                TableFeel::Lined if rule_at(area, y) => rule(unicode),
                TableFeel::Lined => continue,
            };
            let Some(cell) = buffer.cell_mut((x, y)) else {
                continue;
            };
            if cell.symbol() == " " {
                cell.set_symbol(glyph).set_style(style);
            }
        }
    }
}

/// The style of the texture: the felt behind it, and a low-contrast mix of the table text as the
/// glyph.
fn texture_style(theme: &Theme) -> Style {
    let palette = theme.resolved_palette();
    let felt = palette.table;
    let [r, g, b] = mix(felt.rgb, palette.table_text.rgb, TEXTURE_PERCENT);
    let ink = swatch(r, g, b, Color::DarkGray);
    Style::new()
        .fg(ink.resolve(theme.depth))
        .bg(felt.resolve(theme.depth))
}

fn dot_at(x: u16, y: u16) -> bool {
    (u32::from(x) + DOT_ROW_SHIFT * u32::from(y)).is_multiple_of(DOT_EVERY)
}

fn rule_at(area: Rect, y: u16) -> bool {
    (y - area.top()) % RULE_EVERY == RULE_OFFSET
}

const fn dot(unicode: bool) -> &'static str {
    if unicode { "·" } else { "." }
}

const fn rule(unicode: bool) -> &'static str {
    if unicode { "─" } else { "-" }
}
