//! Tick resolution of a sheet and the ticks in a second at a tempo.

/// MIDI ticks per quarter note (TPQN) written by the compiler.
pub const TICKS_PER_QUARTER: u32 = 480;
/// MIDI ticks per whole note (`4 * TICKS_PER_QUARTER`).
pub const TICKS_PER_WHOLE: u32 = 1920;
/// Seconds in one minute, for converting beats per minute to ticks per second.
const SECONDS_PER_MINUTE: u64 = 60;

/// Exact for every tempo, because a minute divides the ticks of a quarter note.
pub(crate) fn ticks_per_second(tempo: u16) -> u64 {
    u64::from(TICKS_PER_QUARTER) / SECONDS_PER_MINUTE * u64::from(tempo)
}
