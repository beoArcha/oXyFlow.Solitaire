//! Position hashing and the visited-position set. [`PositionHash`] produces a 128-bit hash
//! whose collision chance is negligible for our budgets (< 2^-80 at a million positions), while
//! [`Seen`] is generic so models whose full state fits in 64 bits can use exact `u64` keys.

use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hash, Hasher};

use crate::rng::MIX_GAMMA;
pub(super) use crate::rng::mix64 as mix;

#[derive(Clone, Copy)]
pub(super) struct PositionHash {
    a: u64,
    b: u64,
}

impl PositionHash {
    pub(super) fn new() -> Self {
        Self {
            a: MIX_GAMMA,
            b: !MIX_GAMMA,
        }
    }

    pub(super) fn feed(&mut self, value: u64) {
        self.a = mix(self.a ^ value);
        self.b = mix(self.b.wrapping_add(value).wrapping_add(MIX_GAMMA));
    }

    pub(super) fn feed_bytes(&mut self, bytes: &[u8]) {
        self.feed(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        for chunk in bytes.chunks(size_of::<u64>()) {
            let packed = chunk
                .iter()
                .fold(0u64, |packed, &byte| (packed << u8::BITS) | u64::from(byte));
            self.feed(packed);
        }
    }

    pub(super) fn key(self) -> u128 {
        (u128::from(self.a) << u64::BITS) | u128::from(self.b)
    }

    pub(super) fn short(self) -> u64 {
        self.a ^ self.b.rotate_left(32)
    }
}

/// The 64-bit hash of a column: its face-down count and its cards, bottom to top.
pub(super) fn column_hash(hidden: u8, cards: &[u8]) -> u64 {
    let mut hash = PositionHash::new();
    hash.feed(u64::from(hidden));
    hash.feed_bytes(cards);
    hash.short()
}

/// Feeds `hashes` in sorted order, so that columns that differ only in position hash alike.
pub(super) fn feed_unordered(hash: &mut PositionHash, hashes: &mut [u64]) {
    hashes.sort_unstable();
    for &value in hashes.iter() {
        hash.feed(value);
    }
}

/// Reduces a 128-bit hash by XOR and mixes a 64-bit key so the hash table's top fingerprint bits
/// spread evenly even when the upper bits of an exact `u64` key are zero.
#[derive(Default)]
pub(super) struct KeyHasher(u64);

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = mix(self.0 ^ u64::from(byte));
        }
    }

    fn write_u32(&mut self, value: u32) {
        self.0 = mix(u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = mix(value);
    }

    fn write_u128(&mut self, value: u128) {
        let low = u64::try_from(value & u128::from(u64::MAX)).unwrap_or(0);
        let high = u64::try_from(value >> u64::BITS).unwrap_or(0);
        self.0 = low ^ high;
    }
}

/// The set of positions already generated.
pub(super) type Seen<K> = HashSet<K, BuildHasherDefault<KeyHasher>>;

/// The most keys a search reserves room for up front; a larger search grows the set as before.
const SEEN_RESERVE_CAP: u64 = 1 << 18;

/// An empty visited set with room for `budget` keys, at most [`SEEN_RESERVE_CAP`].
pub(super) fn seen_with_budget<K: Eq + Hash>(budget: u64) -> Seen<K> {
    let reserve = usize::try_from(budget.min(SEEN_RESERVE_CAP)).unwrap_or(0);
    Seen::with_capacity_and_hasher(reserve, BuildHasherDefault::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_of_columns_does_not_change_the_key() {
        let key = |columns: Vec<u64>| {
            let mut hash = PositionHash::new();
            let mut columns = columns;
            feed_unordered(&mut hash, &mut columns);
            hash.key()
        };
        assert_eq!(key(vec![3, 1, 2]), key(vec![2, 3, 1]));
        assert_ne!(key(vec![3, 1, 2]), key(vec![3, 1, 4]));
    }

    #[test]
    fn columns_with_other_cards_or_face_down_counts_differ() {
        assert_ne!(column_hash(0, &[1, 2]), column_hash(0, &[2, 1]));
        assert_ne!(column_hash(0, &[1, 2]), column_hash(1, &[1, 2]));
        assert_ne!(column_hash(0, &[1]), column_hash(0, &[1, 0]));
    }

    #[test]
    fn write_u64_mixes_keys_with_zero_high_bits() {
        let hash = |key: u64| {
            let mut hasher = KeyHasher::default();
            hasher.write_u64(key);
            hasher.finish()
        };
        assert_ne!(hash(1) >> 57, 0);
        assert_ne!(hash(1), hash(2));
        assert_ne!(hash(0), hash(1));
    }

    #[test]
    fn shared_splitmix_step_keeps_deals_and_hashes_unchanged() {
        let mut deck = crate::rng::SplitMix64::new(42);
        assert_eq!(deck.next_u64(), 0xBDD7_3226_2FEB_6E95);
        assert_eq!(deck.next_u64(), 0x28EF_E333_B266_F103);
        assert_eq!(deck.next_u64(), 0x4752_6757_130F_9F52);
        assert_eq!(mix(0), 0);
        assert_eq!(mix(1), 0x5692_161D_100B_05E5);
        assert_eq!(mix(MIX_GAMMA), 0xE220_A839_7B1D_CDAF);
        let mut pos = PositionHash::new();
        pos.feed(3);
        pos.feed_bytes(&[10, 20, 30]);
        assert_eq!(pos.key(), 0x19EA_62DE_36B6_8C01_E459_8798_8A55_6550);
        assert_eq!(pos.short(), 0x93BF_078E_D2EF_0B99);
        assert_eq!(column_hash(2, &[1, 2, 3, 4]), 0x6D2F_B0D4_A8AD_2625);
        let mut hasher = KeyHasher::default();
        hasher.write_u64(0xDEAD_BEEF);
        assert_eq!(hasher.finish(), 0x4E06_2702_EC92_9EEA);
    }
}
