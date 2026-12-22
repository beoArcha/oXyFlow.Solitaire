//! The time of a piece played in full. The output does not report how far it is, so the ticks of the
//! interface count it.

use std::time::{Duration, Instant};

/// Counts from the first tick after the piece was asked for, up to its length.
#[derive(Debug)]
pub(super) struct PieceClock {
    started: Option<Instant>,
    length: Duration,
    position: Duration,
}

impl PieceClock {
    pub(super) const fn new(length: Duration) -> Self {
        Self {
            started: None,
            length,
            position: Duration::ZERO,
        }
    }

    pub(super) fn tick(&mut self, now: Instant) {
        let started = *self.started.get_or_insert(now);
        self.position = now.saturating_duration_since(started).min(self.length);
    }

    pub(super) const fn position(&self) -> Duration {
        self.position
    }
}
