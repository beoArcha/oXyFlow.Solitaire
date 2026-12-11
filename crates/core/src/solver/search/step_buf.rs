//! One reused step buffer per search: filled, filtered or scored, sorted in place and truncated
//! without heap allocation per expanded node.

use std::cmp::Reverse;

/// Maximum slice length sorted with in-place insertion sort before switching to the reused
/// `O(n log n)` scratch buffer.
const INSERTION_SORT_LIMIT: usize = 32;

fn insertion_sort_desc<S: Copy>(entries: &mut [(u32, S)]) {
    for i in 1..entries.len() {
        let current = entries[i];
        let mut j = i;
        while j > 0 && entries[j - 1].0 < current.0 {
            entries[j] = entries[j - 1];
            j -= 1;
        }
        entries[j] = current;
    }
}

#[cold]
fn stable_sort_desc_large<S: Copy>(entries: &mut [(u32, S)], scratch: &mut Vec<(u64, S)>) {
    scratch.clear();
    scratch.reserve(entries.len());
    for (index, &(score, step)) in entries.iter().enumerate() {
        let order = u32::try_from(index).unwrap_or(u32::MAX);
        let key = (u64::from(!score) << u32::BITS) | u64::from(order);
        scratch.push((key, step));
    }
    scratch.sort_unstable_by_key(|&(key, _)| key);
    for (dst, &(key, step)) in entries.iter_mut().zip(scratch.iter()) {
        let score = !(u32::try_from(key >> u32::BITS).unwrap_or(0));
        *dst = (score, step);
    }
}

/// Reusable buffer of search steps owned by a search driver and filled by [`super::Model`].
///
/// Entries stay `(score, step)` pairs, the element type of the per-node vectors they replace, so
/// [`StepBuf::sort_desc_unstable`] breaks ties exactly as before; the packed `(!score, index)`
/// key lives only in the scratch buffer of the stable sort.
pub(in crate::solver) struct StepBuf<S> {
    entries: Vec<(u32, S)>,
    scratch: Vec<(u64, S)>,
}

impl<S> StepBuf<S> {
    #[inline]
    pub(in crate::solver) fn new() -> Self {
        Self {
            entries: Vec::new(),
            scratch: Vec::new(),
        }
    }

    #[inline]
    pub(in crate::solver) fn clear(&mut self) {
        self.entries.clear();
    }

    #[inline]
    pub(in crate::solver) fn len(&self) -> usize {
        self.entries.len()
    }

    #[inline]
    pub(in crate::solver) fn push(&mut self, step: S) {
        self.entries.push((0, step));
    }

    #[inline]
    pub(in crate::solver) fn push_scored(&mut self, score: u32, step: S) {
        self.entries.push((score, step));
    }

    #[inline]
    pub(in crate::solver) fn extend(&mut self, iter: impl IntoIterator<Item = S>) {
        self.entries.extend(iter.into_iter().map(|step| (0, step)));
    }

    /// Sorts entries inserted with [`StepBuf::push_scored`] descending by score, in place, without
    /// preserving tie order (identical to `Vec::sort_unstable_by_key(|&(score, _)| Reverse(score))`).
    #[inline]
    pub(in crate::solver) fn sort_desc_unstable(&mut self) {
        self.entries
            .sort_unstable_by_key(|&(score, _)| Reverse(score));
    }

    #[inline]
    pub(in crate::solver) fn truncate(&mut self, len: usize) {
        self.entries.truncate(len);
    }

    #[cfg(test)]
    pub(in crate::solver) fn capacity(&self) -> usize {
        self.entries.capacity()
    }

    #[cfg(test)]
    pub(in crate::solver) fn scratch_capacity(&self) -> usize {
        self.scratch.capacity()
    }
}

impl<S: Copy> StepBuf<S> {
    #[inline]
    pub(in crate::solver) fn retain(&mut self, mut keep: impl FnMut(S) -> bool) {
        self.entries.retain(|&(_, step)| keep(step));
    }

    /// Scores every buffered step in place, drops `None`, and stably orders survivors descending by
    /// score without allocating per node.
    #[inline]
    pub(in crate::solver) fn score_and_sort_desc(
        &mut self,
        mut score: impl FnMut(S) -> Option<u32>,
    ) {
        let mut write = 0usize;
        for read in 0..self.entries.len() {
            let step = self.entries[read].1;
            if let Some(value) = score(step) {
                self.entries[write] = (value, step);
                write += 1;
            }
        }
        self.entries.truncate(write);
        self.stable_sort_scored_desc();
    }

    /// Stably orders every buffered step descending by `score`. Fewer than two steps are never
    /// scored, as with `sort_by_key`, which matters where most positions have a single step.
    #[inline]
    pub(in crate::solver) fn sort_desc_by_score(&mut self, mut score: impl FnMut(S) -> u32) {
        if self.entries.len() < 2 {
            return;
        }
        for entry in &mut self.entries {
            entry.0 = score(entry.1);
        }
        self.stable_sort_scored_desc();
    }

