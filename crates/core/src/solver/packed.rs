//! One position in one `u128`: fields of a fixed width, written and read in the same order, lowest
//! bits first, with a check in the bits that remain. The layout, the list of fields, belongs to
//! each game.
//!
//! The check is the payload cut into slices as wide as the check, all combined with exclusive or.
//! It catches every single flipped bit, and any damage inside the payload that spans no more bits than
//! the check has. It misses flips that cancel out: two at the same place of two slices, or one in a
//! slice and one at the same place of the check. Of random words about one in `2^check bits` passes.

/// Makes an all-zero word fail the check.
const CHECK_SEED: u128 = 1;

/// A sealed word. Only [`Packed::open`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Packed(u128);

fn low_bits(width: u32) -> u128 {
    1_u128.checked_shl(width).map_or(u128::MAX, |bit| bit - 1)
}

/// The bits a payload leaves for the check, or `None` when it leaves none.
fn check_width(payload_bits: u32) -> Option<u32> {
    u128::BITS
        .checked_sub(payload_bits)
        .filter(|&width| width > 0)
}

fn check(payload: u128, width: u32) -> u128 {
    let mut rest = payload;
    let mut sum = CHECK_SEED;
    while rest != 0 {
        sum ^= rest & low_bits(width);
        rest >>= width;
    }
    sum
}

impl Packed {
    /// The fields of a word whose payload has `payload_bits`, or `None` when its check is wrong or
    /// the payload leaves no room for one.
    pub(super) fn open(self, payload_bits: u32) -> Option<Reader> {
        let width = check_width(payload_bits)?;
        let payload = self.0 & low_bits(payload_bits);
        (self.0 >> payload_bits == check(payload, width)).then_some(Reader { rest: payload })
    }

    #[cfg(test)]
    pub(super) fn with_flipped_bit(self, bit: u32) -> Self {
        Self(self.0 ^ 1 << bit)
    }
}

#[derive(Default)]
pub(super) struct Writer {
    bits: u128,
    used: u32,
    overflow: bool,
}

impl Writer {
    /// A value wider than its field makes [`Writer::seal`] fail, so no bit is ever lost silently.
    pub(super) fn put(&mut self, width: u32, value: u64) {
        let value = u128::from(value);
        self.overflow |= value > low_bits(width) || self.used + width >= u128::BITS;
        if !self.overflow {
            self.bits |= value << self.used;
            self.used += width;
        }
    }

    /// The word with its check, or `None` when a value did not fit, the fields do not add up to
    /// `payload_bits` or they leave no room for a check.
    pub(super) fn seal(self, payload_bits: u32) -> Option<Packed> {
        let width = check_width(payload_bits)?;
        (!self.overflow && self.used == payload_bits)
            .then(|| Packed(self.bits | check(self.bits, width) << payload_bits))
    }
}

pub(super) struct Reader {
    rest: u128,
}

impl Reader {
    pub(super) fn take(&mut self, width: u32) -> u64 {
        let value = self.rest & low_bits(width);
        self.rest >>= width;
        u64::try_from(value).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::SplitMix64;

    const FIELDS: [u32; 5] = [4, 24, 5, 40, 44];
    const PAYLOAD_BITS: u32 = 117;

    fn sealed(values: [u64; 5]) -> Option<Packed> {
        let mut writer = Writer::default();
        for (width, value) in FIELDS.into_iter().zip(values) {
            writer.put(width, value);
        }
        writer.seal(PAYLOAD_BITS)
    }

    fn random_values(rng: &mut SplitMix64) -> [u64; 5] {
        FIELDS.map(|width| rng.next_u64() >> (u64::BITS - width))
    }

    #[test]
    fn fields_come_back_in_order_with_any_value() {
        let mut rng = SplitMix64::new(1);
        let largest = FIELDS.map(|width| (1 << width) - 1);
        for values in [[0; 5], largest]
            .into_iter()
            .chain((0..1_000).map(|_| random_values(&mut rng)))
        {
            let mut reader = sealed(values).unwrap().open(PAYLOAD_BITS).unwrap();
            assert_eq!(FIELDS.map(|width| reader.take(width)), values);
        }
    }

    #[test]
    fn a_value_or_a_list_of_fields_that_does_not_fit_is_not_sealed() {
        for (field, width) in FIELDS.into_iter().enumerate() {
            let mut values = [0; 5];
            values[field] = 1 << width;
            assert_eq!(sealed(values), None, "field {field}");
        }
        let mut short = Writer::default();
        short.put(4, 1);
        assert_eq!(short.seal(PAYLOAD_BITS), None);
        let mut long = Writer::default();
        long.put(64, 1);
        long.put(64, 1);
        assert_eq!(long.seal(PAYLOAD_BITS), None);
    }

    #[test]
    fn every_flipped_bit_is_caught_and_two_that_cancel_out_are_not() {
        let mut rng = SplitMix64::new(2);
        let width = u128::BITS - PAYLOAD_BITS;
        for _ in 0..100 {
            let word = sealed(random_values(&mut rng)).unwrap();
            for bit in 0..u128::BITS {
                assert!(word.with_flipped_bit(bit).open(PAYLOAD_BITS).is_none());
            }
            for bit in 0..PAYLOAD_BITS - width {
                let twice = word.with_flipped_bit(bit).with_flipped_bit(bit + width);
                assert!(twice.open(PAYLOAD_BITS).is_some());
            }
        }
    }

    #[test]
    fn a_payload_without_room_for_a_check_is_neither_sealed_nor_opened() {
        for payload_bits in [u128::BITS, u128::BITS + 1] {
            let mut full = Writer::default();
            full.put(64, 1);
            full.put(64, 1);
            assert_eq!(full.seal(payload_bits), None);
            assert!(Packed(1).open(payload_bits).is_none());
        }
    }

    #[test]
    fn an_empty_word_is_not_a_position() {
        assert!(Packed(0).open(PAYLOAD_BITS).is_none());
        assert!(Packed(u128::MAX).open(PAYLOAD_BITS).is_none());
    }
}
