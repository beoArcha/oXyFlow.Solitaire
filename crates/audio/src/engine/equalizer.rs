//! Five-band equalizer (low-shelf, three peaking filters, high-shelf) with smooth dB ramping
//! and exact sample-for-sample bypass when every band is at 0 dB.

use std::f64::consts::{SQRT_2, TAU};

use crate::settings::{EQ_BANDS, EQ_FREQUENCIES_HZ, EQ_MAX_DB, EQ_MIN_DB};

/// Duration in seconds over which band gains ramp smoothly after a change (25 ms).
const RAMP_SECONDS: f64 = 0.025;
/// Quality factor for the three middle peaking bands (roughly one-octave bandwidth).
const PEAKING_Q: f64 = SQRT_2;
/// Butterworth shelf slope factor (`sqrt(2)` for slope `S = 1.0`) for bass and treble shelves.
const SHELF_SQRT_TWO: f64 = SQRT_2;
/// Highest fraction of the sample rate allowed for a band frequency so poles stay stable.
const MAX_NYQUIST_FRACTION: f64 = 0.45;
/// State magnitude below which filter memory is flushed to zero to avoid subnormal slowdowns.
const DENORMAL_FLOOR: f64 = 1e-18;
/// Divisor turning decibels into the Audio EQ Cookbook square-root amplitude `A = 10^(dB / 40)`.
const DB_AMPLITUDE_DIVISOR: f64 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BandKind {
    LowShelf,
    Peaking,
    HighShelf,
}

const BAND_KINDS: [BandKind; EQ_BANDS] = [
    BandKind::LowShelf,
    BandKind::Peaking,
    BandKind::Peaking,
    BandKind::Peaking,
    BandKind::HighShelf,
];

#[derive(Debug, Clone, Copy)]
struct Coeffs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Coeffs {
    const IDENTITY: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    fn normalize(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> Self {
        let inv = 1.0 / a0;
        Self {
            b0: b0 * inv,
            b1: b1 * inv,
            b2: b2 * inv,
            a1: a1 * inv,
            a2: a2 * inv,
        }
    }

    fn step_towards(self, target: Self, inv_count: f64) -> Self {
        Self {
            b0: (target.b0 - self.b0) * inv_count,
            b1: (target.b1 - self.b1) * inv_count,
            b2: (target.b2 - self.b2) * inv_count,
            a1: (target.a1 - self.a1) * inv_count,
            a2: (target.a2 - self.a2) * inv_count,
        }
    }

    fn add_assign(&mut self, delta: Self) {
        self.b0 += delta.b0;
        self.b1 += delta.b1;
        self.b2 += delta.b2;
        self.a1 += delta.a1;
        self.a2 += delta.a2;
    }
}

#[derive(Debug, Clone, Copy)]
struct Band {
    kind: BandKind,
    active: bool,
    cos_w0: f64,
    alpha_peaking: f64,
    shelf_factor: f64,
    current_db: f64,
    target_db: f64,
    step_db: f64,
    coeffs: Coeffs,
    s1: f64,
    s2: f64,
}

impl Band {
    fn new(kind: BandKind, frequency_hz: u32, sample_rate: u32) -> Self {
        let freq = f64::from(frequency_hz);
        let sr = f64::from(sample_rate).max(1.0);
        let active = freq > 0.0 && freq < sr * MAX_NYQUIST_FRACTION;
        let w0 = if active { TAU * freq / sr } else { 0.0 };
        let (sin_w0, cos_w0) = w0.sin_cos();
        let alpha_peaking = sin_w0 / (2.0 * PEAKING_Q);
        let shelf_factor = sin_w0 * SHELF_SQRT_TWO;
        Self {
            kind,
            active,
            cos_w0,
            alpha_peaking,
            shelf_factor,
            current_db: 0.0,
            target_db: 0.0,
            step_db: 0.0,
            coeffs: Coeffs::IDENTITY,
            s1: 0.0,
            s2: 0.0,
        }
    }

    fn is_bypassed(&self) -> bool {
        !self.active || (self.current_db == 0.0 && self.target_db == 0.0)
    }

    fn is_ramping(&self) -> bool {
        self.active && self.current_db != self.target_db
    }

    fn snap(&mut self, db: i8) {
        let clamped = f64::from(db.clamp(EQ_MIN_DB, EQ_MAX_DB));
        self.current_db = clamped;
        self.target_db = clamped;
        self.step_db = 0.0;
        self.coeffs = self.coeffs_for(clamped);
        if clamped == 0.0 {
            self.clear_state();
        }
    }

    fn set_target(&mut self, db: i8, ramp_samples: f64) {
        let clamped = f64::from(db.clamp(EQ_MIN_DB, EQ_MAX_DB));
        self.target_db = clamped;
        let diff = (clamped - self.current_db).abs();
        if diff == 0.0 || !self.active {
            self.current_db = clamped;
            self.step_db = 0.0;
            self.coeffs = self.coeffs_for(clamped);
            if clamped == 0.0 {
                self.clear_state();
            }
        } else {
            self.step_db = diff / ramp_samples.max(1.0);
        }
    }

    fn clear_state(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }

    fn advance_db(&mut self, frames: usize) -> f64 {
        let delta = self.step_db * frames as f64;
        if self.current_db < self.target_db {
            self.current_db = (self.current_db + delta).min(self.target_db);
        } else {
            self.current_db = (self.current_db - delta).max(self.target_db);
        }
        self.current_db
    }

