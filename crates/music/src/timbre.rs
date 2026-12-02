//! Oscillator waveforms, ADSR envelopes and role/hit timbre kits.

use std::collections::BTreeMap;

use serde::Deserialize;
use thiserror::Error;

use super::role::{Hit, Role};

/// Zero-based MIDI channel 10 used for unpitched percussion and fireworks hits.
pub const DRUM_CHANNEL: u8 = 9;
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

/// Failure to build or update a [`Kit`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KitError {
    #[error("missing timbre for role `{role}`")]
    MissingRole { role: &'static str },
    #[error("unpitched role `{role}` has no single timbre")]
    UnpitchedRole { role: &'static str },
    #[error("missing timbre for hit `{hit}`")]
    MissingHit { hit: &'static str },
    #[error("role `{role}`: {source}")]
    InvalidRoleTimbre {
        role: &'static str,
        #[source]
        source: TimbreError,
    },
    #[error("hit `{hit}`: {source}")]
    InvalidHitTimbre {
        hit: &'static str,
        #[source]
        source: TimbreError,
    },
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

/// The timbre of one role or hit. Times are in seconds, `sustain` and `gain` are `0..=1`, `cutoff`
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

/// One [`Timbre`] for every pitched [`Role`] and every [`Hit`]; no fallback for missing entries.
#[derive(Debug, Clone, PartialEq)]
pub struct Kit {
    roles: [Timbre; Role::PITCHED.len()],
    hits: [Timbre; Hit::ALL.len()],
}

impl Kit {
    /// Builds a complete kit from `roles` and `hits`, rejecting missing, unpitched or invalid
    /// entries.
    pub fn new(
        roles: BTreeMap<Role, Timbre>,
        hits: BTreeMap<Hit, Timbre>,
    ) -> Result<Self, KitError> {
        for role in roles.keys() {
            if !role.is_pitched() {
                return Err(KitError::UnpitchedRole { role: role.name() });
            }
        }
        let mut kit = Self::uniform(Timbre::default());
        for role in Role::PITCHED {
            let Some(&timbre) = roles.get(&role) else {
                return Err(KitError::MissingRole { role: role.name() });
            };
            timbre
                .validate()
                .map_err(|source| KitError::InvalidRoleTimbre {
                    role: role.name(),
                    source,
                })?;
            if let Some(slot) = role.pitched_index().and_then(|idx| kit.roles.get_mut(idx)) {
                *slot = timbre;
            }
        }
        for hit in Hit::ALL {
            let Some(&timbre) = hits.get(&hit) else {
                return Err(KitError::MissingHit { hit: hit.name() });
            };
            timbre
                .validate()
                .map_err(|source| KitError::InvalidHitTimbre {
                    hit: hit.name(),
                    source,
                })?;
            if let Some(slot) = kit.hits.get_mut(hit.index()) {
                *slot = timbre;
            }
        }
        Ok(kit)
    }

    /// A kit with `timbre` assigned to every pitched role and hit, for tests and silent placeholders.
    pub const fn uniform(timbre: Timbre) -> Self {
        Self {
            roles: [timbre; Role::PITCHED.len()],
            hits: [timbre; Hit::ALL.len()],
        }
    }

    pub fn role(&self, role: Role) -> Option<Timbre> {
        role.pitched_index()
            .and_then(|idx| self.roles.get(idx))
            .copied()
    }

    pub fn hit(&self, hit: Hit) -> Timbre {
        self.hits[hit.index()]
    }

    pub fn set_role(&mut self, role: Role, timbre: Timbre) -> Result<(), KitError> {
        let Some(idx) = role.pitched_index() else {
            return Err(KitError::UnpitchedRole { role: role.name() });
        };
        timbre
            .validate()
            .map_err(|source| KitError::InvalidRoleTimbre {
                role: role.name(),
                source,
            })?;
        if let Some(slot) = self.roles.get_mut(idx) {
            *slot = timbre;
        }
        Ok(())
    }

    pub fn set_hit(&mut self, hit: Hit, timbre: Timbre) -> Result<(), KitError> {
        timbre
            .validate()
            .map_err(|source| KitError::InvalidHitTimbre {
                hit: hit.name(),
                source,
            })?;
        if let Some(slot) = self.hits.get_mut(hit.index()) {
            *slot = timbre;
        }
        Ok(())
    }

    /// Resolves a MIDI note-on to its role or hit timbre, or `None` when the program or channel-10
    /// key does not belong to any role or hit.
    pub fn timbre_for(&self, channel: u8, key: u8, program: u8) -> Option<Timbre> {
        if channel == DRUM_CHANNEL {
            Hit::from_gm_key(key).map(|hit| self.hit(hit))
        } else {
            Role::from_gm_program(program).and_then(|role| self.role(role))
        }
    }
}

#[cfg(test)]
mod tests;