    fn stable_sort_scored_desc(&mut self) {
        if self.entries.len() <= INSERTION_SORT_LIMIT {
            insertion_sort_desc(&mut self.entries);
        } else {
            stable_sort_desc_large(&mut self.entries, &mut self.scratch);
        }
    }

    #[inline]
    pub(in crate::solver) fn iter(&self) -> impl Iterator<Item = S> + '_ {
        self.entries.iter().map(|&(_, step)| step)
    }

    #[inline]
    pub(in crate::solver) fn copy_into(&self, dst: &mut Vec<S>) {
        dst.reserve(self.entries.len());
        dst.extend(self.iter());
    }

    #[cfg(test)]
    pub(in crate::solver) fn get(&self, index: usize) -> Option<S> {
        self.entries.get(index).map(|&(_, step)| step)
    }

    #[cfg(test)]
    pub(in crate::solver) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[cfg(test)]
    pub(in crate::solver) fn to_vec(&self) -> Vec<S> {
        self.iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{INSERTION_SORT_LIMIT, StepBuf};
    use std::cmp::Reverse;

    #[test]
    fn score_and_sort_desc_filters_and_preserves_tie_order_without_growing() {
        let mut buf = StepBuf::new();
        for count in [16u32, 32, 96] {
            for round in 0..4u32 {
                buf.clear();
                let mut reference = Vec::new();
                for i in 0..count {
                    buf.push(i);
                    if i % 3 != 0 {
                        reference.push((i % 7, i));
                    }
                }
                buf.score_and_sort_desc(|step| (step % 3 != 0).then_some(step % 7));
                reference.sort_by_key(|&(score, _)| Reverse(score));
                let expected: Vec<u32> = reference.into_iter().map(|(_, step)| step).collect();
                assert_eq!(
                    buf.to_vec(),
                    expected,
                    "mismatch for count {count} round {round}"
                );
                if count as usize <= INSERTION_SORT_LIMIT {
                    assert_eq!(buf.scratch_capacity(), 0);
                }
            }
        }
        buf.clear();
        for i in 0..96u32 {
            buf.push(i);
        }
        buf.score_and_sort_desc(|step| Some(step % 5));
        let steady_entries = buf.capacity();
        let steady_scratch = buf.scratch_capacity();
        for _ in 0..10 {
            buf.clear();
            for i in 0..96u32 {
                buf.push(i);
            }
            buf.score_and_sort_desc(|step| Some(step % 5));
            assert_eq!(buf.capacity(), steady_entries);
            assert_eq!(buf.scratch_capacity(), steady_scratch);
        }
    }

    #[test]
    fn sort_desc_by_score_matches_a_stable_sort_and_skips_a_single_step() {
        let mut buf = StepBuf::new();
        buf.push(7u32);
        buf.sort_desc_by_score(|_| unreachable!("a single step is never scored"));
        assert_eq!(buf.to_vec(), vec![7]);
        for count in [2u32, 32, 96] {
            buf.clear();
            buf.extend(0..count);
            buf.sort_desc_by_score(|step| step % 5);
            let mut expected: Vec<u32> = (0..count).collect();
            expected.sort_by_key(|&step| Reverse(step % 5));
            assert_eq!(buf.to_vec(), expected, "mismatch for count {count}");
        }
    }

    #[test]
    fn push_scored_sort_unstable_and_truncate_match_vec() {
        let pairs: Vec<(u32, u32)> = (0..64u32).map(|i| ((i * 37) % 11, i)).collect();
        let mut buf = StepBuf::new();
        for &(score, step) in &pairs {
            buf.push_scored(score, step);
        }
        buf.sort_desc_unstable();
        buf.truncate(12);
        buf.push_scored(150, 999);

        let mut reference = pairs;
        reference.sort_unstable_by_key(|&(score, _)| Reverse(score));
        reference.truncate(12);
        reference.push((150, 999));
        let expected: Vec<u32> = reference.into_iter().map(|(_, step)| step).collect();
        assert_eq!(buf.to_vec(), expected);
    }

    #[test]
    fn retain_and_copy_into_keep_order_in_place() {
        let mut buf = StepBuf::new();
        buf.extend(0..32u32);
        let cap = buf.capacity();
        buf.retain(|step| step % 4 == 1);
        assert_eq!(buf.capacity(), cap);
        assert!(!buf.is_empty());
        let mut dst = vec![100u32];
        buf.copy_into(&mut dst);
        assert_eq!(dst, vec![100, 1, 5, 9, 13, 17, 21, 25, 29]);
    }
}
