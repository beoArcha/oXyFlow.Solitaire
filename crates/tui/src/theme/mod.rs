//! Semantic color themes. A [`Theme`] resolves the tokens of one palette for one color depth;
//! components use tokens only.

pub(crate) mod ansi;
mod builder;
mod candidates;
pub(crate) mod card_back;
pub(crate) mod card_face;
mod card_frame;
pub(crate) mod color_vision;
pub(crate) mod contrast;
#[cfg(test)]
mod exceptions_tests;
mod face;
mod grounds;
mod last_felt;
mod low_vision;
mod manifest;
mod named_felt;
pub(crate) mod palette;
mod resolve;
pub(crate) mod table;
pub(crate) mod table_feel;
mod token_data;
pub(crate) mod vision;
mod vision_marks;

use builder::{assemble, back_theme, fades_into, text_target, tint_index};
use contrast::{MIN_HIGH_CONTRAST, MIN_TEXT_CONTRAST};
use face::{CARD_FACE_COUNT, SuitColors};
use oxysol_core::{Color as SuitColor, Suit};
use ratatui::style::{Color, Modifier, Style};
use serde::{Deserialize, Serialize};

#[cfg(feature = "dev")]
pub use ansi::ANSI16_REFERENCE;
pub(crate) use card_back::CardBack;
pub(crate) use card_face::CardFaceTint;
pub(crate) use color_vision::ColorVision;
#[cfg(test)]
pub(crate) use manifest::ThemeError;
pub use manifest::UserTheme;
pub(crate) use manifest::validate_contrast;
pub use palette::Token;
#[cfg(test)]
pub(crate) use palette::{GRAPHIC_PAIRS, MARK_PAIRS, TEXT_PAIRS};
pub(crate) use palette::{Palette, Swatch};
pub use table::TableColour;
pub(crate) use table_feel::TableFeel;

use crate::caps::ColorDepth;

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
    SnowyHolidays,
    FireworksEve,
    TokyoNight,
    MiamiDay,
    RioByDay,
    VeniceByNight,
    RoseGarden,
    ChocolateBox,
    Custom,
}

impl ThemeId {
    /// Every built-in theme, in the order of the settings screen.
    pub const ALL: [ThemeId; 15] = [
        ThemeId::Dark,
        ThemeId::Light,
        ThemeId::HighContrast,
        ThemeId::Monokai,
        ThemeId::Dracula,
        ThemeId::Nord,
        ThemeId::Gruvbox,
        ThemeId::SnowyHolidays,
        ThemeId::FireworksEve,
        ThemeId::TokyoNight,
        ThemeId::MiamiDay,
        ThemeId::RioByDay,
        ThemeId::VeniceByNight,
        ThemeId::RoseGarden,
        ThemeId::ChocolateBox,
    ];

    /// Every theme including `Custom`, in the order of the settings screen.
    pub const ALL_WITH_CUSTOM: [ThemeId; 16] = [
        ThemeId::Dark,
        ThemeId::Light,
        ThemeId::HighContrast,
        ThemeId::Monokai,
        ThemeId::Dracula,
        ThemeId::Nord,
        ThemeId::Gruvbox,
        ThemeId::SnowyHolidays,
        ThemeId::FireworksEve,
        ThemeId::TokyoNight,
        ThemeId::MiamiDay,
        ThemeId::RioByDay,
        ThemeId::VeniceByNight,
        ThemeId::RoseGarden,
        ThemeId::ChocolateBox,
        ThemeId::Custom,
    ];

    /// The palette of the built-in theme (`Custom` falls back to `Dark`).
    pub fn palette(self) -> Palette {
        manifest::builtin_palette(self)
    }

    /// Whether the background is light. A custom theme counts as dark, like the one it falls back to.
    pub const fn is_light(self) -> bool {
        match self {
            ThemeId::Light
            | ThemeId::SnowyHolidays
            | ThemeId::MiamiDay
            | ThemeId::RioByDay
            | ThemeId::RoseGarden => true,
            ThemeId::Dark
            | ThemeId::HighContrast
            | ThemeId::Monokai
            | ThemeId::Dracula
            | ThemeId::Nord
            | ThemeId::Gruvbox
            | ThemeId::FireworksEve
            | ThemeId::TokyoNight
            | ThemeId::VeniceByNight
            | ThemeId::ChocolateBox
            | ThemeId::Custom => false,
        }
    }

