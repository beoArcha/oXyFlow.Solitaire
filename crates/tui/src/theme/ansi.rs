//! Reference RGB values of the 16 named ANSI colours, and RGB to the nearest ANSI 256-colour index.

use std::sync::OnceLock;

use ratatui::style::Color;

use super::contrast::relative_luminance;
use super::palette::{Palette, Swatch, Token};

/// Reference RGB values of the 16 named ANSI colors, matching the SVG/PNG exporter's system
/// palette.
pub const ANSI16_REFERENCE: [[u8; 3]; 16] = [
    [0, 0, 0],
    [205, 49, 49],
    [13, 188, 121],
    [229, 229, 16],
    [36, 114, 200],
    [188, 63, 188],
    [17, 168, 205],
    [229, 229, 229],
    [102, 102, 102],
    [241, 76, 76],
    [35, 209, 139],
    [245, 245, 67],
    [59, 142, 234],
    [214, 112, 214],
    [41, 184, 219],
    [255, 255, 255],
];

/// Resolves a named ANSI-16 color to its reference RGB value, or `None` for non-16-color
/// variants.
#[must_use]
pub const fn ansi16_rgb(color: Color) -> Option<[u8; 3]> {
    let index = match color {
        Color::Black => 0,
        Color::Red => 1,
        Color::Green => 2,
        Color::Yellow => 3,
        Color::Blue => 4,
        Color::Magenta => 5,
        Color::Cyan => 6,
        Color::Gray => 7,
        Color::DarkGray => 8,
        Color::LightRed => 9,
        Color::LightGreen => 10,
        Color::LightYellow => 11,
        Color::LightBlue => 12,
        Color::LightMagenta => 13,
        Color::LightCyan => 14,
        Color::White => 15,
        Color::Reset | Color::Rgb(_, _, _) | Color::Indexed(_) => return None,
    };
    Some(ANSI16_REFERENCE[index])
}

const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const ANSI256_FIRST: u8 = 16;
const ANSI256_LAST: u8 = 255;
const ANSI256_COUNT: usize = 240;
const ANSI256_BLACK: u8 = 16;
const ANSI256_WHITE: u8 = 231;

/// Reference RGB value of an ANSI 256-color index, matching the SVG/PNG exporter.
#[must_use]
pub fn ansi256_rgb(index: u8) -> [u8; 3] {
    match index {
        0..=15 => ANSI16_REFERENCE[usize::from(index)],
        16..=231 => {
            let cube = usize::from(index - 16);
            [
                CUBE_LEVELS[cube / 36],
                CUBE_LEVELS[(cube / 6) % 6],
                CUBE_LEVELS[cube % 6],
            ]
        }
        232..=255 => {
            let gray = 8 + (index - 232) * 10;
            [gray, gray, gray]
        }
    }
}

const fn squared_distance(r1: u8, g1: u8, b1: u8, r2: u8, g2: u8, b2: u8) -> u32 {
    let dr = r1 as i32 - r2 as i32;
    let dg = g1 as i32 - g2 as i32;
    let db = b1 as i32 - b2 as i32;
    (dr * dr + dg * dg + db * db) as u32
}

/// Converts an RGB color to the closest ANSI 256-color index.
///
/// Searches the 6 × 6 × 6 color cube (indices 16..=231) and the gray ramp
/// (indices 232..=255) by squared Euclidean distance. Never returns 0..=15.
#[must_use]
pub fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    let mut best_index = 16;
    let mut best_dist = u32::MAX;

    for cube_idx in 0..216 {
        let ri = cube_idx / 36;
        let gi = (cube_idx / 6) % 6;
        let bi = cube_idx % 6;
        let cr = CUBE_LEVELS[ri];
        let cg = CUBE_LEVELS[gi];
        let cb = CUBE_LEVELS[bi];
        let dist = squared_distance(r, g, b, cr, cg, cb);
        if dist < best_dist {
            best_dist = dist;
            best_index = 16 + cube_idx as u8;
        }
    }

    for i in 0..24 {
        let v = 8 + 10 * i;
        let dist = squared_distance(r, g, b, v, v, v);
        if dist < best_dist {
            best_dist = dist;
            best_index = 232 + i;
        }
    }

    best_index
}

pub(super) fn sorted_candidates(origin: [u8; 3]) -> Vec<u8> {
    let mut candidates: Vec<u8> = (ANSI256_FIRST..=ANSI256_LAST).collect();
    candidates.sort_by_key(|&index| (dist_sq(origin, ansi256_rgb(index)), index));
    candidates
}

pub(super) fn nearest_index(rgb: [u8; 3]) -> u8 {
    rgb_to_ansi256(rgb[0], rgb[1], rgb[2])
}

pub(super) fn nearest_swatch(swatch: Swatch) -> Swatch {
    Swatch {
        rgb: ansi256_rgb(nearest_index(swatch.rgb)),
        ..swatch
    }
}

pub(super) fn nearest_index_meeting(origin: [u8; 3], ground: u8, target: f32) -> Option<u8> {
    sorted_candidates(origin)
        .into_iter()
        .find(|&index| contrast_indices(index, ground) >= target)
}

pub(super) fn nearest_palette(palette: &Palette) -> Palette {
    let mut resolved = *palette;
    for token in Token::ALL {
        resolved.set(token, nearest_swatch(palette.swatch(token)));
    }
    resolved
}

pub(super) fn nearest_contrasting(candidates: &[u8], ground: u8, target: f32) -> Option<u8> {
    candidates
        .iter()
        .copied()
        .find(|&index| contrast_indices(index, ground) >= target)
}

pub(super) fn nearest_supporting(candidates: &[u8], need: f32) -> Option<u8> {
    candidates
        .iter()
        .copied()
        .find(|&index| supports(index, need))
}

pub(super) fn supports(ground: u8, need: f32) -> bool {
    contrast_indices(ground, ANSI256_BLACK) >= need
        || contrast_indices(ground, ANSI256_WHITE) >= need
}

fn luminances() -> &'static [f32; ANSI256_COUNT] {
    static LUMINANCES: OnceLock<[f32; ANSI256_COUNT]> = OnceLock::new();
    LUMINANCES.get_or_init(|| {
        std::array::from_fn(|offset| relative_luminance(ansi256_rgb(ANSI256_FIRST + offset as u8)))
    })
}

pub(super) fn contrast_indices(a: u8, b: u8) -> f32 {
    let luminances = luminances();
    let la = luminances[usize::from(a - ANSI256_FIRST)];
    let lb = luminances[usize::from(b - ANSI256_FIRST)];
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

pub(super) fn dist_sq(a: [u8; 3], b: [u8; 3]) -> u64 {
    let dr = i32::from(a[0]) - i32::from(b[0]);
    let dg = i32::from(a[1]) - i32::from(b[1]);
    let db = i32::from(a[2]) - i32::from(b[2]);
    (dr * dr + dg * dg + db * db) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_to_ansi256_card_examples() {
        assert_eq!(rgb_to_ansi256(0, 0, 0), 16);
        assert_eq!(rgb_to_ansi256(255, 255, 255), 231);
        assert_eq!(rgb_to_ansi256(255, 0, 0), 196);
        assert_eq!(rgb_to_ansi256(128, 128, 128), 244);
        assert_eq!(rgb_to_ansi256(95, 135, 175), 67);
    }

    #[test]
    fn test_never_returns_system_colors() {
        for r in [0, 64, 128, 192, 255] {
            for g in [0, 64, 128, 192, 255] {
                for b in [0, 64, 128, 192, 255] {
                    assert!(rgb_to_ansi256(r, g, b) >= 16);
                }
            }
        }
    }
}
