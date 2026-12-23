//! Tick resolution of a sheet and the ticks in a second at a tempo.

pub const TICKS_PER_QUARTER: u32 = 480;
pub const TICKS_PER_WHOLE: u32 = 1920;
const SECONDS_PER_MINUTE: u64 = 60;

/// Exact for every tempo, because a minute divides the ticks of a quarter note.
pub(crate) fn ticks_per_second(tempo: u16) -> u64 {
    u64::from(TICKS_PER_QUARTER) / SECONDS_PER_MINUTE * u64::from(tempo)
}
