//! Semantic color themes. A [`Theme`] resolves the tokens of one palette for one color depth;
//! components use tokens only.

pub mod ansi;
pub mod contrast;
pub mod face;
pub mod low_vision;
pub mod manifest;
pub mod palette;
mod resolve;
pub mod table;
pub mod table_feel;
pub mod token_data;
pub mod vision;

use std::sync::OnceLock;

use face::SuitColors;
use oxysol_core::{Color as SuitColor, Suit};
use ratatui::style::{Color, Modifier, Style};
use serde::{Deserialize, Serialize};

pub use manifest::{ThemeError, UserTheme, parse_palette, validate_contrast};
pub use palette::{GRAPHIC_PAIRS, MARK_PAIRS, Palette, Swatch, TEXT_PAIRS, Token};

use crate::caps::ColorDepth;
use crate::settings::{CardBack, CardFaceTint, ColorVision, TableColour};

const LOW_VISION_TARGET: f32 = 7.0;
const CARD_FACE_COUNT: usize = CardFaceTint::ALL.len();
const BACK_THEME_COUNT: usize = 2 * 3 * 2;

/// A built-in theme, or the player's custom theme from `theme.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeId {
    Dark,
    Light,
    HighContrast,
    Monokai,
    Dracula,
    Nord,
    Gruvbox,
    Custom,
}

impl ThemeId {
    /// Every built-in theme, in the order of the settings screen.
    pub const ALL: [ThemeId; 7] = [
        ThemeId::Dark,
        ThemeId::Light,
        ThemeId::HighContrast,
        ThemeId::Monokai,
        ThemeId::Dracula,
        ThemeId::Nord,
        ThemeId::Gruvbox,
    ];

    /// Every theme including `Custom`, in the order of the settings screen.
    pub const ALL_WITH_CUSTOM: [ThemeId; 8] = [
        ThemeId::Dark,
        ThemeId::Light,
        ThemeId::HighContrast,
        ThemeId::Monokai,
        ThemeId::Dracula,
        ThemeId::Nord,
        ThemeId::Gruvbox,
        ThemeId::Custom,
    ];

    /// The palette of the built-in theme (`Custom` falls back to `Dark`).
    pub fn palette(self) -> Palette {
        manifest::builtin_palette(self)
    }

    /// The minimum WCAG contrast ratio of every pair in [`TEXT_PAIRS`].
    pub const fn contrast_target(self) -> f32 {
        match self {
            ThemeId::Dark
            | ThemeId::Light
            | ThemeId::Monokai
            | ThemeId::Dracula
            | ThemeId::Nord
            | ThemeId::Gruvbox
            | ThemeId::Custom => 4.5,
            ThemeId::HighContrast => 7.0,
        }
    }
}

/// The tokens of one theme, resolved for one color depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    id: ThemeId,
    depth: ColorDepth,
    vision: ColorVision,
    low_vision: bool,
    base: Palette,
    palette: Palette,
    resolved: Palette,
    resolved_suits: [SuitColors; CARD_FACE_COUNT],
    custom: Option<Palette>,
}

/// The colour-vision palette of `id`. The remap of a custom theme is made for dark themes, so a
/// custom theme keeps its own colours when the remap would break its contrast.
fn vision_palette(id: ThemeId, base: Palette, vision: ColorVision) -> Palette {
    let remapped = vision::remap(id, base, vision);
    if id == ThemeId::Custom && validate_contrast(&remapped, id.contrast_target()).is_err() {
        return base;
    }
    remapped
}

fn palette_for(id: ThemeId, base: Palette, vision: ColorVision, low_vision: bool) -> Palette {
    let remapped = vision_palette(id, base, vision);
    if low_vision {
        low_vision::remap(remapped)
    } else {
        remapped
    }
}

fn text_target(id: ThemeId, low_vision: bool) -> f32 {
    if low_vision {
        LOW_VISION_TARGET
    } else {
        id.contrast_target()
    }
}

fn tint_index(tint: CardFaceTint) -> usize {
    CardFaceTint::ALL
        .iter()
        .position(|&other| other == tint)
        .unwrap_or(0)
}

