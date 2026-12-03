//! Frame-timing schedule for win celebrations (at most 4 s, stepped on the 200 ms tick).

use std::time::Duration;

/// Longest time a win celebration animates before settling on its static frame.
pub const MAX_DURATION: Duration = Duration::from_secs(4);

/// Default frame step matching the terminal's 200 ms tick.
pub const FRAME_STEP: Duration = Duration::from_millis(200);

/// Total duration of a celebration with `frame_count` frames, capped at [`MAX_DURATION`].
pub fn duration(frame_count: usize) -> Duration {
    if frame_count <= 1 {
        return Duration::ZERO;
    }
    let transitions = u64::try_from(frame_count - 1).unwrap_or(u64::MAX);
    let step_ms = u64::try_from(FRAME_STEP.as_millis()).unwrap_or(200);
    let max_ms = u64::try_from(MAX_DURATION.as_millis()).unwrap_or(4_000);
    Duration::from_millis(transitions.saturating_mul(step_ms).min(max_ms))
}

/// Returns `(frame_index, finished)` for `frame_count` at `elapsed` time since opening.
/// Single-frame celebrations and reduced motion start already finished on the final static frame.
pub fn frame_at(frame_count: usize, elapsed: Duration, reduced_motion: bool) -> (usize, bool) {
    let last = frame_count.saturating_sub(1);
    if frame_count <= 1 || reduced_motion {
        return (last, true);
    }
    let total = duration(frame_count);
    if elapsed >= total {
        return (last, true);
    }
    let total_ms = total.as_millis();
    let elapsed_ms = elapsed.as_millis();
    let index =
        usize::try_from(elapsed_ms * u128::try_from(last).unwrap_or(0) / total_ms).unwrap_or(last);
    (index.min(last), false)
}
