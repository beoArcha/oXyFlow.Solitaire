//! One position in a packed [`Word`]: fields of fixed width, written and read in the same order,
//! lowest bits first, with a check in the bits that remain. The layout, the list of fields, belongs
//! to each game.
//!
//! The check is the payload cut into slices as wide as the check (up to 64 bits), all combined with
//! exclusive or; any spare bits beyond those 64 must stay zero. It catches every single flipped bit
//! and any damage inside the payload that spans no more bits than the check has. It misses flips
//! that cancel out: two at the same place of two slices, or one in a slice and one at the same
//! place of the check.

const LIMB_BITS: u32 = u64::BITS;
/// Makes an all-zero word fail the check.
const CHECK_SEED: u64 = 1;

/// Fixed-width storage for one packed position. Only widths with a solver user implement it.
pub(super) trait Word: Copy + Eq {
    const BITS: u32;
    const ZERO: Self;

    fn get(&self, offset: u32, width: u32) -> u64;
    fn set(&mut self, offset: u32, width: u32, value: u64);
}

fn low_bits(width: u32) -> u64 {
    1_u64.checked_shl(width).map_or(u64::MAX, |bit| bit - 1)
}

#[inline]
fn get_limbs(limbs: &[u64], offset: u32, width: u32) -> u64 {
    let Ok(limb) = usize::try_from(offset / LIMB_BITS) else {
        return 0;
    };
    let Some(&lo_limb) = limbs.get(limb) else {
        return 0;
    };
    let (bit, lo_bits) = (offset % LIMB_BITS, LIMB_BITS - (offset % LIMB_BITS));
    let lo = lo_limb >> bit;
    if width <= lo_bits {
        return lo & low_bits(width);
    }
    let hi = limbs.get(limb + 1).copied().unwrap_or(0) & low_bits(width - lo_bits);
    lo | hi.checked_shl(lo_bits).unwrap_or(0)
}

#[inline]
fn set_limbs(limbs: &mut [u64], offset: u32, width: u32, value: u64) {
    let Ok(limb) = usize::try_from(offset / LIMB_BITS) else {
        return;
    };
    let (bit, lo_bits) = (offset % LIMB_BITS, LIMB_BITS - (offset % LIMB_BITS));
    let (value, lo_mask) = (value & low_bits(width), low_bits(width.min(lo_bits)));
    if let Some(slot) = limbs.get_mut(limb) {
        *slot = (*slot & !(lo_mask << bit)) | ((value & lo_mask) << bit);
    }
    if width > lo_bits
        && let Some(slot) = limbs.get_mut(limb + 1)
    {
        let hi_mask = low_bits(width - lo_bits);
        *slot = (*slot & !hi_mask) | (value.checked_shr(lo_bits).unwrap_or(0) & hi_mask);
    }
}

impl Word for u64 {
    const BITS: u32 = LIMB_BITS;
    const ZERO: Self = 0;

    fn get(&self, offset: u32, width: u32) -> u64 {
        self.checked_shr(offset).unwrap_or(0) & low_bits(width)
    }

    fn set(&mut self, offset: u32, width: u32, value: u64) {
        let mask = low_bits(width);
        let Some(shifted_mask) = mask.checked_shl(offset) else {
            return;
        };
        *self = (*self & !shifted_mask) | (value & mask).checked_shl(offset).unwrap_or(0);
    }
}

macro_rules! impl_limb_word {
    ($ty:ty, $limbs:expr) => {
        impl Word for $ty {
            const BITS: u32 = $limbs * LIMB_BITS;
            const ZERO: Self = [0; $limbs];
            fn get(&self, offset: u32, width: u32) -> u64 {
                get_limbs(self, offset, width)
            }
            fn set(&mut self, offset: u32, width: u32, value: u64) {
                set_limbs(self, offset, width, value);
            }
        }
    };
}

impl_limb_word!([u64; 2], 2);
impl_limb_word!([u64; 3], 3);

/// A sealed word. Only [`Packed::open`] reads it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Packed<W: Word>(W);

fn check_width<W: Word>(payload_bits: u32) -> Option<u32> {
    W::BITS.checked_sub(payload_bits).filter(|&width| width > 0)
}

fn check<W: Word>(word: &W, payload_bits: u32, width: u32) -> u64 {
    let (mut sum, mut at) = (CHECK_SEED, 0);
    while at < payload_bits {
        let take = width.min(payload_bits - at);
        sum ^= word.get(at, take);
        at += take;
    }
    sum
}

fn zero_above<W: Word>(word: &W, mut at: u32) -> bool {
    while at < W::BITS {
        let take = LIMB_BITS.min(W::BITS - at);
        if word.get(at, take) != 0 {
            return false;
        }
        at += take;
    }
    true
}

