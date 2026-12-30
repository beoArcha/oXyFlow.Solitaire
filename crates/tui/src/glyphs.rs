//! Symbols for markers and card suits in the Unicode and ASCII sets. `Glyphs::new` is the plain set
//! of a mode (`Font` draws the Unicode set); `Glyphs::styled` adds the card styles of the settings:
//! the suit symbols and rank labels of a front, the tile of a back and, in `Font` mode, the Private
//! Use Area glyphs of the oXySol card font. The Unicode set uses only WGL4 symbols, which every
//! common terminal font draws.

use oxysol_core::achievements::AchievementIcon;
use oxysol_core::{Color as SuitColor, Rank, Suit};
use ratatui::buffer::Buffer;
use ratatui::widgets::BorderType;

pub use crate::glyph_mode::GlyphMode;
#[cfg(test)]
pub use crate::wgl4::is_wgl4;

use crate::card_style::{BackStyle, CardStyles, FrontStyle};
use crate::solver::Proof;
use crate::theme::Token;

/// The symbols one glyph mode draws with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyphs {
    pub unicode: bool,
    /// Whether the card font is in use: `Font` mode with a style. Never set without a style.
    pub font: bool,
    /// The front style the suit symbols come from, if any.
    pub front: Option<&'static FrontStyle>,
    /// The back style the tile comes from, if any.
    pub back: Option<&'static BackStyle>,
    pub suits: [&'static str; 4],
    pub focus_left: &'static str,
    pub focus_right: &'static str,
    pub selected: &'static str,
    /// Drawn in both top corners of a drop target and in the middle of an empty target slot.
    pub target: &'static str,
    /// Top-row marker of the card a hint moves.
    pub hint_source: &'static str,
    /// Top-row marker of the pile a hint moves to.
    pub hint_target: &'static str,
    /// Placeholder of an empty stock that can be turned over again.
    pub recycle: &'static str,
    /// Placeholder of an empty stock with no pass left.
    pub spent: &'static str,
    pub face_down: &'static str,
    /// Halo around the focused card.
    pub aura_focus: &'static str,
    /// Halo around the picked-up run.
    pub aura_carry: &'static str,
    /// Weaker halo around a valid drop target.
    pub aura_target: &'static str,
    /// Vertical line that separates a side panel from the board.
    pub edge: &'static str,
    /// The groove of a scroll bar.
    pub scroll_track: &'static str,
    /// The thumb of a scroll bar, which marks the visible part of the text.
    pub scroll_thumb: &'static str,
    /// Sign of an entry of the possible moves panel that can be run now.
    pub entry_on: &'static str,
    /// Sign of an entry of the possible moves panel that cannot be run now.
    pub entry_off: &'static str,
    /// Sign of a game proved winnable by the solver: the card font's check mark in `Font` mode,
    /// `√` in Unicode (WGL4) and `+` in ASCII.
    pub proof_winnable: &'static str,
    /// Sign of a game proved unwinnable by the solver.
    pub proof_unwinnable: &'static str,
    /// Sign of a game with no proof either way, for example when the solver reached its
    /// limit or no worker answered.
    pub proof_unknown: &'static str,
    /// Sign of a game not checked by the solver.
    pub proof_unchecked: &'static str,
    /// Separator between two parts of a window title, such as "Help · Rules".
    pub title_separator: &'static str,
    /// Mark of a popular game in the game menu.
    pub star: &'static str,
    /// Mark of a game in the favourites.
    pub favourite: &'static str,
    /// Mark of a game that is not in the favourites.
    pub not_favourite: &'static str,
    /// Sign of an achievement that has not been earned yet.
    pub achievement_unearned: &'static str,
    /// The listen button of a silent sample, inside its brackets.
    pub listen_play: &'static str,
    /// The listen button of a playing sample, inside its brackets.
    pub listen_stop: &'static str,
    /// Sign of the piece that plays now in the player window.
    pub now_playing: &'static str,
    pub border: BorderType,
}

const UNICODE: Glyphs = Glyphs {
    unicode: true,
    font: false,
    front: None,
    back: None,
    suits: ["♣", "♦", "♥", "♠"],
    focus_left: "►",
    focus_right: "◄",
    selected: "●",
    target: "+",
    hint_source: "?→",
    hint_target: "→?",
    recycle: "↑",
    spent: "x",
    face_down: "▒",
    aura_focus: "░",
    aura_carry: "▓",
    aura_target: "·",
    edge: "│",
    scroll_track: "░",
    scroll_thumb: "█",
    entry_on: "•",
    entry_off: "×",
    proof_winnable: "√",
    proof_unwinnable: "×",
    proof_unknown: "?",
    proof_unchecked: "·",
    title_separator: "·",
    star: "*",
    favourite: "♥",
    not_favourite: "·",
    achievement_unearned: "·",
    listen_play: "♪",
    listen_stop: "■",
    now_playing: "♫",
    border: BorderType::Plain,
};

/// The check mark `oXySol Mono` already has; WGL4 does not have it, so only Font mode may use it.
const FONT_PROOF_WINNABLE: &str = "✓";

