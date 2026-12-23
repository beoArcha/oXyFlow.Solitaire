//! Parent and child tables for Yukon packed state codecs, derived from [`BuildRule`].

use crate::rules::BuildRule;
use crate::solver_models::board::{BLACK_SUITS, RED_SUITS};
use crate::solver_models::face::{Face, KING, NONE, RANKS, is_red, rank, suit};

pub(super) const MAX_BUILD_PARENTS: usize = 3;
pub(super) const NON_KING_RANKS: u8 = RANKS - 1;
pub(super) const PARENT_1BIT_BITS: u32 = 4 * NON_KING_RANKS as u32;
pub(super) const PARENT_2BIT_LO_BITS: u32 = 64;
pub(super) const PARENT_2BIT_HI_BITS: u32 = 40;

const PARENT_2BIT_WIDTH: u32 = 2;
const PARENT_2BIT_MASK: u64 = 3;
const CARDS_IN_LO_WORD: u32 = PARENT_2BIT_LO_BITS / PARENT_2BIT_WIDTH;
const OTHER_SUITS: [[u8; 3]; 4] = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];

/// Bit index (`0..48`) of a non-king card in the 1-bit `DownSameSuit` parent mask.
#[inline]
pub(super) fn non_king_bit(card: Face) -> Option<u32> {
    let r = rank(card);
    (r < KING).then(|| u32::from(suit(card)) * u32::from(NON_KING_RANKS) + u32::from(r))
}

fn down_targets(build: BuildRule, card: Face, target_rank: u8) -> [Face; MAX_BUILD_PARENTS] {
    let s = suit(card);
    match build {
        BuildRule::DownSameSuit => [s * RANKS + target_rank, NONE, NONE],
        BuildRule::DownAlternating => {
            let suits = if is_red(card) { BLACK_SUITS } else { RED_SUITS };
            [
                suits[0] * RANKS + target_rank,
                suits[1] * RANKS + target_rank,
                NONE,
            ]
        }
        BuildRule::DownOtherSuit => {
            let other = OTHER_SUITS[usize::from(s)];
            [
                other[0] * RANKS + target_rank,
                other[1] * RANKS + target_rank,
                other[2] * RANKS + target_rank,
            ]
        }
        BuildRule::UpOrDownSameSuit => [NONE; MAX_BUILD_PARENTS],
    }
}

fn up_or_down_targets(card: Face) -> [Face; MAX_BUILD_PARENTS] {
    let (s, r) = (suit(card), rank(card));
    let lo = r.checked_sub(1).map_or(NONE, |prev| s * RANKS + prev);
    let hi = if r + 1 < RANKS {
        s * RANKS + r + 1
    } else {
        NONE
    };
    [lo, hi, NONE]
}

/// The legal build parents of `card` under `build` in fixed slot order (`NONE` for empty slots).
#[inline]
pub(super) fn build_parents(build: BuildRule, card: Face) -> [Face; MAX_BUILD_PARENTS] {
    if matches!(build, BuildRule::UpOrDownSameSuit) {
        return up_or_down_targets(card);
    }
    let r = rank(card);
    if r + 1 < RANKS {
        down_targets(build, card, r + 1)
    } else {
        [NONE; MAX_BUILD_PARENTS]
    }
}

/// The legal build children that may sit directly on `top` under `build` (`NONE` for empty slots).
#[inline]
pub(super) fn build_children(build: BuildRule, top: Face) -> [Face; MAX_BUILD_PARENTS] {
    if matches!(build, BuildRule::UpOrDownSameSuit) {
        return up_or_down_targets(top);
    }
    let r = rank(top);
    if r > 0 {
        down_targets(build, top, r - 1)
    } else {
        [NONE; MAX_BUILD_PARENTS]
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
