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
    if width == 0 {
        0
    } else {
        1_u64.checked_shl(width).map_or(u64::MAX, |bit| bit - 1)
    }
}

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

impl Word for [u64; 2] {
    const BITS: u32 = 2 * LIMB_BITS;
    const ZERO: Self = [0; 2];

    fn get(&self, offset: u32, width: u32) -> u64 {
        get_limbs(self, offset, width)
    }

    fn set(&mut self, offset: u32, width: u32, value: u64) {
        set_limbs(self, offset, width, value);
    }
}

impl Word for [u64; 3] {
    const BITS: u32 = 3 * LIMB_BITS;
    const ZERO: Self = [0; 3];

    fn get(&self, offset: u32, width: u32) -> u64 {
        get_limbs(self, offset, width)
    }

    fn set(&mut self, offset: u32, width: u32, value: u64) {
        set_limbs(self, offset, width, value);
    }
}

/// A sealed word. Only [`Packed::open`] reads it.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Packed<W: Word = [u64; 2]>(W);

fn check_width<W: Word>(payload_bits: u32) -> Option<u32> {
    W::BITS.checked_sub(payload_bits).filter(|&width| width > 0)
}

fn check<W: Word>(word: &W, payload_bits: u32, width: u32) -> u64 {
    let mut sum = CHECK_SEED;
    let mut at = 0;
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

pub(super) struct Writer<W: Word = [u64; 2]> {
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
    pub(super) fn put(&mut self, width: u32, value: u64) {
        let fits_field = width <= LIMB_BITS && value <= low_bits(width);
        let fits_word = self
            .used
            .checked_add(width)
            .is_some_and(|next| next < W::BITS);
        self.overflow |= !fits_field || !fits_word;
        if !self.overflow {
            self.word.set(self.used, width, value);
            self.used += width;
        }
    }

    /// The word with its check, or `None` when a value did not fit, the fields do not add up to
    /// `payload_bits` or they leave no room for a check.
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

pub(super) struct Reader<W: Word = [u64; 2]> {
    word: W,
    at: u32,
}

impl<W: Word> Reader<W> {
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

    fn seal<W: Word, const N: usize>(f: [u32; N], v: [u64; N], p: u32) -> Option<Packed<W>> {
        let mut w = Writer::<W>::default();
        for (width, value) in f.into_iter().zip(v) {
            w.put(width, value);
        }
        w.seal(p)
    }

    fn rand_vals<const N: usize>(rng: &mut SplitMix64, f: [u32; N]) -> [u64; N] {
        f.map(|w| rng.next_u64() >> (LIMB_BITS - w))
    }

    fn check_suite<W: Word, const N: usize>(f: [u32; N], p: u32, all_ones: W, seed: u64) {
        assert!(Packed(W::ZERO).open(p).is_none());
        assert!(Packed(all_ones).open(p).is_none());
        let mut rng = SplitMix64::new(seed);
        let samples = [[0; N], f.map(low_bits)].into_iter();
        for v in samples.chain((0..200).map(|_| rand_vals(&mut rng, f))) {
            let mut r = seal::<W, N>(f, v, p).unwrap().open(p).unwrap();
            assert_eq!(f.map(|w| r.take(w)), v);
        }
        let cw = (W::BITS - p).min(LIMB_BITS);
        for _ in 0..20 {
            let word = seal::<W, N>(f, rand_vals(&mut rng, f), p).unwrap();
            for bit in 0..W::BITS {
                assert!(word.with_flipped_bit(bit).open(p).is_none(), "bit {bit}");
            }
            for bit in 0..p.saturating_sub(cw) {
                let both = word.with_flipped_bit(bit).with_flipped_bit(bit + cw);
                assert!(both.open(p).is_some());
            }
        }
    }

    #[test]
    fn word_zero_and_boundary_get_set_for_every_width() {
        assert!((0..u64::BITS).all(|b| u64::ZERO.get(b, 1) == 0));
        assert!((0..<[u64; 2]>::BITS).all(|b| <[u64; 2]>::ZERO.get(b, 1) == 0));
        assert!((0..<[u64; 3]>::BITS).all(|b| <[u64; 3]>::ZERO.get(b, 1) == 0));

        let mut a = u64::ZERO;
        a.set(0, 64, u64::MAX);
        a.set(60, 4, 0b0101);
        a.set(0, 1, 0);
        assert_eq!((a.get(60, 4), a.get(56, 4), a.get(0, 2)), (0b0101, 15, 2));

        let mut b = <[u64; 2]>::ZERO;
        b.set(63, 2, 0b10);
        assert_eq!((b.get(63, 1), b.get(64, 1), b.get(63, 2)), (0, 1, 0b10));
        let pat = 0x0123_4567_89AB_CDEF;
        b.set(60, 64, pat);
        assert_eq!((b.get(60, 64), b.get(56, 4), b.get(124, 4)), (pat, 0, 0));
        b.set(63, 2, 0b01);
        b.set(64, 64, u64::MAX);
        assert_eq!((b.get(63, 1), b.get(64, 64)), (1, u64::MAX));

        let mut c = <[u64; 3]>::ZERO;
        c.set(63, 2, 0b11);
        c.set(127, 2, 0b10);
        assert_eq!((c.get(63, 2), c.get(127, 1), c.get(128, 1)), (3, 0, 1));
        let pat2 = 0xFEDC_BA98_7654_3210;
        c.set(124, 64, pat2);
        assert_eq!((c.get(124, 64), c.get(63, 2), c.get(188, 4)), (pat2, 3, 0));
        c.set(128, 64, u64::MAX);
        assert_eq!((c.get(127, 1), c.get(128, 64)), (0, u64::MAX));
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
        for (i, w) in KLONDIKE_FIELDS.into_iter().enumerate() {
            let mut v = [0; 5];
            v[i] = 1 << w;
            assert_eq!(seal::<[u64; 2], 5>(KLONDIKE_FIELDS, v, 117), None);
        }
        assert_eq!(seal::<[u64; 2], 1>([4], [1], KLONDIKE_PAYLOAD), None);
        for p in [128, 129] {
            assert!(seal::<[u64; 2], 2>([64, 64], [1, 1], p).is_none());
            assert!(Packed([1, 0]).open(p).is_none());
        }
    }

    #[test]
    fn u64_pair_matches_legacy_u128_bit_for_bit() {
        let mut rng = SplitMix64::new(9);
        let (cw, cm) = (
            128 - KLONDIKE_PAYLOAD,
            (1_u128 << (128 - KLONDIKE_PAYLOAD)) - 1,
        );
        for _ in 0..200 {
            let v = rand_vals(&mut rng, KLONDIKE_FIELDS);
            let p = seal::<[u64; 2], 5>(KLONDIKE_FIELDS, v, 117).unwrap();
            let got = u128::from(p.0[0]) | (u128::from(p.0[1]) << 64);
            let (bits, _) = KLONDIKE_FIELDS
                .into_iter()
                .zip(v)
                .fold((0_u128, 0), |(b, u), (w, x)| {
                    (b | (u128::from(x) << u), u + w)
                });
            let (mut rest, mut sum) = (bits, 1_u128);
            while rest != 0 {
                sum ^= rest & cm;
                rest >>= cw;
            }
            assert_eq!(got, bits | (sum << KLONDIKE_PAYLOAD));
        }
    }

    fn check_layout<W: Word>(word: usize, node: usize) {
        #[allow(dead_code, reason = "layout proof for T-70 section 2 node sizes")]
        struct Node<W: Word>(Packed<W>, u32, u16, u16);
        assert_eq!((size_of::<Packed<W>>(), align_of::<Packed<W>>()), (word, 8));
        assert_eq!(size_of::<Node<W>>(), node);
    }

    #[test]
    fn packed_sizes_and_alignment_support_compact_engine_nodes() {
        check_layout::<u64>(8, 16);
        check_layout::<[u64; 2]>(16, 24);
        check_layout::<[u64; 3]>(24, 32);
    }
}