const ASCII: Glyphs = Glyphs {
    unicode: false,
    font: false,
    front: None,
    back: None,
    suits: ["c", "d", "h", "s"],
    focus_left: ">",
    focus_right: "<",
    selected: "*",
    target: "+",
    hint_source: "?>",
    hint_target: ">?",
    recycle: "^",
    spent: "x",
    face_down: "#",
    aura_focus: ":",
    aura_carry: "=",
    aura_target: ".",
    edge: "|",
    scroll_track: ":",
    scroll_thumb: "#",
    entry_on: "o",
    entry_off: "x",
    proof_winnable: "+",
    proof_unwinnable: "x",
    proof_unknown: "?",
    proof_unchecked: ".",
    title_separator: "-",
    star: "*",
    favourite: "!",
    not_favourite: ".",
    achievement_unearned: "-",
    listen_play: "p",
    listen_stop: "#",
    now_playing: "~",
    border: BorderType::Plain,
};

impl Glyphs {
    /// The symbol set of a glyph mode.
    pub fn new(mode: GlyphMode) -> Self {
        match mode {
            GlyphMode::Font | GlyphMode::Unicode => UNICODE,
            GlyphMode::Ascii => ASCII,
        }
    }

    /// The set of a mode with the symbols of the front and the back style with these ids. An
    /// id that is not a style falls back to the default style.
    pub fn styled(mode: GlyphMode, front: &str, back: &str) -> Self {
        let styles = CardStyles::embedded();
        let mut glyphs = Self::new(mode);
        if let Some(front) = styles.front_or_default(front) {
            glyphs.suits = front.suit_symbols(mode);
            glyphs.front = Some(front);
        }
        if let Some(back) = styles.back_or_default(back) {
            glyphs.face_down = back.tile(mode);
            glyphs.back = Some(back);
        }
        glyphs.font = mode == GlyphMode::Font && (glyphs.front.is_some() || glyphs.back.is_some());
        if glyphs.font {
            glyphs.proof_winnable = FONT_PROOF_WINNABLE;
        }
        glyphs
    }

    /// The mode the set draws: `Font` only when the card font is in use.
    pub fn mode(&self) -> GlyphMode {
        if self.font {
            GlyphMode::Font
        } else if self.unicode {
            GlyphMode::Unicode
        } else {
            GlyphMode::Ascii
        }
    }

    /// The label the front style gives to a rank; `None` keeps the localized label.
    pub fn rank_label(&self, rank: Rank) -> Option<&'static str> {
        self.front.and_then(|front| front.rank_label(rank))
    }

    /// The token of the color a suit is drawn in.
    pub fn suit_token(&self, suit: Suit) -> Token {
        self.front.map_or_else(
            || match suit.color() {
                SuitColor::Red => Token::CardRed,
                SuitColor::Black => Token::CardBlack,
            },
            |front| front.suit(suit).token,
        )
    }

    /// The symbol of a suit.
    pub fn suit(&self, suit: Suit) -> &'static str {
        match suit {
            Suit::Clubs => self.suits[0],
            Suit::Diamonds => self.suits[1],
            Suit::Hearts => self.suits[2],
            Suit::Spades => self.suits[3],
        }
    }

    /// The sign that marks a solver proof.
    pub fn proof_mark(&self, proof: Option<Proof>) -> &'static str {
        match proof {
            Some(Proof::Winnable) => self.proof_winnable,
            Some(Proof::Unwinnable) => self.proof_unwinnable,
            Some(Proof::Unknown) => self.proof_unknown,
            None => self.proof_unchecked,
        }
    }

    /// The icon of an achievement in the active glyph mode.
    pub const fn achievement_icon(&self, icon: AchievementIcon) -> &'static str {
        if self.unicode {
            icon.unicode
        } else {
            icon.ascii
        }
    }

    /// The listen button sign: play while silent, stop while this row's sample plays.
    pub const fn listen_icon(&self, playing: bool) -> &'static str {
        if playing {
            self.listen_stop
        } else {
            self.listen_play
        }
    }

    /// The sign shown for an achievement: its icon when earned, else
    /// [`Self::achievement_unearned`].
    pub const fn achievement_sign(&self, icon: AchievementIcon, earned: bool) -> &'static str {
        if earned {
            self.achievement_icon(icon)
        } else {
            self.achievement_unearned
        }
    }
}

/// The ASCII stand-in for a sign that the texts of the game use, or `None` for any other symbol.
pub(crate) fn plain_sign(symbol: &str) -> Option<&'static str> {
    Some(match symbol {
        "–" | "—" => "-",
        "·" => "|",
        "•" => "*",
        "„" | "“" | "”" | "«" | "»" => "\"",
        "‘" | "’" => "'",
        "↑" => "^",
        "↓" => "v",
        _ => return None,
    })
}

/// ASCII mode for the signs inside texts, on the finished frame: the texts of every language keep
/// their dashes, dots and quotation marks, and a plain sign takes the same one cell, so no layout
/// depends on the mode. Letters stay, because they are the language.
pub(crate) fn make_signs_plain(buf: &mut Buffer) {
    for cell in &mut buf.content {
        if let Some(sign) = plain_sign(cell.symbol()) {
            cell.set_symbol(sign);
        }
    }
}

#[cfg(test)]
mod tests;
