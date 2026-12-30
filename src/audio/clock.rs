//! The time of a piece played in full. The output does not report how far it is, so the ticks of the
//! interface count it.

use std::time::{Duration, Instant};

/// Counts from the first tick after the piece was asked for (or the last seek), up to its length.
#[derive(Debug)]
pub(super) struct PieceClock {
    started: Option<Instant>,
    last_now: Option<Instant>,
    base: Duration,
    length: Duration,
    position: Duration,
}

impl PieceClock {
    pub(super) const fn new(length: Duration) -> Self {
        Self {
            started: None,
            last_now: None,
            base: Duration::ZERO,
            length,
            position: Duration::ZERO,
        }
    }

    pub(super) fn tick(&mut self, now: Instant) {
        self.last_now = Some(now);
        let started = *self.started.get_or_insert(now);
        self.position = self
            .base
            .saturating_add(now.saturating_duration_since(started))
            .min(self.length);
    }

    pub(super) fn seek(&mut self, position: Duration) {
        let clamped = position.min(self.length);
        self.base = clamped;
        self.started = self.last_now;
        self.position = clamped;
    }

    pub(super) const fn position(&self) -> Duration {
        self.position
    }

    pub(super) const fn length(&self) -> Duration {
        self.length
    }
}