fn assemble(
    id: ThemeId,
    depth: ColorDepth,
    vision: ColorVision,
    low_vision: bool,
    base: Palette,
    palette: Palette,
    custom: Option<Palette>,
) -> Theme {
    let target = text_target(id, low_vision);
    let resolved = resolve::resolve_palette(&palette, depth, target);
    let resolved_suits = face::resolved_suits(&palette, &resolved, vision, depth, target);
    Theme {
        id,
        depth,
        vision,
        low_vision,
        base,
        palette,
        resolved,
        resolved_suits,
        custom,
    }
}

fn back_theme(id: ThemeId, depth: ColorDepth, low_vision: bool) -> Theme {
    static CACHE: [OnceLock<Theme>; BACK_THEME_COUNT] =
        [const { OnceLock::new() }; BACK_THEME_COUNT];
    let theme = match id {
        ThemeId::Dracula => 1,
        _ => 0,
    };
    let depth_index = match depth {
        ColorDepth::Ansi16 => 0,
        ColorDepth::Ansi256 => 1,
        ColorDepth::TrueColor => 2,
    };
    let slot = theme * 6 + depth_index * 2 + usize::from(low_vision);
    let target = match id {
        ThemeId::Dracula => ThemeId::Dracula,
        _ => ThemeId::Monokai,
    };
    *CACHE[slot].get_or_init(|| Theme::new(target, depth).with_low_vision(low_vision))
}

impl Theme {
    /// Default text and background colors of this theme, resolved to RGB for its color depth.
    pub fn default_rgb(&self) -> ([u8; 3], [u8; 3]) {
        (
            self.token_rgb(Token::Text),
            self.token_rgb(Token::Background),
        )
    }

    fn token_rgb(&self, token: Token) -> [u8; 3] {
        let swatch = self.resolved.swatch(token);
        match self.depth {
            ColorDepth::TrueColor | ColorDepth::Ansi256 => swatch.rgb,
            ColorDepth::Ansi16 => ansi::ansi16_rgb(swatch.ansi16).unwrap_or(swatch.rgb),
        }
    }

    /// Resolves built-in `id` for a terminal of the given color depth.
    pub fn new(id: ThemeId, depth: ColorDepth) -> Self {
        let base = id.palette();
        assemble(id, depth, ColorVision::Normal, false, base, base, None)
    }

    /// Resolves `id` with an optional user-defined `custom` palette. Falls back to `Dark` when
    /// `id` is `Custom` without a loaded palette.
    pub fn for_settings(id: ThemeId, custom: Option<Palette>, depth: ColorDepth) -> Self {
        let (effective_id, base) = match (id, custom) {
            (ThemeId::Custom, Some(palette)) => (ThemeId::Custom, palette),
            (ThemeId::Custom, None) => (ThemeId::Dark, ThemeId::Dark.palette()),
            (other, _) => (other, other.palette()),
        };
        assemble(
            effective_id,
            depth,
            ColorVision::Normal,
            false,
            base,
            base,
            custom,
        )
    }

    /// Whether a valid user theme is loaded and offered as `Custom`.
    pub const fn has_custom(&self) -> bool {
        self.custom.is_some()
    }

    /// The loaded user palette, if any.
    pub const fn custom_palette(&self) -> Option<&Palette> {
        self.custom.as_ref()
    }

    /// The un-remapped base palette of the active theme.
    pub const fn base_palette(&self) -> &Palette {
        &self.base
    }

    /// This theme with its meaning tokens adapted for `vision`.
    pub fn with_color_vision(&self, vision: ColorVision) -> Self {
        let palette = palette_for(self.id, self.base, vision, self.low_vision);
        assemble(
            self.id,
            self.depth,
            vision,
            self.low_vision,
            self.base,
            palette,
            self.custom,
        )
    }

    /// This theme with low-vision contrast (7:1 for every text pair, no dim text) enabled or off.
    pub fn with_low_vision(&self, low_vision: bool) -> Self {
        let palette = palette_for(self.id, self.base, self.vision, low_vision);
        assemble(
            self.id,
            self.depth,
            self.vision,
            low_vision,
            self.base,
            palette,
            self.custom,
        )
    }

    /// The effective palette of the theme before resolution for its color depth.
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    /// The palette resolved for the theme's color depth. At 256 colors its RGB values are the
    /// chosen fixed ANSI-256 colors; at true color and 16 colors it equals [`Self::palette`].
    pub fn resolved_palette(&self) -> &Palette {
        &self.resolved
    }

