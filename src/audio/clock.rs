//! The time of a piece played in full, measured in 100 %-speed piece time. The output does not
//! report how far it is, so the ticks of the interface count it.

use std::time::{Duration, Instant};

use oxysol_audio::clamp_speed_percent;

/// Denominator for fixed-point speed percentages (`speed_percent / SPEED_SCALE`).
const SPEED_SCALE: u128 = 100;
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// Counts from the first tick after the piece was asked for (or the last seek), up to its length,
/// scaling elapsed real time by the current playback speed percentage.
#[derive(Debug)]
pub(super) struct PieceClock {
    last_now: Option<Instant>,
    position_nanos: u128,
    rem_nanos: u128,
    speed_percent: u8,
    length: Duration,
}

impl PieceClock {
    pub(super) const fn new(length: Duration, speed_percent: u8) -> Self {
        Self {
            last_now: None,
            position_nanos: 0,
            rem_nanos: 0,
            speed_percent: clamp_speed_percent(speed_percent),
            length,
        }
    }

    pub(super) fn tick(&mut self, now: Instant) {
        let Some(prev) = self.last_now.replace(now) else {
            return;
        };
        let delta = now.saturating_duration_since(prev).as_nanos();
        let scaled = delta
            .saturating_mul(u128::from(self.speed_percent))
            .saturating_add(self.rem_nanos);
        self.position_nanos = self
            .position_nanos
            .saturating_add(scaled / SPEED_SCALE)
            .min(self.length.as_nanos());
        self.rem_nanos = scaled % SPEED_SCALE;
    }

    pub(super) fn seek(&mut self, position: Duration) {
        self.position_nanos = position.min(self.length).as_nanos();
        self.rem_nanos = 0;
    }

    pub(super) fn set_speed(&mut self, speed_percent: u8) {
        self.speed_percent = clamp_speed_percent(speed_percent);
    }

    pub(super) const fn position(&self) -> Duration {
        let secs = (self.position_nanos / NANOS_PER_SECOND) as u64;
        let subsec = (self.position_nanos % NANOS_PER_SECOND) as u32;
        Duration::new(secs, subsec)
    }

    pub(super) const fn length(&self) -> Duration {
        self.length
    }
}
