//! Low-vision palette adjustment: enforces at least 7:1 contrast for every text pair in
//! [`TEXT_PAIRS`](super::palette::TEXT_PAIRS), maps [`Token::TextMuted`] to [`Token::Text`] (no dim
//! text), and keeps all graphics and field edges at least 3:1 across every theme and color vision
//! mode. Which tokens are fitted and to which grounds comes from
//! [`TOKEN_DATA`](super::token_data::TOKEN_DATA).

use ratatui::style::Color;

use super::contrast::{
    MIN_GRAPHIC_CONTRAST, MIN_HIGH_CONTRAST, contrast_ratio, relative_luminance,
};
use super::palette::{Palette, Swatch, Token};
use super::table::{FULL_MIX_PERCENT, mix};
use super::token_data::{LowVision, TOKEN_DATA, TokenData, TokenKind};

/// Target contrast of a dark table felt against white, keeping headroom above 7:1 for white text.
const TABLE_WHITE_TARGET: f32 = 8.5;
/// Extra headroom above 7:1 for grounds (`focus_bg`, `card_back`) so foregrounds fit cleanly.
const GROUND_HEADROOM_MARGIN: f32 = 0.5;
const GROUND_HEADROOM_TARGET: f32 = MIN_HIGH_CONTRAST + GROUND_HEADROOM_MARGIN;
const MID_LUMINANCE: f32 = 0.5;
const DARK_BG_LUMINANCE: f32 = 0.35;
const LIGHT_BACK_LUMINANCE: f32 = 0.25;
const NEAR_BLACK_LUMINANCE: f32 = 0.05;
const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

pub(super) fn push_toward(from: [u8; 3], toward: [u8; 3], bg: [u8; 3], target: f32) -> [u8; 3] {
    if contrast_ratio(from, bg) >= target {
        return from;
    }
    (1..=FULL_MIX_PERCENT)
        .map(|percent| mix(from, toward, percent))
        .find(|rgb| contrast_ratio(*rgb, bg) >= target)
        .unwrap_or(toward)
}

fn ensure_contrast(fg: Swatch, bg: [u8; 3], target: f32) -> Swatch {
    if contrast_ratio(fg.rgb, bg) >= target {
        return fg;
    }
    let toward = if contrast_ratio(WHITE, bg) >= contrast_ratio(BLACK, bg) {
        WHITE
    } else {
        BLACK
    };
    let rgb = push_toward(fg.rgb, toward, bg, target);
    let ansi16 = if rgb == WHITE || (toward == WHITE && relative_luminance(rgb) > MID_LUMINANCE) {
        Color::White
    } else if rgb == BLACK || (toward == BLACK && relative_luminance(rgb) < NEAR_BLACK_LUMINANCE) {
        Color::Black
    } else {
        fg.ansi16
    };
    Swatch { rgb, ansi16 }
}

fn ensure_against_both(fg: Swatch, bg_a: [u8; 3], bg_b: [u8; 3], target: f32) -> Swatch {
    let first = ensure_contrast(fg, bg_a, target);
    let second = ensure_contrast(first, bg_b, target);
    if contrast_ratio(second.rgb, bg_a) >= target && contrast_ratio(second.rgb, bg_b) >= target {
        return second;
    }
    let toward = if contrast_ratio(WHITE, bg_a).min(contrast_ratio(WHITE, bg_b))
        >= contrast_ratio(BLACK, bg_a).min(contrast_ratio(BLACK, bg_b))
    {
        WHITE
    } else {
        BLACK
    };
    let rgb = (1..=FULL_MIX_PERCENT)
        .map(|percent| mix(fg.rgb, toward, percent))
        .find(|rgb| contrast_ratio(*rgb, bg_a) >= target && contrast_ratio(*rgb, bg_b) >= target)
        .unwrap_or(toward);
    Swatch { rgb, ..fg }
}

fn darken_for_headroom(bg: Swatch, target: f32) -> Swatch {
    if relative_luminance(bg.rgb) >= MID_LUMINANCE {
        return bg;
    }
    let rgb = push_toward(bg.rgb, BLACK, WHITE, target);
    Swatch { rgb, ..bg }
}

