//! Frame timing of win celebrations.

use std::time::Duration;

/// Longest time a win celebration animates at a steady pace before settling on its static frame.
pub const MAX_DURATION: Duration = Duration::from_secs(4);

/// One celebration frame per interface tick.
pub const FRAME_STEP: Duration = crate::clock::INTERFACE_TICK;

/// When the frames of a celebration change.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pace {
    /// A new frame every [`FRAME_STEP`].
    #[default]
    Steady,
    /// Every frame at its own moment of the win piece. The last one stands until the piece ends.
    Music {
        starts: &'static [Duration],
        length: Duration,
    },
}

impl Pace {
    pub fn duration(self, frame_count: usize) -> Duration {
        match self {
            Self::Steady => duration(frame_count),
            Self::Music { length, .. } => length,
        }
    }

    /// As [`frame_at`], at this pace.
    pub fn frame_at(
        self,
        frame_count: usize,
        elapsed: Duration,
        reduced_motion: bool,
    ) -> (usize, bool) {
        match self {
            Self::Music { starts, length } if !reduced_motion => {
                let begun = starts.partition_point(|start| *start <= elapsed);
                (begun.saturating_sub(1), elapsed >= length)
            }
            Self::Steady | Self::Music { .. } => frame_at(frame_count, elapsed, reduced_motion),
        }
    }

    /// The moment of the next change after `elapsed`; `None` at a steady pace, which the interface
    /// tick keeps, and after the end.
    pub fn next_change(self, elapsed: Duration) -> Option<Duration> {
        let Self::Music { starts, length } = self else {
            return None;
        };
        let moments = starts.iter().copied().chain([length]);
        moments.into_iter().find(|moment| *moment > elapsed)
    }
}

/// The time of a note that begins `sixteenths` sixteenth notes after the start of a piece, in whole
/// milliseconds and never before the note.
pub(super) const fn note_time(sixteenths: u32, quarters_per_minute: u32) -> Duration {
    const SIXTEENTHS_PER_QUARTER: u32 = 4;
    const MINUTE_MS: u32 = 60_000;
    let ms = (sixteenths * MINUTE_MS).div_ceil(quarters_per_minute * SIXTEENTHS_PER_QUARTER);
    Duration::from_millis(ms as u64)
}

/// Total duration of a steady celebration with `frame_count` frames, capped at [`MAX_DURATION`].
pub fn duration(frame_count: usize) -> Duration {
    let transitions = u32::try_from(frame_count.saturating_sub(1)).unwrap_or(u32::MAX);
    FRAME_STEP.saturating_mul(transitions).min(MAX_DURATION)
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
    let scaled = u128::from(u64::try_from(last).unwrap_or(u64::MAX));
    let index = usize::try_from(elapsed.as_nanos() * scaled / total.as_nanos()).unwrap_or(last);
    (index.min(last), false)
}
