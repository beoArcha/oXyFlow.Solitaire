//! Oscillator waveforms, ADSR envelopes and per-program timbre tables.

use std::collections::BTreeMap;

use serde::Deserialize;
use thiserror::Error;

/// Highest valid MIDI program number (`0..=127`).
pub const MAX_PROGRAM: u8 = 127;
/// Maximum allowed ADSR envelope stage duration in seconds.
pub const MAX_ENVELOPE_SECONDS: f32 = 10.0;
/// Maximum allowed low-pass filter cutoff frequency in hertz.
pub const MAX_CUTOFF_HZ: f32 = 20_000.0;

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
/// below the Nyquist rate and approximate above roughly a quarter of the sample rate.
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
        }
    }
}

impl Timbre {
    /// Validates that envelope times, sustain, gain and optional cutoff fall within supported bounds.
    pub fn validate(&self) -> Result<(), TimbreError> {
        let checks = [
            ("attack", in_seconds(self.attack)),
            ("decay", in_seconds(self.decay)),
            ("release", in_seconds(self.release)),
            ("sustain", in_unit(self.sustain)),
            ("gain", in_unit(self.gain)),
            ("cutoff", self.cutoff.is_none_or(in_cutoff)),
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
        ];
        for (field, timbre) in cases {
            assert_eq!(timbre.validate(), Err(TimbreError::OutOfRange { field }));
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