fn adjust_bg_for_pair(bg: Swatch, target: f32) -> Swatch {
    if contrast_ratio(WHITE, bg.rgb) >= target || contrast_ratio(BLACK, bg.rgb) >= target {
        return bg;
    }
    let toward = if relative_luminance(bg.rgb) < DARK_BG_LUMINANCE {
        BLACK
    } else {
        WHITE
    };
    let fg = if toward == BLACK { WHITE } else { BLACK };
    let rgb = push_toward(bg.rgb, toward, fg, target);
    Swatch { rgb, ..bg }
}

fn adjust_card_back(card_back: Swatch, table: [u8; 3]) -> Swatch {
    let has_mark_headroom = |rgb: [u8; 3]| {
        contrast_ratio(WHITE, rgb) >= GROUND_HEADROOM_TARGET
            || contrast_ratio(BLACK, rgb) >= GROUND_HEADROOM_TARGET
    };
    if contrast_ratio(card_back.rgb, table) >= MIN_GRAPHIC_CONTRAST
        && has_mark_headroom(card_back.rgb)
    {
        return card_back;
    }
    let toward = if contrast_ratio(WHITE, table) >= contrast_ratio(BLACK, table) {
        WHITE
    } else {
        BLACK
    };
    let rgb = (1..=FULL_MIX_PERCENT)
        .map(|percent| mix(card_back.rgb, toward, percent))
        .find(|rgb| contrast_ratio(*rgb, table) >= MIN_GRAPHIC_CONTRAST && has_mark_headroom(*rgb))
        .unwrap_or(toward);
    let ansi16 = if rgb == WHITE
        || (toward == WHITE && relative_luminance(rgb) > LIGHT_BACK_LUMINANCE)
    {
        Color::White
    } else if rgb == BLACK || (toward == BLACK && relative_luminance(rgb) < NEAR_BLACK_LUMINANCE) {
        Color::Black
    } else {
        card_back.ansi16
    };
    Swatch { rgb, ansi16 }
}

/// The distinct grounds a token is drawn on, in the order of the three pair lists.
fn grounds(row: &TokenData) -> Vec<Token> {
    let mut grounds = Vec::new();
    for &ground in row.text.iter().chain(row.graphic).chain(row.mark) {
        if !grounds.contains(&ground) {
            grounds.push(ground);
        }
    }
    grounds
}

fn fit_against(fg: Swatch, grounds: &[Token], palette: &Palette, target: f32) -> Swatch {
    match grounds {
        [] => fg,
        [ground] => ensure_contrast(fg, palette.swatch(*ground).rgb, target),
        [first, second] => ensure_against_both(
            fg,
            palette.swatch(*first).rgb,
            palette.swatch(*second).rgb,
            target,
        ),
        more => more.iter().fold(fg, |fg, ground| {
            ensure_contrast(fg, palette.swatch(*ground).rgb, target)
        }),
    }
}

/// Fits one row of the token table to its pairs: text at 7:1, graphics and marks at 3:1.
fn fit_row(row: &TokenData, palette: &mut Palette) {
    let target = match row.kind {
        TokenKind::Ground => return,
        TokenKind::Text => MIN_HIGH_CONTRAST,
        TokenKind::Graphic | TokenKind::Mark => MIN_GRAPHIC_CONTRAST,
    };
    let fitted = fit_against(palette.swatch(row.token), &grounds(row), palette, target);
    palette.set(row.token, fitted);
}

/// Adapts `palette` so every text pair reaches 7:1, `text_muted` equals `text` (no dim text),
/// and every graphic/mark/edge pair reaches at least 3:1.
#[must_use]
pub fn remap(mut palette: Palette) -> Palette {
    palette.table = darken_for_headroom(palette.table, TABLE_WHITE_TARGET);
    palette.focus_bg = adjust_bg_for_pair(palette.focus_bg, GROUND_HEADROOM_TARGET);
    palette.card_back = adjust_card_back(palette.card_back, palette.table.rgb);

    for row in &TOKEN_DATA {
        match row.low_vision {
            LowVision::Pairs => fit_row(row, &mut palette),
            LowVision::FieldFrame | LowVision::CopiedText | LowVision::Kept => {}
        }
    }

    palette.text_muted = palette.text;
    palette.field_edge =
        contrast_ratio(palette.table.rgb, palette.background.rgb) < MIN_GRAPHIC_CONTRAST;
    palette.border = ensure_against_both(
        palette.border,
        palette.background.rgb,
        palette.surface.rgb,
        MIN_GRAPHIC_CONTRAST,
    );
    palette
}