impl<W: Word> Packed<W> {
    /// The fields of a word whose payload has `payload_bits`, or `None` when its check is wrong or
    /// the payload leaves no room for one.
    #[inline]
    pub(super) fn open(self, payload_bits: u32) -> Option<Reader<W>> {
        let width = check_width::<W>(payload_bits)?.min(LIMB_BITS);
        let valid = self.0.get(payload_bits, width) == check(&self.0, payload_bits, width)
            && zero_above(&self.0, payload_bits + width);
        valid.then_some(Reader {
            word: self.0,
            at: 0,
        })
    }

    #[cfg(test)]
    pub(super) fn with_flipped_bit(mut self, bit: u32) -> Self {
        let flipped = self.0.get(bit, 1) ^ 1;
        self.0.set(bit, 1, flipped);
        self
    }
}

pub(super) struct Writer<W: Word> {
    word: W,
    used: u32,
    overflow: bool,
}

impl<W: Word> Default for Writer<W> {
    fn default() -> Self {
        Self {
            word: W::ZERO,
            used: 0,
            overflow: false,
        }
    }
}

impl<W: Word> Writer<W> {
    /// A value wider than its field makes [`Writer::seal`] fail, so no bit is ever lost silently.
    #[inline]
    pub(super) fn put(&mut self, width: u32, value: u64) {
        let fits_field = width <= LIMB_BITS && value <= low_bits(width);
        let fits_word = self.used.checked_add(width).is_some_and(|n| n < W::BITS);
        self.overflow |= !fits_field || !fits_word;
        if !self.overflow {
            self.word.set(self.used, width, value);
            self.used += width;
        }
    }

    /// The word with its check, or `None` when a value did not fit, the fields do not add up to
    /// `payload_bits` or they leave no room for a check.
    #[inline]
    pub(super) fn seal(mut self, payload_bits: u32) -> Option<Packed<W>> {
        let width = check_width::<W>(payload_bits)?.min(LIMB_BITS);
        if self.overflow || self.used != payload_bits {
            return None;
        }
        let sum = check(&self.word, payload_bits, width);
        self.word.set(payload_bits, width, sum);
        Some(Packed(self.word))
    }
}

pub(super) struct Reader<W: Word> {
    word: W,
    at: u32,
}

