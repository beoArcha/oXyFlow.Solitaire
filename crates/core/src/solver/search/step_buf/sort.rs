/// Maximum slice length sorted with in-place insertion sort before switching to the reused
/// `O(n log n)` scratch buffer.
pub(super) const INSERTION_SORT_LIMIT: usize = 32;

pub(super) fn insertion_sort_desc<S: Copy>(entries: &mut [(u32, S)]) {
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

/// Stable descending sort for large buffers: the packed key `(!score, index)` sorts
/// ascending, which is descending by score with the original order kept between ties.
#[cold]
pub(super) fn stable_sort_desc_large<S: Copy>(
    entries: &mut [(u32, S)],
    scratch: &mut Vec<(u64, S)>,
) {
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
