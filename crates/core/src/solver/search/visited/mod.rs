//! Open-addressed visited table with linear probing at load at most 0.7, sized once from the
//! search budget. Keys pass through [`crate::solver::hash::mix`] before Lemire's FastRange so exact
//! integer keys spread across all slots.

mod keys;

pub(in crate::solver) use keys::VisitedKey;
pub(in crate::solver::search) use keys::VisitedSet;

/// Maximum load factor numerator (0.7 = 7 / 10).
const LOAD_NUMERATOR: u64 = 7;
/// Maximum load factor denominator (0.7 = 7 / 10).
const LOAD_DENOMINATOR: u64 = 10;
/// Minimum slot count so even a zero-budget search has room for root and its first probe.
const MIN_SLOTS: usize = 4;

/// Slot count for `budget` generated nodes (plus the boundary check) at load at most 0.7.
pub(in crate::solver) fn slots_for_budget(budget: u64) -> usize {
    let entries = budget.saturating_add(1).max(1);
    let slots = entries
        .saturating_mul(LOAD_DENOMINATOR)
        .div_ceil(LOAD_NUMERATOR);
    usize::try_from(slots).unwrap_or(usize::MAX).max(MIN_SLOTS)
}

fn max_load_for(slots: usize) -> usize {
    let load = (u128::try_from(slots).unwrap_or(0) * u128::from(LOAD_NUMERATOR))
        / u128::from(LOAD_DENOMINATOR);
    usize::try_from(load).unwrap_or(usize::MAX)
}

#[inline]
fn fast_range(hashed: u64, len: usize) -> usize {
    ((u128::from(hashed) * (len as u128)) >> u64::BITS) as usize
}

fn insert_unique<K: VisitedKey>(slots: &mut [K], key: K) {
    let len = slots.len();
    let mut index = fast_range(key.hash_u64(), len);
    loop {
        if slots[index] == K::EMPTY {
            slots[index] = key;
            return;
        }
        index += 1;
        if index == len {
            index = 0;
        }
    }
}

/// Flat open-addressed visited set, allocated once from the search budget.
pub(in crate::solver) struct VisitedTable<K: VisitedKey> {
    slots: Vec<K>,
    occupied: usize,
    max_load: usize,
    has_zero: bool,
}

impl<K: VisitedKey> VisitedTable<K> {
    /// Allocates a table sized for `budget` nodes at load factor at most 0.7.
    pub(in crate::solver) fn with_budget(budget: u64) -> Self {
        let slots = slots_for_budget(budget);
        Self {
            slots: vec![K::EMPTY; slots],
            occupied: 0,
            max_load: max_load_for(slots),
            has_zero: false,
        }
    }

    /// Inserts `key` and returns `true` when it was not seen before.
    #[inline]
    pub(in crate::solver) fn insert(&mut self, key: K) -> bool {
        if key == K::EMPTY {
            if self.has_zero {
                return false;
            }
            self.has_zero = true;
            return true;
        }
        if self.occupied >= self.max_load {
            self.grow();
        }
        let len = self.slots.len();
        let mut index = fast_range(key.hash_u64(), len);
        loop {
            let slot = self.slots[index];
            if slot == key {
                return false;
            }
            if slot == K::EMPTY {
                self.slots[index] = key;
                self.occupied += 1;
                return true;
            }
            index += 1;
            if index == len {
                index = 0;
            }
        }
    }

    /// Slot array length; stays constant throughout a budgeted solver search.
    pub(in crate::solver) fn capacity(&self) -> usize {
        self.slots.len()
    }

    #[cfg(test)]
    pub(in crate::solver) fn contains(&self, key: K) -> bool {
        if key == K::EMPTY {
            return self.has_zero;
        }
        let len = self.slots.len();
        let mut index = fast_range(key.hash_u64(), len);
        loop {
            let slot = self.slots[index];
            if slot == key {
                return true;
            }
            if slot == K::EMPTY {
                return false;
            }
            index += 1;
            if index == len {
                index = 0;
            }
        }
    }

    #[cfg(test)]
    pub(in crate::solver) fn len(&self) -> usize {
        self.occupied + usize::from(self.has_zero)
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        let new_len = self.slots.len().saturating_mul(2).max(MIN_SLOTS);
        let old = std::mem::replace(&mut self.slots, vec![K::EMPTY; new_len]);
        self.max_load = max_load_for(new_len);
        for key in old {
            if key != K::EMPTY {
                insert_unique(&mut self.slots, key);
            }
        }
    }
}

#[cfg(test)]
use std::hash::Hash;

#[cfg(test)]
#[path = "../visited_tests.rs"]
mod tests;
