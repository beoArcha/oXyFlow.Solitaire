//! Reference RGB values of the 16 named ANSI colours, and RGB to the nearest ANSI 256-colour index.

use ratatui::style::Color;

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

pub(super) const ANSI16_COUNT: usize = 16;
pub(super) const ANSI256_FIRST: u8 = 16;
pub(super) const ANSI256_CUBE_END: u8 = 231;
pub(super) const ANSI256_GRAY_START: u8 = 232;
pub(super) const ANSI256_LAST: u8 = 255;

const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const CUBE_SIDE: usize = CUBE_LEVELS.len();
const CUBE_RED_STRIDE: usize = CUBE_SIDE * CUBE_SIDE;
const ANSI256_CUBE_COUNT: usize = CUBE_SIDE * CUBE_SIDE * CUBE_SIDE;
const ANSI256_GRAY_COUNT: u8 = ANSI256_LAST - ANSI256_GRAY_START + 1;
const GRAY_BASE: u8 = 8;
const GRAY_STEP: u8 = 10;

/// Reference RGB value of an ANSI 256-color index, matching the SVG/PNG exporter.
#[must_use]
pub fn ansi256_rgb(index: u8) -> [u8; 3] {
    match index {
        0..ANSI256_FIRST => ANSI16_REFERENCE[usize::from(index)],
        ANSI256_FIRST..=ANSI256_CUBE_END => {
            let cube = usize::from(index - ANSI256_FIRST);
            [
                CUBE_LEVELS[cube / CUBE_RED_STRIDE],
                CUBE_LEVELS[(cube / CUBE_SIDE) % CUBE_SIDE],
                CUBE_LEVELS[cube % CUBE_SIDE],
            ]
        }
        ANSI256_GRAY_START..=ANSI256_LAST => {
            let gray = GRAY_BASE + (index - ANSI256_GRAY_START) * GRAY_STEP;
            [gray, gray, gray]
        }
    }
}

pub(super) const fn squared_distance(a: [u8; 3], b: [u8; 3]) -> u32 {
    let dr = a[0] as i32 - b[0] as i32;
    let dg = a[1] as i32 - b[1] as i32;
    let db = a[2] as i32 - b[2] as i32;
    (dr * dr + dg * dg + db * db) as u32
}

/// Converts an RGB color to the closest ANSI 256-color index.
///
/// Searches the 6 × 6 × 6 color cube (indices 16..=231) and the gray ramp
/// (indices 232..=255) by squared Euclidean distance. Never returns 0..=15.
#[must_use]
pub fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    let target = [r, g, b];
    let mut best_index = ANSI256_FIRST;
    let mut best_dist = u32::MAX;

    for cube_idx in 0..ANSI256_CUBE_COUNT {
        let ri = cube_idx / CUBE_RED_STRIDE;
        let gi = (cube_idx / CUBE_SIDE) % CUBE_SIDE;
        let bi = cube_idx % CUBE_SIDE;
        let candidate = [CUBE_LEVELS[ri], CUBE_LEVELS[gi], CUBE_LEVELS[bi]];
        let dist = squared_distance(target, candidate);
        if dist < best_dist {
            best_dist = dist;
            best_index = ANSI256_FIRST + cube_idx as u8;
        }
    }

    for i in 0..ANSI256_GRAY_COUNT {
        let v = GRAY_BASE + GRAY_STEP * i;
        let dist = squared_distance(target, [v, v, v]);
        if dist < best_dist {
            best_dist = dist;
            best_index = ANSI256_GRAY_START + i;
        }
    }

    best_index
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
