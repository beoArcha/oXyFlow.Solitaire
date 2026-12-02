//! Oscillator waveforms, ADSR envelopes and per-program timbre tables.

use std::collections::BTreeMap;

use serde::Deserialize;
use thiserror::Error;

/// Highest valid MIDI program number (`0..=127`).
pub const MAX_PROGRAM: u8 = 127;
/// Maximum allowed ADSR envelope stage duration and pitch sweep duration in seconds.
pub const MAX_ENVELOPE_SECONDS: f32 = 10.0;
/// Maximum allowed low-pass filter cutoff frequency in hertz.
pub const MAX_CUTOFF_HZ: f32 = 20_000.0;
/// Maximum allowed pitch sweep magnitude in semitones (`-96..=96`).
pub const MAX_SWEEP_SEMITONES: f32 = 96.0;

/// Failure to validate a [`Timbre`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TimbreError {
    #[error("timbre field `{field}` is out of range")]
    OutOfRange { field: &'static str },
}

/// The shape of the oscillator. `noise` is a deterministic pseudo-random source seeded per voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Waveform {
    #[default]
    Sine,
    Square,
    Saw,
    Triangle,
    Noise,
}

/// The timbre of one MIDI program. Times are in seconds, `sustain` and `gain` are `0..=1`, `cutoff`
/// is in hertz with `None` leaving the waveform unfiltered. The `cutoff` corner is accurate well
/// below the Nyquist rate and approximate above roughly a quarter of the sample rate. `sweep` is
/// the starting pitch offset in semitones (`-96..=96`; positive starts above the note, negative
/// below) and `sweep_time` is the glide duration in seconds (`0..=10`), both defaulting to `0.0`
/// (no sweep).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Timbre {
    pub waveform: Waveform,
    pub cutoff: Option<f32>,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub gain: f32,
    pub sweep: f32,
    pub sweep_time: f32,
}

impl Default for Timbre {
    fn default() -> Self {
        Self {
            waveform: Waveform::Sine,
            cutoff: None,
            attack: 0.005,
            decay: 0.05,
            sustain: 0.7,
            release: 0.05,
            gain: 0.5,
            sweep: 0.0,
            sweep_time: 0.0,
        }
    }
}

impl Timbre {
    /// Validates that envelope times, sustain, gain, optional cutoff and sweep fields fall within
    /// supported bounds.
    pub fn validate(&self) -> Result<(), TimbreError> {
        let checks = [
            ("attack", in_seconds(self.attack)),
            ("decay", in_seconds(self.decay)),
            ("release", in_seconds(self.release)),
            ("sustain", in_unit(self.sustain)),
            ("gain", in_unit(self.gain)),
            ("cutoff", self.cutoff.is_none_or(in_cutoff)),
            ("sweep", in_sweep(self.sweep)),
            ("sweep_time", in_seconds(self.sweep_time)),
        ];
        match checks.iter().find(|(_, ok)| !ok) {
            Some((field, _)) => Err(TimbreError::OutOfRange { field }),
            None => Ok(()),
        }
    }
}

fn in_seconds(value: f32) -> bool {
    (0.0..=MAX_ENVELOPE_SECONDS).contains(&value)
}

fn in_unit(value: f32) -> bool {
    (0.0..=1.0).contains(&value)
}

fn in_cutoff(value: f32) -> bool {
    value > 0.0 && value <= MAX_CUTOFF_HZ
}

fn in_sweep(value: f32) -> bool {
    (-MAX_SWEEP_SEMITONES..=MAX_SWEEP_SEMITONES).contains(&value)
}

/// The timbres of a style by MIDI program; undefined programs use the default timbre.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Programs {
    timbres: BTreeMap<u8, Timbre>,
}

impl Programs {
    pub fn new(timbres: BTreeMap<u8, Timbre>) -> Self {
        Self { timbres }
    }

    pub fn get(&self, program: u8) -> Timbre {
        self.timbres.get(&program).copied().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_timbre_is_valid() {
        assert_eq!(Timbre::default().validate(), Ok(()));
    }

    #[test]
    fn timbre_validate_rejects_out_of_range_fields() {
        let cases = [
            (
                "attack",
                Timbre {
                    attack: -0.1,
                    ..Timbre::default()
                },
            ),
            (
                "decay",
                Timbre {
                    decay: 10.1,
                    ..Timbre::default()
                },
            ),
            (
                "release",
                Timbre {
                    release: f32::NAN,
                    ..Timbre::default()
                },
            ),
            (
                "sustain",
                Timbre {
                    sustain: 1.5,
                    ..Timbre::default()
                },
            ),
            (
                "gain",
                Timbre {
                    gain: -0.01,
                    ..Timbre::default()
                },
            ),
            (
                "cutoff",
                Timbre {
                    cutoff: Some(0.0),
                    ..Timbre::default()
                },
            ),
            (
                "cutoff",
                Timbre {
                    cutoff: Some(20_000.5),
                    ..Timbre::default()
                },
            ),
            (
                "sweep",
                Timbre {
                    sweep: 96.5,
                    ..Timbre::default()
                },
            ),
            (
                "sweep",
                Timbre {
                    sweep: -96.5,
                    ..Timbre::default()
                },
            ),
            (
                "sweep",
                Timbre {
                    sweep: f32::NAN,
                    ..Timbre::default()
                },
            ),
            (
                "sweep",
                Timbre {
                    sweep: f32::INFINITY,
                    ..Timbre::default()
                },
            ),
            (
                "sweep",
                Timbre {
                    sweep: f32::NEG_INFINITY,
                    ..Timbre::default()
                },
            ),
            (
                "sweep_time",
                Timbre {
                    sweep_time: -0.01,
                    ..Timbre::default()
                },
            ),
            (
                "sweep_time",
                Timbre {
                    sweep_time: 10.1,
                    ..Timbre::default()
                },
            ),
            (
                "sweep_time",
                Timbre {
                    sweep_time: f32::NAN,
                    ..Timbre::default()
                },
            ),
            (
                "sweep_time",
                Timbre {
                    sweep_time: f32::INFINITY,
                    ..Timbre::default()
                },
            ),
        ];
        for (field, timbre) in cases {
            assert_eq!(timbre.validate(), Err(TimbreError::OutOfRange { field }));
        }
    }

    #[test]
    fn valid_sweep_values_pass_validation() {
        for sweep in [-MAX_SWEEP_SEMITONES, -24.0, 0.0, 24.0, MAX_SWEEP_SEMITONES] {
            for sweep_time in [0.0, 0.04, MAX_ENVELOPE_SECONDS] {
                let timbre = Timbre {
                    sweep,
                    sweep_time,
                    ..Timbre::default()
                };
                assert_eq!(timbre.validate(), Ok(()));
            }
        }
    }

    #[test]
    fn programs_returns_assigned_or_default_timbre() {
        let custom = Timbre {
            waveform: Waveform::Triangle,
            cutoff: Some(1_200.0),
            ..Timbre::default()
        };
        let programs = Programs::new(BTreeMap::from([(73, custom)]));
        assert_eq!(programs.get(73), custom);
        assert_eq!(programs.get(0), Timbre::default());
    }
}
