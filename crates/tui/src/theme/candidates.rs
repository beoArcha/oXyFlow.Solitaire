//! Candidate color lists for palette resolution: the fixed ANSI-256 indices (16..=255) or the
//! named ANSI-16 colors allowed for a mode (all sixteen, or the four grays in monochrome).

use std::sync::OnceLock;

use ratatui::style::Color;

use super::ansi::{ANSI16_REFERENCE, ansi16_rgb, ansi256_rgb, rgb_to_ansi256};
use super::contrast::relative_luminance;
use super::palette::Swatch;

const ANSI256_FIRST: u8 = 16;
const ANSI256_LAST: u8 = 255;
const ANSI256_COUNT: usize = 240;
const ANSI256_BLACK: u8 = 16;
const ANSI256_WHITE: u8 = 231;
const ANSI16_COUNT: usize = 16;
const ANSI16_BLACK: u8 = 0;
const ANSI16_WHITE: u8 = 15;

/// The candidate colors a palette resolver may choose from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CandidateSpace {
    Ansi16 { monochrome: bool },
    Ansi256,
}

impl CandidateSpace {
    pub(super) fn rgb(self, index: u8) -> [u8; 3] {
        match self {
            Self::Ansi16 { .. } => ANSI16_REFERENCE[usize::from(index)],
            Self::Ansi256 => ansi256_rgb(index),
        }
    }

    fn contains(self, index: u8) -> bool {
        match self {
            Self::Ansi16 { monochrome } => {
                if index >= ANSI16_COUNT as u8 {
                    return false;
                }
                if !monochrome {
                    return true;
                }
                let [r, g, b] = ANSI16_REFERENCE[usize::from(index)];
                r == g && g == b
            }
            Self::Ansi256 => (ANSI256_FIRST..=ANSI256_LAST).contains(&index),
        }
    }

    pub(super) fn origin_rgb(self, swatch: Swatch) -> [u8; 3] {
        match self {
            Self::Ansi16 { .. } => ansi16_rgb(swatch.ansi16).unwrap_or(swatch.rgb),
            Self::Ansi256 => swatch.rgb,
        }
    }

    pub(super) fn resolved_swatch(self, swatch: Swatch, index: u8) -> Swatch {
        match self {
            Self::Ansi16 { .. } => Swatch {
                ansi16: ansi16_color(index),
                ..swatch
            },
            Self::Ansi256 => Swatch {
                rgb: ansi256_rgb(index),
                ..swatch
            },
        }
    }

    pub(super) fn sorted_candidates(self, origin: [u8; 3]) -> Vec<u8> {
        let mut candidates: Vec<u8> = match self {
            Self::Ansi16 { .. } => (0..ANSI16_COUNT as u8)
                .filter(|&index| self.contains(index))
                .collect(),
            Self::Ansi256 => (ANSI256_FIRST..=ANSI256_LAST).collect(),
        };
        candidates.sort_by_key(|&index| (dist_sq(origin, self.rgb(index)), index));
        candidates
    }

    pub(super) fn contrast(self, a: u8, b: u8) -> f32 {
        let (la, lb) = match self {
            Self::Ansi16 { .. } => {
                let luminances = luminances16();
                (luminances[usize::from(a)], luminances[usize::from(b)])
            }
            Self::Ansi256 => {
                let luminances = luminances256();
                (
                    luminances[usize::from(a - ANSI256_FIRST)],
                    luminances[usize::from(b - ANSI256_FIRST)],
                )
            }
        };
        let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
        (lighter + 0.05) / (darker + 0.05)
    }

    pub(super) fn supports(self, ground: u8, need: f32) -> bool {
        let black = match self {
            Self::Ansi16 { .. } => ANSI16_BLACK,
            Self::Ansi256 => ANSI256_BLACK,
        };
        let white = match self {
            Self::Ansi16 { .. } => ANSI16_WHITE,
            Self::Ansi256 => ANSI256_WHITE,
        };
        self.contrast(ground, black) >= need || self.contrast(ground, white) >= need
    }

    pub(super) fn nearest_index_meeting(
        self,
        origin: [u8; 3],
        ground: u8,
        target: f32,
    ) -> Option<u8> {
        self.sorted_candidates(origin)
            .into_iter()
            .find(|&index| self.contrast(index, ground) >= target)
    }

    pub(super) fn nearest_contrasting(
        self,
        candidates: &[u8],
        ground: u8,
        target: f32,
    ) -> Option<u8> {
        candidates
            .iter()
            .copied()
            .find(|&index| self.contrast(index, ground) >= target)
    }

    pub(super) fn nearest_supporting(self, candidates: &[u8], need: f32) -> Option<u8> {
        candidates
            .iter()
            .copied()
            .find(|&index| self.supports(index, need))
    }

    pub(super) fn nearest_index(self, rgb: [u8; 3]) -> u8 {
        match self {
            Self::Ansi256 => rgb_to_ansi256(rgb[0], rgb[1], rgb[2]),
            Self::Ansi16 { .. } => self.sorted_candidates(rgb).first().copied().unwrap_or(0),
        }
    }
}

pub(super) fn nearest_index_meeting(origin: [u8; 3], ground: u8, target: f32) -> Option<u8> {
    CandidateSpace::Ansi256.nearest_index_meeting(origin, ground, target)
}

fn luminances16() -> &'static [f32; ANSI16_COUNT] {
    static LUMINANCES: OnceLock<[f32; ANSI16_COUNT]> = OnceLock::new();
    LUMINANCES
        .get_or_init(|| std::array::from_fn(|index| relative_luminance(ANSI16_REFERENCE[index])))
}

fn luminances256() -> &'static [f32; ANSI256_COUNT] {
    static LUMINANCES: OnceLock<[f32; ANSI256_COUNT]> = OnceLock::new();
    LUMINANCES.get_or_init(|| {
        std::array::from_fn(|offset| relative_luminance(ansi256_rgb(ANSI256_FIRST + offset as u8)))
    })
}

pub(super) fn dist_sq(a: [u8; 3], b: [u8; 3]) -> u64 {
    let dr = i32::from(a[0]) - i32::from(b[0]);
    let dg = i32::from(a[1]) - i32::from(b[1]);
    let db = i32::from(a[2]) - i32::from(b[2]);
    (dr * dr + dg * dg + db * db) as u64
}

const fn ansi16_color(index: u8) -> Color {
    match index {
        0 => Color::Black,
        1 => Color::Red,
        2 => Color::Green,
        3 => Color::Yellow,
        4 => Color::Blue,
        5 => Color::Magenta,
        6 => Color::Cyan,
        7 => Color::Gray,
        8 => Color::DarkGray,
        9 => Color::LightRed,
        10 => Color::LightGreen,
        11 => Color::LightYellow,
        12 => Color::LightBlue,
        13 => Color::LightMagenta,
        14 => Color::LightCyan,
        _ => Color::White,
    }
}
