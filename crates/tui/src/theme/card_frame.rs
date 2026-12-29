//! Frame and mark colors for marked face-up cards and empty slots, resolved against the ground
//! that is really drawn (card paper or table felt) so neither shows a mismatched frame background.

use ratatui::style::{Color, Style};

use super::ansi::{ansi16_rgb, ansi256_rgb, rgb_to_ansi256};
use super::builder::tint_index;
use super::candidates::CandidateSpace;
use super::contrast::{MIN_GRAPHIC_CONTRAST, contrast_ratio};
use super::low_vision::push_toward;
use super::palette::{Swatch, Token};
use super::{CardFaceTint, ColorVision, Theme, face};
use crate::caps::ColorDepth;

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

fn paper_swatch(theme: &Theme, tint: CardFaceTint) -> Swatch {
    if tint == CardFaceTint::Theme {
        return theme.resolved.card_face;
    }
    if theme.depth == ColorDepth::Ansi256 {
        return theme.resolved_suits[tint_index(tint)].face;
    }
    face::face_colors(tint, &theme.palette).face
}

fn emitted_rgb(swatch: Swatch, depth: ColorDepth) -> [u8; 3] {
    match depth {
        ColorDepth::TrueColor => swatch.rgb,
        ColorDepth::Ansi256 => {
            let [r, g, b] = swatch.rgb;
            ansi256_rgb(rgb_to_ansi256(r, g, b))
        }
        ColorDepth::Ansi16 => ansi16_rgb(swatch.ansi16).unwrap_or(swatch.rgb),
    }
}

fn adapt_toward(origin: [u8; 3], ground: [u8; 3], target: f32) -> [u8; 3] {
    let toward = if contrast_ratio(BLACK, ground) >= contrast_ratio(WHITE, ground) {
        BLACK
    } else {
        WHITE
    };
    push_toward(origin, toward, ground, target)
}

fn resolve_ansi256(origin: Swatch, ground: Swatch, target: f32) -> Color {
    let ground_rgb = emitted_rgb(ground, ColorDepth::Ansi256);
    if contrast_ratio(emitted_rgb(origin, ColorDepth::Ansi256), ground_rgb) >= target {
        return origin.resolve(ColorDepth::Ansi256);
    }
    let adapted = adapt_toward(origin.rgb, ground_rgb, target);
    let space = CandidateSpace::Ansi256;
    let ground_index = space.nearest_index(ground_rgb);
    let index = space
        .nearest_index_meeting(adapted, ground_index, target)
        .unwrap_or_else(|| space.nearest_index(adapted));
    Color::Indexed(index)
}

fn resolve_ansi16(origin: Swatch, ground: Swatch, target: f32, monochrome: bool) -> Color {
    let ground_rgb = emitted_rgb(ground, ColorDepth::Ansi16);
    let current = emitted_rgb(origin, ColorDepth::Ansi16);
    let is_gray = current[0] == current[1] && current[1] == current[2];
    if contrast_ratio(current, ground_rgb) >= target && (!monochrome || is_gray) {
        return origin.ansi16;
    }
    let adapted = adapt_toward(origin.rgb, ground_rgb, target);
    let space = CandidateSpace::Ansi16 { monochrome };
    let ground_index = CandidateSpace::Ansi16 { monochrome: false }.nearest_index(ground_rgb);
    let index = space
        .nearest_index_meeting(adapted, ground_index, target)
        .unwrap_or_else(|| space.nearest_index(adapted));
    space.resolved_swatch(origin, index).ansi16
}

fn style_on_ground(theme: &Theme, ground: Swatch, token: Token) -> Style {
    let origin = theme.resolved.swatch(token);
    let target = MIN_GRAPHIC_CONTRAST;
    let fg = match theme.depth {
        ColorDepth::TrueColor => {
            let [r, g, b] = adapt_toward(origin.rgb, ground.rgb, target);
            Color::Rgb(r, g, b)
        }
        ColorDepth::Ansi256 => resolve_ansi256(origin, ground, target),
        ColorDepth::Ansi16 => resolve_ansi16(
            origin,
            ground,
            target,
            theme.vision == ColorVision::Monochrome,
        ),
    };
    Style::new().fg(fg).bg(ground.resolve(theme.depth))
}

/// The frame and mark style for a marked face-up card on the paper of `tint`.
pub(super) fn style(theme: &Theme, tint: CardFaceTint, token: Token) -> Style {
    style_on_ground(theme, paper_swatch(theme, tint), token)
}

/// The frame and mark style for a marked empty slot on the drawn table felt.
pub(super) fn slot_style(theme: &Theme, token: Token) -> Style {
    style_on_ground(theme, theme.resolved.table, token)
}
