//! The game clock. `GameClock` never reads the system time itself: every call is given the
//! current `Instant`, so tests control it. Pause and modals stop it.

use std::time::Duration;

pub use std::time::Instant;

/// Interval between ticks of the interface loop. Each tick advances notices, audio playback,
/// the win dialog animation, auto-finish, solver polling, search dialog delays, and sample
/// cleanup, then redraws the frame so the board clock and solver work sign advance.
pub const INTERFACE_TICK: Duration = Duration::from_millis(200);

/// Source of the current [`Instant`]. The interactive loop uses [`SystemClock`]; tests and
/// headless runs use [`VirtualClock`].
pub trait Clock {
    fn now(&self) -> Instant;
}

/// The current instant via [`Instant::now`], a monotonic clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// A deterministic clock that holds a fixed base [`Instant`] plus an offset that advances only
/// when stepped explicitly.
#[cfg(any(test, feature = "dev"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualClock {
    base: Instant,
    offset: Duration,
}

#[cfg(any(test, feature = "dev"))]
impl Default for VirtualClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(test, feature = "dev"))]
impl VirtualClock {
    /// A virtual clock anchored at the current instant with zero elapsed offset.
    pub fn new() -> Self {
        Self::from_instant(Instant::now())
    }

    /// A virtual clock anchored at `base` with zero elapsed offset.
    pub const fn from_instant(base: Instant) -> Self {
        Self {
            base,
            offset: Duration::ZERO,
        }
    }

    /// Advances the virtual clock by `duration`.
    pub fn advance(&mut self, duration: Duration) {
        self.offset = self.offset.saturating_add(duration);
    }

    /// Advances the virtual clock by `ms` milliseconds.
    pub fn advance_ms(&mut self, ms: u64) {
        self.advance(Duration::from_millis(ms));
    }

    /// Total time stepped since the base instant.
    pub const fn elapsed(&self) -> Duration {
        self.offset
    }
}

#[cfg(any(test, feature = "dev"))]
impl Clock for VirtualClock {
    fn now(&self) -> Instant {
        self.base + self.offset
    }
}

/// The time zone the statistics history shows its times in. The binary reads the system's offset
/// from UTC once at startup; when the system cannot give it, the history stays in UTC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Zone {
    /// The system's local time zone, `minutes` east of UTC (negative to the west).
    Local { minutes: i32 },
    /// UTC, because the local offset is unknown.
    #[default]
    Utc,
}

impl Zone {
    /// The offset from UTC in whole minutes; zero for UTC.
    pub const fn minutes(self) -> i32 {
        match self {
            Self::Local { minutes } => minutes,
            Self::Utc => 0,
        }
    }

    /// The Unix milliseconds `unix_ms` moved by the offset of the zone.
    pub(crate) fn local_ms(self, unix_ms: i64) -> i64 {
        unix_ms.saturating_add(i64::from(self.minutes()) * MILLIS_PER_MINUTE)
    }
}

pub(crate) const MILLIS_PER_DAY: i64 = 86_400_000;
pub(crate) const MILLIS_PER_MINUTE: i64 = 60_000;

/// A day of the calendar. The caller gives the time it is made from; nothing here reads a clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    pub year: i64,
    pub month: i64,
    pub day: i64,
}

impl Date {
    /// The day in `zone` at `unix_ms` (UTC, Unix milliseconds).
    pub fn at(unix_ms: i64, zone: Zone) -> Self {
        let days = zone.local_ms(unix_ms).div_euclid(MILLIS_PER_DAY);
        let (year, month, day) = civil_date(days);
        Self { year, month, day }
    }

    /// The midnight in UTC at which the day begins, in Unix milliseconds.
    #[cfg(any(test, feature = "dev"))]
    pub fn unix_ms(self) -> i64 {
        day_count(self).saturating_mul(MILLIS_PER_DAY)
    }

    /// The date that `text` writes as `YYYY-MM-DD`, when the calendar has such a day.
    #[cfg(any(test, feature = "dev"))]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text
            .trim()
            .splitn(3, '-')
            .map(|part| part.parse::<u16>().ok());
        let mut next = || parts.next().flatten().map(i64::from);
        let date = Self {
            year: next()?,
            month: next()?,
            day: next()?,
        };
        (Self::at(date.unix_ms(), Zone::Utc) == date).then_some(date)
    }
}

/// The day count since 1970-01-01 of a date, the inverse of [`civil_date`].
#[cfg(any(test, feature = "dev"))]
fn day_count(date: Date) -> i64 {
    let year = date.year - i64::from(date.month <= 2);
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let mi = (date.month + 9).rem_euclid(12);
    let doy = (153 * mi + 2) / 5 + date.day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Year, month and day of a day count since 1970-01-01 in the proleptic Gregorian calendar.
fn civil_date(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let doe = shifted.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mi = (5 * doy + 2) / 153;
    let day = doy - (153 * mi + 2) / 5 + 1;
    let mo = if mi < 10 { mi + 3 } else { mi - 9 };
    (yoe + era * 400 + i64::from(mo <= 2), mo, day)
}

/// Elapsed playing time that can be paused and resumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    accumulated: Duration,
    running_since: Option<Instant>,
}

