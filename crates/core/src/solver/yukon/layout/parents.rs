//! Parent and child tables for Yukon packed state codecs, derived from [`BuildRule`].

use crate::rules::BuildRule;
use crate::solver::face::{Face, KING, NONE, RANKS, is_red, rank, suit};

pub(super) const MAX_BUILD_PARENTS: usize = 3;
pub(super) const NON_KING_RANKS: u8 = RANKS - 1;
pub(super) const PARENT_1BIT_BITS: u32 = 4 * NON_KING_RANKS as u32;
pub(super) const PARENT_2BIT_LO_BITS: u32 = 64;
pub(super) const PARENT_2BIT_HI_BITS: u32 = 40;

const PARENT_2BIT_WIDTH: u32 = 2;
const PARENT_2BIT_MASK: u64 = 3;
const CARDS_IN_LO_WORD: u32 = PARENT_2BIT_LO_BITS / PARENT_2BIT_WIDTH;
const BLACK: [u8; 2] = [0, 3];
const RED: [u8; 2] = [1, 2];
const OTHER_SUITS: [[u8; 3]; 4] = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];

/// Bit index (`0..48`) of a non-king card in the 1-bit `DownSameSuit` parent mask.
#[inline]
pub(super) fn non_king_bit(card: Face) -> Option<u32> {
    let r = rank(card);
    (r < KING).then(|| u32::from(suit(card)) * u32::from(NON_KING_RANKS) + u32::from(r))
}

/// The legal build parents of `card` under `build` in fixed slot order (`NONE` for empty slots).
#[inline]
pub(super) fn build_parents(build: BuildRule, card: Face) -> [Face; MAX_BUILD_PARENTS] {
    let (s, r) = (suit(card), rank(card));
    match build {
        BuildRule::DownSameSuit => {
            if r + 1 < RANKS {
                [card + 1, NONE, NONE]
            } else {
                [NONE; MAX_BUILD_PARENTS]
            }
        }
        BuildRule::DownAlternating => {
            if r + 1 < RANKS {
                let suits = if is_red(card) { BLACK } else { RED };
                [suits[0] * RANKS + r + 1, suits[1] * RANKS + r + 1, NONE]
            } else {
                [NONE; MAX_BUILD_PARENTS]
            }
        }
        BuildRule::UpOrDownSameSuit => {
            let lo = r.checked_sub(1).map_or(NONE, |prev| s * RANKS + prev);
            let hi = if r + 1 < RANKS {
                s * RANKS + r + 1
            } else {
                NONE
            };
            [lo, hi, NONE]
        }
        BuildRule::DownOtherSuit => {
            if r + 1 < RANKS {
                let other = OTHER_SUITS[usize::from(s)];
                [
                    other[0] * RANKS + r + 1,
                    other[1] * RANKS + r + 1,
                    other[2] * RANKS + r + 1,
                ]
            } else {
                [NONE; MAX_BUILD_PARENTS]
            }
        }
    }
}

/// The legal build children that may sit directly on `top` under `build` (`NONE` for empty slots).
#[inline]
pub(super) fn build_children(build: BuildRule, top: Face) -> [Face; MAX_BUILD_PARENTS] {
    let (s, r) = (suit(top), rank(top));
    match build {
        BuildRule::DownSameSuit => {
            if r > 0 {
                [top - 1, NONE, NONE]
            } else {
                [NONE; MAX_BUILD_PARENTS]
            }
        }
        BuildRule::DownAlternating => {
            if r > 0 {
                let suits = if is_red(top) { BLACK } else { RED };
                [suits[0] * RANKS + r - 1, suits[1] * RANKS + r - 1, NONE]
            } else {
                [NONE; MAX_BUILD_PARENTS]
            }
        }
        BuildRule::UpOrDownSameSuit => {
            let lo = r.checked_sub(1).map_or(NONE, |prev| s * RANKS + prev);
            let hi = if r + 1 < RANKS {
                s * RANKS + r + 1
            } else {
                NONE
            };
            [lo, hi, NONE]
        }
        BuildRule::DownOtherSuit => {
            if r > 0 {
                let other = OTHER_SUITS[usize::from(s)];
                [
                    other[0] * RANKS + r - 1,
                    other[1] * RANKS + r - 1,
                    other[2] * RANKS + r - 1,
                ]
            } else {
                [NONE; MAX_BUILD_PARENTS]
            }
        }
    }
}

/// Sets the 2-bit parent code (`1..=3`) for `card` inside the 104-bit parent pair.
#[inline]
pub(super) fn set_code2(parents: &mut [u64; 2], card: Face, code: u64) {
    let index = u32::from(card);
    if index < CARDS_IN_LO_WORD {
        parents[0] |= code << (index * PARENT_2BIT_WIDTH);
    } else {
        parents[1] |= code << ((index - CARDS_IN_LO_WORD) * PARENT_2BIT_WIDTH);
    }
}

/// Reads the 2-bit parent code (`0..=3`) for `card` from the 104-bit parent pair.
#[inline]
pub(super) fn get_code2(parents: [u64; 2], card: Face) -> u64 {
    let index = u32::from(card);
    if index < CARDS_IN_LO_WORD {
        (parents[0] >> (index * PARENT_2BIT_WIDTH)) & PARENT_2BIT_MASK
    } else {
        (parents[1] >> ((index - CARDS_IN_LO_WORD) * PARENT_2BIT_WIDTH)) & PARENT_2BIT_MASK
    }
}