    fn coeffs_for(&self, db: f64) -> Coeffs {
        if !self.active || db == 0.0 {
            return Coeffs::IDENTITY;
        }
        let amp = 10.0_f64.powf(db / DB_AMPLITUDE_DIVISOR);
        match self.kind {
            BandKind::Peaking => self.peaking_coeffs(amp),
            BandKind::LowShelf => self.low_shelf_coeffs(amp),
            BandKind::HighShelf => self.high_shelf_coeffs(amp),
        }
    }

    fn peaking_coeffs(&self, amp: f64) -> Coeffs {
        let a_mul = self.alpha_peaking * amp;
        let a_div = self.alpha_peaking / amp;
        let cos = self.cos_w0;
        Coeffs::normalize(
            1.0 + a_mul,
            -2.0 * cos,
            1.0 - a_mul,
            1.0 + a_div,
            -2.0 * cos,
            1.0 - a_div,
        )
    }

    fn low_shelf_coeffs(&self, amp: f64) -> Coeffs {
        let cos = self.cos_w0;
        let two_sqrt_a_alpha = amp.sqrt() * self.shelf_factor;
        let ap1 = amp + 1.0;
        let am1 = amp - 1.0;
        Coeffs::normalize(
            amp * (ap1 - am1 * cos + two_sqrt_a_alpha),
            2.0 * amp * (am1 - ap1 * cos),
            amp * (ap1 - am1 * cos - two_sqrt_a_alpha),
            ap1 + am1 * cos + two_sqrt_a_alpha,
            -2.0 * (am1 + ap1 * cos),
            ap1 + am1 * cos - two_sqrt_a_alpha,
        )
    }

    fn high_shelf_coeffs(&self, amp: f64) -> Coeffs {
        let cos = self.cos_w0;
        let two_sqrt_a_alpha = amp.sqrt() * self.shelf_factor;
        let ap1 = amp + 1.0;
        let am1 = amp - 1.0;
        Coeffs::normalize(
            amp * (ap1 + am1 * cos + two_sqrt_a_alpha),
            -2.0 * amp * (am1 + ap1 * cos),
            amp * (ap1 + am1 * cos - two_sqrt_a_alpha),
            ap1 - am1 * cos + two_sqrt_a_alpha,
            2.0 * (am1 - ap1 * cos),
            ap1 - am1 * cos - two_sqrt_a_alpha,
        )
    }

    fn process_block(&mut self, block: &mut [f32]) {
        if self.is_bypassed() || block.is_empty() {
            return;
        }
        if self.is_ramping() {
            self.process_ramping(block);
        } else {
            self.process_steady(block);
        }
    }

    fn process_steady(&mut self, block: &mut [f32]) {
        let c = self.coeffs;
        let (mut s1, mut s2) = (self.s1, self.s2);
        for sample in block.iter_mut() {
            let x = f64::from(*sample);
            let y = c.b0 * x + s1;
            s1 = c.b1 * x - c.a1 * y + s2;
            s2 = c.b2 * x - c.a2 * y;
            *sample = y as f32;
        }
        self.s1 = flush_denormal(s1);
        self.s2 = flush_denormal(s2);
    }

    fn process_ramping(&mut self, block: &mut [f32]) {
        let next_db = self.advance_db(block.len());
        let target = self.coeffs_for(next_db);
        let step = self.coeffs.step_towards(target, 1.0 / block.len() as f64);
        let mut c = self.coeffs;
        let (mut s1, mut s2) = (self.s1, self.s2);
        for sample in block.iter_mut() {
            c.add_assign(step);
            let x = f64::from(*sample);
            let y = c.b0 * x + s1;
            s1 = c.b1 * x - c.a1 * y + s2;
            s2 = c.b2 * x - c.a2 * y;
            *sample = y as f32;
        }
        self.coeffs = target;
        if self.current_db == 0.0 && self.target_db == 0.0 {
            self.clear_state();
        } else {
            self.s1 = flush_denormal(s1);
            self.s2 = flush_denormal(s2);
        }
    }
}

fn flush_denormal(value: f64) -> f64 {
    if value.abs() < DENORMAL_FLOOR {
        0.0
    } else {
        value
    }
}

/// Real-time five-band equalizer with zero allocations and exact flat bypass.
#[derive(Debug, Clone)]
pub(crate) struct Equalizer {
    bands: [Band; EQ_BANDS],
    ramp_samples: f64,
    flat: bool,
}

impl Equalizer {
    pub(crate) fn new(sample_rate: u32) -> Self {
        let bands =
            std::array::from_fn(|i| Band::new(BAND_KINDS[i], EQ_FREQUENCIES_HZ[i], sample_rate));
        let ramp_samples = (RAMP_SECONDS * f64::from(sample_rate)).max(1.0);
        Self {
            bands,
            ramp_samples,
            flat: true,
        }
    }

    pub(crate) fn is_flat(&self) -> bool {
        self.flat
    }

    pub(crate) fn snap(&mut self, gains: [i8; EQ_BANDS]) {
        for (band, &db) in self.bands.iter_mut().zip(gains.iter()) {
            band.snap(db);
        }
        self.refresh_flat();
    }

    pub(crate) fn set_targets(&mut self, gains: [i8; EQ_BANDS]) {
        for (band, &db) in self.bands.iter_mut().zip(gains.iter()) {
            band.set_target(db, self.ramp_samples);
        }
        self.refresh_flat();
    }

    pub(crate) fn process(&mut self, block: &mut [f32]) {
        if self.flat {
            return;
        }
        for band in &mut self.bands {
            band.process_block(block);
        }
        self.refresh_flat();
    }

    fn refresh_flat(&mut self) {
        self.flat = self.bands.iter().all(Band::is_bypassed);
    }
}