impl GameClock {
    /// A stopped clock showing `elapsed`.
    pub fn stopped(elapsed: Duration) -> Self {
        Self {
            accumulated: elapsed,
            running_since: None,
        }
    }

    /// Starts or continues counting from `now`. Does nothing when already running.
    pub fn resume(&mut self, now: Instant) {
        if self.running_since.is_none() {
            self.running_since = Some(now);
        }
    }

    /// Stops counting at `now`, keeping the time so far.
    pub fn pause(&mut self, now: Instant) {
        self.accumulated = self.elapsed(now);
        self.running_since = None;
    }

    /// Whether the clock is counting.
    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }

    /// Playing time up to `now`.
    pub fn elapsed(&self, now: Instant) -> Duration {
        match self.running_since {
            Some(since) => self.accumulated + now.saturating_duration_since(since),
            None => self.accumulated,
        }
    }
}

/// Seconds in a minute, for the `m:ss` clock face.
const SECONDS_PER_MINUTE: u64 = 60;
/// Seconds in an hour, from which the clock face gains an hours part.
const SECONDS_PER_HOUR: u64 = 60 * SECONDS_PER_MINUTE;

/// Formats a duration as `m:ss`, or `h:mm:ss` from one hour on.
pub fn format_elapsed(elapsed: Duration) -> String {
    let total = elapsed.as_secs();
    let (hours, minutes, seconds) = (
        total / SECONDS_PER_HOUR,
        total / SECONDS_PER_MINUTE % SECONDS_PER_MINUTE,
        total % SECONDS_PER_MINUTE,
    );
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    #[test]
    fn a_stopped_clock_does_not_advance() {
        let clock = GameClock::stopped(SECOND);
        assert_eq!(clock.elapsed(Instant::now() + SECOND * 10), SECOND);
        assert!(!clock.is_running());
    }

    #[test]
    fn a_running_clock_counts_from_resume() {
        let start = Instant::now();
        let mut clock = GameClock::stopped(SECOND);
        clock.resume(start);
        assert_eq!(clock.elapsed(start + SECOND * 4), SECOND * 5);
        assert!(clock.is_running());
    }

    #[test]
    fn pause_freezes_and_resume_continues() {
        let start = Instant::now();
        let mut clock = GameClock::stopped(Duration::ZERO);
        clock.resume(start);
        clock.pause(start + SECOND * 3);
        assert_eq!(clock.elapsed(start + SECOND * 100), SECOND * 3);
        clock.resume(start + SECOND * 100);
        assert_eq!(clock.elapsed(start + SECOND * 102), SECOND * 5);
    }

    #[test]
    fn resume_while_running_keeps_the_original_start() {
        let start = Instant::now();
        let mut clock = GameClock::stopped(Duration::ZERO);
        clock.resume(start);
        clock.resume(start + SECOND * 2);
        assert_eq!(clock.elapsed(start + SECOND * 3), SECOND * 3);
    }

    #[test]
    fn a_time_before_the_start_counts_as_zero() {
        let start = Instant::now() + SECOND * 5;
        let mut clock = GameClock::stopped(Duration::ZERO);
        clock.resume(start);
        assert_eq!(clock.elapsed(start - SECOND), Duration::ZERO);
    }

    #[test]
    fn elapsed_time_is_formatted() {
        assert_eq!(format_elapsed(Duration::from_secs(0)), "0:00");
        assert_eq!(format_elapsed(Duration::from_secs(65)), "1:05");
        assert_eq!(format_elapsed(Duration::from_secs(3_725)), "1:02:05");
    }

    #[test]
    fn a_written_day_is_read_back_and_a_day_that_does_not_exist_is_refused() {
        for text in [
            "1970-01-01",
            "2000-02-29",
            "2026-12-07",
            "2027-01-06",
            "2028-02-29",
        ] {
            let date = Date::parse(text).expect("a day of the calendar");
            let Date { year, month, day } = date;
            assert_eq!(format!("{year:04}-{month:02}-{day:02}"), text);
            assert_eq!(Date::at(date.unix_ms(), Zone::Utc), date);
            assert_eq!(
                Date::at(date.unix_ms() + MILLIS_PER_DAY - 1, Zone::Utc),
                date
            );
        }
        for text in [
            "",
            "2026",
            "2026-12",
            "2027-02-29",
            "2026-13-01",
            "2026-04-31",
            "day-1-2",
        ] {
            assert_eq!(Date::parse(text), None, "{text}");
        }
    }

    #[test]
    fn virtual_clock_moves_only_when_stepped() {
        let base = Instant::now();
        let mut clock = VirtualClock::from_instant(base);
        assert_eq!(clock.now(), base);
        assert_eq!(clock.elapsed(), Duration::ZERO);

        std::thread::sleep(Duration::from_millis(10));
        assert_eq!(clock.now(), base);
        assert_eq!(clock.elapsed(), Duration::ZERO);

        clock.advance_ms(250);
        assert_eq!(clock.elapsed(), Duration::from_millis(250));
        assert_eq!(clock.now(), base + Duration::from_millis(250));

        clock.advance(Duration::from_secs(2));
        assert_eq!(clock.elapsed(), Duration::from_millis(2_250));
        assert_eq!(clock.now(), base + Duration::from_millis(2_250));
    }
}