    /// Which theme this is.
    pub fn id(&self) -> ThemeId {
        self.id
    }

    /// Whether the board draws a one-cell frame around the playing field in this theme.
    pub fn field_edge(&self) -> bool {
        self.resolved.field_edge
    }

    /// The color to emit for a token.
    pub fn color(&self, token: Token) -> Color {
        self.resolved.swatch(token).resolve(self.depth)
    }

    /// A style with the given foreground and background tokens.
    pub fn style(&self, fg: Token, bg: Token) -> Style {
        Style::new().fg(self.color(fg)).bg(self.color(bg))
    }

    /// Default text on the screen background.
    pub fn base(&self) -> Style {
        self.style(Token::Text, Token::Background)
    }

    /// Default text on a dialog surface.
    pub fn surface(&self) -> Style {
        self.style(Token::Text, Token::Surface)
    }

    /// The focused list item.
    pub fn focus(&self) -> Style {
        self.style(Token::FocusFg, Token::FocusBg)
    }

    /// The active tab in an overlay window: bold, underlined accent text on the surface.
    pub fn active_tab(&self) -> Style {
        self.style(Token::Accent, Token::Surface)
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    }

    /// The focused action button in an overlay dialog: focus colors in bold reverse video.
    pub fn focused_button(&self) -> Style {
        self.style(Token::FocusBg, Token::FocusFg)
            .add_modifier(Modifier::BOLD | Modifier::REVERSED)
    }

    /// This theme with its felt replaced by the felt of `colour` (or the shade of it that passes the
    /// contrast tests here). Every token of the table, the texture and the cards on it follow.
    pub fn with_table(&self, colour: TableColour) -> Self {
        let target = text_target(self.id, self.low_vision);
        let felt = table::felt_with_target(target, &self.palette, colour);
        let palette = Palette {
            table: felt.swatch,
            ..self.palette
        };
        assemble(
            self.id,
            self.depth,
            self.vision,
            self.low_vision,
            self.base,
            palette,
            self.custom,
        )
    }

    /// The fill and suit style of a face-up card for `tint`. `suit` is the token of its suit color,
    /// `CardRed` or `CardBlack`; `Theme` gives the same style as the theme's own face tokens.
    pub fn card_face_style(&self, tint: CardFaceTint, suit: Token) -> Style {
        if tint == CardFaceTint::Theme {
            return self.style(suit, Token::CardFace);
        }
        let colors = face::face_colors(tint, &self.palette);
        let ink = if suit == Token::CardBlack {
            colors.black
        } else {
            colors.red
        };
        Style::new()
            .fg(ink.resolve(self.depth))
            .bg(colors.face.resolve(self.depth))
    }

    /// The fill and suit style of a face-up card for `tint` and `suit`, supporting the four-color
    /// deck (spades black, hearts red, diamonds blue, clubs green) adapted to `self.vision`.
    pub fn card_suit_style(&self, tint: CardFaceTint, suit: Suit, four_color: bool) -> Style {
        if !four_color {
            let token = match suit.color() {
                SuitColor::Red => Token::CardRed,
                SuitColor::Black => Token::CardBlack,
            };
            return self.card_face_style(tint, token);
        }
        let colors = if self.depth == ColorDepth::Ansi256 {
            self.resolved_suits[tint_index(tint)]
        } else {
            face::suit_colors(tint, &self.palette, self.vision)
        };
        Style::new()
            .fg(colors.for_suit(suit).resolve(self.depth))
            .bg(colors.face.resolve(self.depth))
    }

    /// A style for the given card back palette, with the pattern and background tokens of the back
    /// style: `Theme` resolves them in this theme, the others in the theme of that name.
    pub fn card_back_style(
        &self,
        card_back: CardBack,
        (mark, background): (Token, Token),
    ) -> Style {
        match card_back {
            CardBack::Theme => self.style(mark, background),
            CardBack::Monokai => {
                back_theme(ThemeId::Monokai, self.depth, self.low_vision).style(mark, background)
            }
            CardBack::Dracula => {
                back_theme(ThemeId::Dracula, self.depth, self.low_vision).style(mark, background)
            }
        }
    }
}

#[cfg(test)]
mod manifest_tests;
#[cfg(test)]
mod tests;
