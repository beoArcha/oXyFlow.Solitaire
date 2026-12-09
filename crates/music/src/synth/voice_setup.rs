//! The per-note numbers a voice derives from its timbre and the sample rate.

use std::f32::consts::TAU;

const A4_KEY: f32 = 69.0;
const A4_HZ: f32 = 440.0;

pub(super) fn sweep_setup(
    target_increment: f32,
    sweep: f32,
    sweep_time: f32,
    sample_rate: f32,
) -> (f32, u32, f32, f32) {
    if sweep == 0.0 || sweep_time <= 0.0 {
        return (target_increment, 0, 0.0, 0.0);
    }
    let count = (steps(sweep_time, sample_rate).round() as u32).max(1);
    let start_increment = super::voice::swept(target_increment, sweep);
    (start_increment, count, sweep, sweep / count as f32)
}

pub(super) fn steps(seconds: f32, sample_rate: f32) -> f32 {
    (seconds * sample_rate).max(1.0)
}

pub(super) fn frequency(key: u8) -> f32 {
    A4_HZ * ((f32::from(key) - A4_KEY) / 12.0).exp2()
}

/// A per-voice seed for the noise generator, derived from the note-start order: two notes never
/// share a generator state.
pub(super) fn noise_seed(order: u64) -> u32 {
    (order as u32).wrapping_mul(2_166_136_261).wrapping_add(1)
}

/// The one-pole coefficient of a `cutoff` at `sample_rate`. It approximates the -3 dB corner of an
/// ideal low-pass: accurate well below the Nyquist rate, and above roughly a quarter of the sample
/// rate it rounds toward a pass-through. The style schema caps `cutoff` at 20000 Hz, which keeps
/// the corner usable at every ordinary output rate.
pub(super) fn low_pass_alpha(cutoff: f32, sample_rate: f32) -> f32 {
    1.0 - (-TAU * cutoff / sample_rate).exp()
}
