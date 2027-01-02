//! Pure frame selection and read-only rendering of win celebration film strips.

use std::time::Duration;

use ratatui::buffer::Buffer;

use super::Headless;
use crate::celebration::{self, CelebrationId, Pace};

/// Allowed frame counts for a win film strip.
pub const STRIP_COUNTS: [usize; 3] = [4, 8, 16];
/// Default frame count when a strip request omits `frames`.
pub const DEFAULT_STRIP_FRAMES: usize = 8;

/// One selected frame of a win celebration film strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripFrame {
    pub index: usize,
    pub total_frames: usize,
    pub elapsed_ms: u64,
}

/// A rendered win dialog buffer together with its developer label.
#[derive(Debug, Clone)]
pub struct RenderedStripFrame {
    pub frame: StripFrame,
    pub buffer: Buffer,
    pub label: String,
}

/// Selects evenly spaced distinct frames from `0..frame_count`, always including the first and
/// last frame. When `requested >= frame_count`, every frame appears once. Under `reduced_motion`
/// or for a single-frame animation, only the final static frame is returned.
pub fn strip_frames(frame_count: usize, requested: usize, reduced_motion: bool) -> Vec<StripFrame> {
    if frame_count == 0 {
        return Vec::new();
    }
    let last = frame_count - 1;
    let total_ms =
        u64::try_from(celebration::duration(frame_count).as_millis()).unwrap_or(u64::MAX);
    if reduced_motion || frame_count == 1 {
        return vec![StripFrame {
            index: last,
            total_frames: frame_count,
            elapsed_ms: total_ms,
        }];
    }
    let count = requested.max(1).min(frame_count);
    if count == 1 {
        return vec![StripFrame {
            index: 0,
            total_frames: frame_count,
            elapsed_ms: 0,
        }];
    }
    if count == frame_count {
        return (0..frame_count)
            .map(|index| strip_entry(index, frame_count, last, total_ms))
            .collect();
    }
    let steps = count - 1;
    (0..count)
        .map(|slot| {
            let index = (slot * last + steps / 2) / steps;
            strip_entry(index, frame_count, last, total_ms)
        })
        .collect()
}

fn strip_entry(index: usize, total_frames: usize, last: usize, total_ms: u64) -> StripFrame {
    let elapsed_ms = if last == 0 {
        0
    } else {
        let index_num = u128::from(u64::try_from(index).unwrap_or(u64::MAX));
        let last_num = u128::from(u64::try_from(last).unwrap_or(u64::MAX));
        u64::try_from(index_num * u128::from(total_ms) / last_num).unwrap_or(u64::MAX)
    };
    StripFrame {
        index,
        total_frames,
        elapsed_ms,
    }
}

/// Gives a frame that follows the music its own time.
fn at_pace(frame: StripFrame, pace: Pace) -> StripFrame {
    let Pace::Music { starts, .. } = pace else {
        return frame;
    };
    let start = starts.get(frame.index).copied().unwrap_or_default();
    StripFrame {
        elapsed_ms: u64::try_from(start.as_millis()).unwrap_or(u64::MAX),
        ..frame
    }
}

/// Developer-facing caption shown beneath one strip frame.
pub fn strip_label(frame: StripFrame) -> String {
    format!("frame {}  {} ms", frame.index, frame.elapsed_ms)
}

impl Headless {
    /// Renders the frames of `id` for a film strip without changing the session, frame counter,
    /// clock, celebration picker, audio or layout warnings.
    pub fn render_win_strip(&self, id: CelebrationId, requested: usize) -> Vec<RenderedStripFrame> {
        let pace = celebration::spec(id).pace;
        let info = celebration::celebration_info(id);
        let selected = strip_frames(info.frames, requested, self.app.settings().reduced_motion);
        selected
            .into_iter()
            .map(|frame| at_pace(frame, pace))
            .filter_map(|frame| {
                let buffer = self
                    .app
                    .render_win_dialog(id, Duration::from_millis(frame.elapsed_ms))?;
                Some(RenderedStripFrame {
                    label: strip_label(frame),
                    frame,
                    buffer,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_frames_always_include_first_and_last_without_duplicates() {
        for total in [2, 3, 4, 8, 12, 17, 19, 20, 21] {
            for requested in STRIP_COUNTS {
                let frames = strip_frames(total, requested, false);
                let expected = requested.min(total);
                assert_eq!(frames.len(), expected, "total={total} req={requested}");
                assert_eq!(frames.first().map(|f| f.index), Some(0));
                assert_eq!(frames.last().map(|f| f.index), Some(total - 1));
                for pair in frames.windows(2) {
                    assert!(
                        pair[0].index < pair[1].index,
                        "duplicate or unsorted: {pair:?}"
                    );
                    assert!(
                        pair[0].elapsed_ms < pair[1].elapsed_ms,
                        "times not strictly increasing: {pair:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn reduced_motion_and_single_frame_return_only_final_frame() {
        let reduced = strip_frames(19, 8, true);
        assert_eq!(reduced.len(), 1);
        assert_eq!(reduced[0].index, 18);
        assert_eq!(reduced[0].elapsed_ms, 3600);

        let single = strip_frames(1, 8, false);
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].index, 0);
        assert_eq!(single[0].elapsed_ms, 0);
    }

    #[test]
    fn strip_frames_handles_zero_and_fewer_frames_than_requested() {
        assert!(strip_frames(0, 8, false).is_empty());
        let short = strip_frames(3, 8, false);
        let indices: Vec<usize> = short.iter().map(|f| f.index).collect();
        assert_eq!(indices, vec![0, 1, 2]);
        let times: Vec<u64> = short.iter().map(|f| f.elapsed_ms).collect();
        assert_eq!(times, vec![0, 200, 400]);
    }

    #[test]
    fn strip_label_names_frame_and_time() {
        let label = strip_label(StripFrame {
            index: 13,
            total_frames: 19,
            elapsed_ms: 2600,
        });
        assert_eq!(label, "frame 13  2600 ms");
    }
}
