//! The window of rows shown when the screen is too low for all rows of the active tab.

use crate::widgets::focus::step;

/// The first line to show so that `focus` is inside a window of `height` lines out of `total`.
/// `top` is the line to show together with the focus: its heading, or the focus itself. `current`
/// is where the window was; it moves only as far as it must, and reaching `last_reachable` also
/// reveals any blocked rows after it.
pub(super) fn first_shown(
    total: usize,
    (top, focus): (usize, usize),
    height: usize,
    current: usize,
    last_reachable: usize,
) -> usize {
    if height == 0 {
        return 0;
    }
    let last_start = total.saturating_sub(height);
    let top = top.max((focus + 1).saturating_sub(height));
    let mut start = if top < current {
        top
    } else if focus >= current + height {
        focus + 1 - height
    } else {
        current
    };
    if focus >= last_reachable {
        start = start.max(last_start.min(focus));
    }
    start.min(last_start)
}

/// Keeps `current` when reachable, else moves to the nearest reachable row above it (or below if
/// none above is reachable).
pub(super) fn repair_focus(
    total: usize,
    current: usize,
    is_reachable: impl Fn(usize) -> bool,
) -> usize {
    if total == 0 {
        return 0;
    }
    let current = current.min(total - 1);
    if is_reachable(current) {
        return current;
    }
    (0..current)
        .rev()
        .find(|index| is_reachable(*index))
        .or_else(|| ((current + 1)..total).find(|index| is_reachable(*index)))
        .unwrap_or(current)
}

/// Steps from `current` in `forward` direction, skipping blocked rows and wrapping at both ends.
pub(super) fn step_reachable(
    total: usize,
    current: usize,
    forward: bool,
    is_reachable: impl Fn(usize) -> bool,
) -> usize {
    if total == 0 {
        return 0;
    }
    let mut candidate = current.min(total - 1);
    for _ in 0..total {
        candidate = step(candidate, total, forward);
        if is_reachable(candidate) {
            return candidate;
        }
    }
    current.min(total - 1)
}

/// The reachable row index inside the visible window at `offset` nearest to `current`, falling
/// back to the nearest reachable row above when the whole window is blocked.
pub(super) fn nearest_visible(
    total: usize,
    offset: usize,
    height: usize,
    current: usize,
    is_reachable: impl Fn(usize) -> bool,
) -> usize {
    if total == 0 || height == 0 {
        return 0;
    }
    let last_start = total.saturating_sub(height);
    let start = offset.min(last_start);
    let end = (start + height).min(total);
    let clamped = current.clamp(start, end.saturating_sub(1));
    if is_reachable(clamped) {
        return clamped;
    }
    (start..end)
        .filter(|index| is_reachable(*index))
        .min_by_key(|index| (index.abs_diff(clamped), *index))
        .unwrap_or_else(|| repair_focus(total, clamped, is_reachable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_holds_everything_starts_at_the_top() {
        assert_eq!(first_shown(24, (23, 23), 24, 0, 23), 0);
    }

    #[test]
    fn the_window_follows_the_focus_down_and_back_up() {
        let total = 24;
        let height = 10;
        let mut first = 0;
        for focus in 0..total {
            first = first_shown(total, (focus, focus), height, first, total - 1);
            assert!(focus >= first && focus < first + height);
        }
        assert_eq!(first, total - height);
        for focus in (0..total).rev() {
            first = first_shown(total, (focus, focus), height, first, total - 1);
            assert!(focus >= first && focus < first + height);
        }
        assert_eq!(first, 0);
    }

    #[test]
    fn scrolling_up_to_the_first_row_of_a_section_shows_its_heading() {
        assert_eq!(first_shown(24, (4, 5), 10, 5, 23), 4);
        assert_eq!(first_shown(24, (4, 5), 1, 5, 23), 5);
    }

    #[test]
    fn reaching_the_last_reachable_row_also_shows_blocked_rows_after_it() {
        assert_eq!(first_shown(13, (9, 9), 6, 3, 9), 7);
        assert_eq!(first_shown(13, (3, 3), 6, 0, 3), 3);
    }
}
