//! Pure MIDI sequencing and polyphonic synthesis: turns Standard MIDI Files and instrument
//! timbres into mono `f32` audio samples. Knows no settings, cues, tags, files, device, terminal
//! or localization.

pub mod role;
pub mod sequence;
pub mod synth;
pub mod timbre;

#[cfg(test)]
mod test_support;

pub use role::{Hit, Role};
pub use sequence::{Event, EventKind, Sequence, SequenceError};
pub use synth::{DEFAULT_VOICE_LIMIT, Synth, SynthError, render};
pub use timbre::{
    DRUM_CHANNEL, Kit, KitError, MAX_CUTOFF_HZ, MAX_ENVELOPE_SECONDS, MAX_SWEEP_SEMITONES, Timbre,
    TimbreError, Waveform,
};
