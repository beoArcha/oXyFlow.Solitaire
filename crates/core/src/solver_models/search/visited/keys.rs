use super::VisitedTable;
use crate::solver_models::hash::{self, Seen};
use std::hash::Hash;

/// A visited-set key that can live directly in [`VisitedTable`].
pub(in crate::solver_models) trait VisitedKey: Copy + Eq {
    /// Sentinel stored in unoccupied slots; tracked out-of-band so the zero key stays lossless.
    const EMPTY: Self;

    /// Mixed 64-bit hash whose upper bits are uniformly distributed for FastRange indexing.
    fn hash_u64(self) -> u64;
}

impl VisitedKey for u32 {
    const EMPTY: Self = 0;

    #[inline]
    fn hash_u64(self) -> u64 {
        hash::mix(u64::from(self))
    }
}

impl VisitedKey for u64 {
    const EMPTY: Self = 0;

    #[inline]
    fn hash_u64(self) -> u64 {
        hash::mix(self)
    }
}

impl VisitedKey for u128 {
    const EMPTY: Self = 0;

    #[inline]
    fn hash_u64(self) -> u64 {
        let low = self as u64;
        let high = (self >> u64::BITS) as u64;
        hash::mix(low ^ high)
    }
}

/// Common insert interface shared by [`Seen`] and [`VisitedTable`] inside the complete searches.
pub(in crate::solver_models::search) trait VisitedSet<K> {
    fn insert(&mut self, key: K) -> bool;
}

impl<K: Eq + Hash> VisitedSet<K> for Seen<K> {
    #[inline]
    fn insert(&mut self, key: K) -> bool {
        Seen::insert(self, key)
    }
}

impl<K: VisitedKey> VisitedSet<K> for VisitedTable<K> {
    #[inline]
    fn insert(&mut self, key: K) -> bool {
        VisitedTable::insert(self, key)
    }
}