impl<W: Word> Reader<W> {
    #[inline]
    pub(super) fn take(&mut self, width: u32) -> u64 {
        let value = self.word.get(self.at, width);
        self.at = self.at.saturating_add(width);
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::SplitMix64;
    use std::mem::{align_of, size_of};

    const KLONDIKE_FIELDS: [u32; 5] = [4, 24, 5, 40, 44];
    const KLONDIKE_PAYLOAD: u32 = 117;

    fn seal<W: Word, const N: usize>(
        fields: [u32; N],
        values: [u64; N],
        payload: u32,
    ) -> Option<Packed<W>> {
        let mut writer = Writer::<W>::default();
        for (width, value) in fields.into_iter().zip(values) {
            writer.put(width, value);
        }
        writer.seal(payload)
    }

    fn random_values<const N: usize>(rng: &mut SplitMix64, fields: [u32; N]) -> [u64; N] {
        fields.map(|width| rng.next_u64() >> (LIMB_BITS - width))
    }

    fn check_bits<W: Word>(word: W, checks: &[(u32, u32, u64)]) {
        for &(offset, width, expected) in checks {
            assert_eq!(word.get(offset, width), expected);
        }
    }

    fn check_suite<W: Word, const N: usize>(fields: [u32; N], payload: u32, ones: W, seed: u64) {
        assert!(Packed(W::ZERO).open(payload).is_none());
        assert!(Packed(ones).open(payload).is_none());
        let mut rng = SplitMix64::new(seed);
        let edges = [[0; N], fields.map(low_bits)].into_iter();
        for values in edges.chain((0..200).map(|_| random_values(&mut rng, fields))) {
            let mut reader = seal::<W, N>(fields, values, payload)
                .unwrap()
                .open(payload)
                .unwrap();
            assert_eq!(fields.map(|width| reader.take(width)), values);
        }
        let check_bits = (W::BITS - payload).min(LIMB_BITS);
        for _ in 0..20 {
            let word = seal::<W, N>(fields, random_values(&mut rng, fields), payload).unwrap();
            assert!((0..W::BITS).all(|bit| word.with_flipped_bit(bit).open(payload).is_none()));
            for bit in 0..payload.saturating_sub(check_bits) {
                let flipped = word
                    .with_flipped_bit(bit)
                    .with_flipped_bit(bit + check_bits);
                assert!(flipped.open(payload).is_some());
            }
        }
    }

    #[test]
    fn word_zero_and_boundary_get_set_for_every_width() {
        assert!((0..u64::BITS).all(|bit| u64::ZERO.get(bit, 1) == 0));
        assert!((0..<[u64; 2]>::BITS).all(|bit| <[u64; 2]>::ZERO.get(bit, 1) == 0));
        assert!((0..<[u64; 3]>::BITS).all(|bit| <[u64; 3]>::ZERO.get(bit, 1) == 0));

        let mut single = u64::ZERO;
        single.set(0, 64, u64::MAX);
        single.set(60, 4, 0b0101);
        single.set(0, 1, 0);
        check_bits(single, &[(60, 4, 5), (56, 4, 15), (0, 2, 2)]);

        let mut pair = <[u64; 2]>::ZERO;
        pair.set(63, 2, 0b10);
        check_bits(pair, &[(63, 1, 0), (64, 1, 1), (63, 2, 2)]);
        let pattern = 0x0123_4567_89AB_CDEF;
        pair.set(60, 64, pattern);
        check_bits(pair, &[(60, 64, pattern), (56, 4, 0), (124, 4, 0)]);
        pair.set(63, 2, 0b01);
        pair.set(64, 64, u64::MAX);
        check_bits(pair, &[(63, 1, 1), (64, 64, u64::MAX)]);

        let mut triple = <[u64; 3]>::ZERO;
        triple.set(63, 2, 0b11);
        triple.set(127, 2, 0b10);
        check_bits(triple, &[(63, 2, 3), (127, 1, 0), (128, 1, 1)]);
        let high = 0xFEDC_BA98_7654_3210;
        triple.set(124, 64, high);
        check_bits(triple, &[(124, 64, high), (63, 2, 3), (188, 4, 0)]);
        triple.set(128, 64, u64::MAX);
        check_bits(triple, &[(127, 1, 0), (128, 64, u64::MAX)]);
    }

    #[test]
    fn fields_round_trip_and_check_bits_catch_flips_for_every_width() {
        check_suite::<u64, 4>([28, 24, 5, 2], 59, u64::MAX, 1);
        check_suite::<[u64; 2], 5>(KLONDIKE_FIELDS, KLONDIKE_PAYLOAD, [u64::MAX; 2], 2);
        check_suite::<[u64; 3], 5>([16, 24, 24, 24, 44], 132, [u64::MAX; 3], 3);
        check_suite::<[u64; 3], 4>([30, 30, 30, 10], 100, [u64::MAX; 3], 4);
    }

    #[test]
    fn overflow_short_and_full_words_are_rejected() {
        for (index, width) in KLONDIKE_FIELDS.into_iter().enumerate() {
            let mut values = [0; 5];
            values[index] = 1 << width;
            assert!(seal::<[u64; 2], 5>(KLONDIKE_FIELDS, values, 117).is_none());
        }
        assert!(seal::<[u64; 2], 1>([4], [1], KLONDIKE_PAYLOAD).is_none());
        for payload in [128, 129] {
            assert!(seal::<[u64; 2], 2>([64, 64], [1, 1], payload).is_none());
            assert!(Packed([1, 0]).open(payload).is_none());
        }
    }

    #[test]
    fn u64_pair_matches_legacy_u128_bit_for_bit() {
        let mut rng = SplitMix64::new(9);
        let check_bits = 128 - KLONDIKE_PAYLOAD;
        let check_mask = (1_u128 << check_bits) - 1;
        for _ in 0..200 {
            let values = random_values(&mut rng, KLONDIKE_FIELDS);
            let packed = seal::<[u64; 2], 5>(KLONDIKE_FIELDS, values, 117).unwrap();
            let got = u128::from(packed.0[0]) | (u128::from(packed.0[1]) << 64);
            let (mut bits, mut used) = (0_u128, 0_u32);
            for (width, value) in KLONDIKE_FIELDS.into_iter().zip(values) {
                bits |= u128::from(value) << used;
                used += width;
            }
            let (mut rest, mut sum) = (bits, 1_u128);
            while rest != 0 {
                sum ^= rest & check_mask;
                rest >>= check_bits;
            }
            assert_eq!(got, bits | (sum << KLONDIKE_PAYLOAD));
        }
    }

    fn check_layout<W: Word>(word: usize, node: usize) {
        #[allow(dead_code, reason = "layout proof for T-70 section 2 node sizes")]
        struct Node<W: Word>(Packed<W>, u32, u16, u16);
        assert_eq!([size_of::<Packed<W>>(), align_of::<Packed<W>>()], [word, 8]);
        assert_eq!(size_of::<Node<W>>(), node);
    }

    #[test]
    fn packed_sizes_and_alignment_support_compact_engine_nodes() {
        check_layout::<u64>(8, 16);
        check_layout::<[u64; 2]>(16, 24);
        check_layout::<[u64; 3]>(24, 32);
    }
}