    /// The minimum WCAG contrast ratio of every checked text pair.
    pub const fn contrast_target(self) -> f32 {
        match self {
            ThemeId::Dark
            | ThemeId::Light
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
            | ThemeId::ChocolateBox
            | ThemeId::Custom => MIN_TEXT_CONTRAST,
            ThemeId::HighContrast => MIN_HIGH_CONTRAST,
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

    /// This theme with low-vision contrast (7:1 target for text pairs, `TextMuted` mapped to
    /// `Text`) enabled or off.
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
    /// chosen fixed ANSI-256 colors; at true color and normal 16 colors it equals
    /// [`Self::palette`]. In low-vision 16-color mode its named ANSI colors are fitted to the
    /// contrast targets.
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

    /// The heading of a section in an overlay window: bold accent text on the surface.
    pub fn heading(&self) -> Style {
        self.style(Token::Accent, Token::Surface)
            .add_modifier(Modifier::BOLD)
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

    /// This theme with its felt replaced by the felt of `colour` (or the shade of it that passes
    /// the contrast tests here). Every token of the table, the texture and the cards on it follow.
    /// The field gets its frame when the new felt fades into the background of this theme, which
    /// stays around it.
    pub fn with_table(&self, colour: TableColour) -> Self {
        let Some(requested) = table::preset(colour) else {
            return *self;
        };
        match self.depth {
            ColorDepth::TrueColor => self.fit_table(colour),
            ColorDepth::Ansi256 => last_felt::get_or_fit(self, colour, Self::fit_table),
            ColorDepth::Ansi16 => self.lay_named_table(requested),
        }
    }

    fn lay_named_table(&self, requested: Swatch) -> Self {
        let target = text_target(self.id, self.low_vision);
        let gray_inks = self.vision == ColorVision::Monochrome;
        Self {
            palette: self.palette.with_table(requested),
            resolved: named_felt::lay(&self.resolved, requested, target, gray_inks),
            ..*self
        }
        .framed_in(self)
    }

    fn fit_table(&self, colour: TableColour) -> Self {
        let target = text_target(self.id, self.low_vision);
        let felt = table::felt_with_target(target, &self.palette, colour);
        assemble(
            self.id,
            self.depth,
            self.vision,
            self.low_vision,
            self.base,
            self.palette.with_table(felt.swatch),
            self.custom,
        )
        .framed_in(self)
    }

    fn framed_in(mut self, around: &Self) -> Self {
        self.resolved.field_edge = around.palette.field_edge
            || fades_into(self.resolved.table, around.resolved.background, self.depth);
        self
    }

    /// The token of the frame around the field: `Border`, or `Text` when a theme of the player has
    /// a border that fades into its background. Any theme can need the frame once the player
    /// chooses the table colour, and only `Text` is checked against the background in every theme.
    pub fn field_frame(&self) -> Token {
        if fades_into(self.resolved.border, self.resolved.background, self.depth) {
            Token::Text
        } else {
            Token::Border
        }
    }

    /// The frame and mark style of a marked face-up card on the paper of `tint`. Keeps the paper
    /// behind the frame and mixes `token` toward black or white when needed to meet the mark
    /// contrast rule against that paper.
    pub fn card_frame_style(&self, tint: CardFaceTint, token: Token) -> Style {
        card_frame::style(self, tint, token)
    }

    /// The frame and mark style of a marked empty slot on the drawn table felt. Keeps the table
    /// behind the frame and mixes `token` toward black or white when needed to meet the mark
    /// contrast rule against that felt.
    pub fn slot_frame_style(&self, token: Token) -> Style {
        card_frame::slot_style(self, token)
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
mod card_frame_tests;
#[cfg(test)]
mod golden_tests;
#[cfg(test)]
mod manifest_tests;
#[cfg(test)]
mod resolve_tests;
#[cfg(test)]
mod sixteen_tests;
#[cfg(test)]
mod tests;
