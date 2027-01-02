use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::equalizer::Equalizer;
use super::{Audition, Command, Engine, INTERNAL_BLOCK, MAX_CLIPS};
use crate::settings::{EQ_BANDS, EQ_FLAT, EQ_FREQUENCIES_HZ, EQ_MAX_DB, EQ_MIN_DB, Settings};
use crate::test_support::{RATE, TestBundle, load_bundle};

const SECOND: usize = RATE as usize;
const CLICK_LIMIT: f32 = 0.03;

fn render(engine: &mut Engine, samples: usize) -> Vec<f32> {
    let mut out = vec![0.0; samples];
    engine.fill(&mut out);
    out
}

fn rms(samples: &[f32]) -> f64 {
    let sum: f64 = samples
        .iter()
        .map(|&s| {
            let v = f64::from(s);
            v * v
        })
        .sum();
    (sum / samples.len().max(1) as f64).sqrt()
}

fn gain_db(measured: f64, reference: f64) -> f64 {
    20.0 * (measured / reference).log10()
}

fn sine_block(freq_hz: f64, amp: f32, sample_rate: u32, frames: usize) -> Vec<f32> {
    let sr = f64::from(sample_rate);
    (0..frames)
        .map(|i| amp * (TAU * freq_hz * i as f64 / sr).sin() as f32)
        .collect()
}

fn measure_band_db(gains: [i8; EQ_BANDS], test_freq_hz: f64) -> f64 {
    let total = RATE as usize;
    let settle = total / 2;
    let reference = sine_block(test_freq_hz, 0.2, RATE, total);
    let mut processed = reference.clone();
    let mut eq = Equalizer::new(RATE);
    eq.snap(gains);
    for chunk in processed.chunks_mut(INTERNAL_BLOCK) {
        eq.process(chunk);
    }
    gain_db(rms(&processed[settle..]), rms(&reference[settle..]))
}

fn settings_with_eq(equalizer: [i8; EQ_BANDS]) -> Settings {
    Settings {
        equalizer,
        rules: BTreeMap::new(),
        ..Settings::default()
    }
}

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn flat_equalizer_leaves_sine_identical_sample_for_sample() {
    let input = sine_block(1_000.0, 0.35, RATE, 4096);
    let mut output = input.clone();
    let mut eq = Equalizer::new(RATE);
    assert!(eq.is_flat());
    for chunk in output.chunks_mut(INTERNAL_BLOCK) {
        eq.process(chunk);
    }
    for (a, b) in input.iter().zip(output.iter()) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn each_band_boosts_and_cuts_inside_sine_and_spares_outside_sine() {
    let cases: [(usize, f64, f64); EQ_BANDS] = [
        (0, 40.0, 4_000.0),
        (1, 315.0, 8_000.0),
        (2, 1_000.0, 60.0),
        (3, 3_150.0, 80.0),
        (4, 16_000.0, 200.0),
    ];
    for (band, inside_hz, outside_hz) in cases {
        let mut boost = EQ_FLAT;
        boost[band] = EQ_MAX_DB;
        let inside_boost = measure_band_db(boost, inside_hz);
        let outside_boost = measure_band_db(boost, outside_hz);
        assert!(
            inside_boost > 10.0 && inside_boost < 13.0,
            "band {band} ({} Hz) boost at {inside_hz} Hz was {inside_boost:.2} dB",
            EQ_FREQUENCIES_HZ[band]
        );
        assert!(
            outside_boost.abs() < 1.0,
            "band {band} ({} Hz) leaked at {outside_hz} Hz: {outside_boost:.2} dB",
            EQ_FREQUENCIES_HZ[band]
        );

        let mut cut = EQ_FLAT;
        cut[band] = EQ_MIN_DB;
        let inside_cut = measure_band_db(cut, inside_hz);
        let outside_cut = measure_band_db(cut, outside_hz);
        assert!(
            inside_cut < -10.0 && inside_cut > -13.0,
            "band {band} ({} Hz) cut at {inside_hz} Hz was {inside_cut:.2} dB",
            EQ_FREQUENCIES_HZ[band]
        );
        assert!(
            outside_cut.abs() < 1.0,
            "band {band} ({} Hz) cut leaked at {outside_hz} Hz: {outside_cut:.2} dB",
            EQ_FREQUENCIES_HZ[band]
        );
    }
}

#[test]
fn returning_to_flat_ramps_smoothly_back_to_exact_bypass() {
    let mut eq = Equalizer::new(RATE);
    eq.snap([EQ_MAX_DB; EQ_BANDS]);
    assert!(!eq.is_flat());

    let mut warm = sine_block(1_000.0, 0.2, RATE, 2048);
    for chunk in warm.chunks_mut(INTERNAL_BLOCK) {
        eq.process(chunk);
    }

    eq.set_targets(EQ_FLAT);
    let mut transition = sine_block(1_000.0, 0.2, RATE, 4096);
    for chunk in transition.chunks_mut(INTERNAL_BLOCK) {
        eq.process(chunk);
    }
    assert!(eq.is_flat());

    let tail_in = sine_block(440.0, 0.25, RATE, 1024);
    let mut tail_out = tail_in.clone();
    for chunk in tail_out.chunks_mut(INTERNAL_BLOCK) {
        eq.process(chunk);
    }
    for (a, b) in tail_in.iter().zip(tail_out.iter()) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn equalizer_applies_to_music_and_win_but_not_to_short_effects() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let extreme = [EQ_MAX_DB, EQ_MIN_DB, EQ_MAX_DB, EQ_MIN_DB, EQ_MAX_DB];

    let mut effect_flat = Engine::new(Arc::clone(&lib), 1);
    effect_flat.apply(Command::Configure(lib.mix(&settings_with_eq(EQ_FLAT))));
    effect_flat.apply(Command::Play(lib.sound("card_pick").unwrap()));

    let mut effect_eq = Engine::new(Arc::clone(&lib), 1);
    effect_eq.apply(Command::Configure(lib.mix(&settings_with_eq(extreme))));
    effect_eq.apply(Command::Play(lib.sound("card_pick").unwrap()));

    assert_eq!(
        render(&mut effect_flat, SECOND / 4),
        render(&mut effect_eq, SECOND / 4)
    );

    let mut win_flat = Engine::new(Arc::clone(&lib), 1);
    win_flat.apply(Command::Configure(lib.mix(&settings_with_eq(EQ_FLAT))));
    win_flat.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));

    let mut win_eq = Engine::new(Arc::clone(&lib), 1);
    win_eq.apply(Command::Configure(
        lib.mix(&settings_with_eq([EQ_MAX_DB; EQ_BANDS])),
    ));
    win_eq.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));

    let wf = render(&mut win_flat, SECOND / 4);
    let we = render(&mut win_eq, SECOND / 4);
    assert_ne!(wf, we);
    assert!(rms(&we) > rms(&wf));

    let in_game = lib.tag("in-game");
    let mut music_flat = Engine::new(Arc::clone(&lib), 7);
    music_flat.apply(Command::Configure(lib.mix(&settings_with_eq(EQ_FLAT))));
    music_flat.apply(Command::Scene(in_game));

    let mut music_eq = Engine::new(Arc::clone(&lib), 7);
    music_eq.apply(Command::Configure(
        lib.mix(&settings_with_eq([EQ_MAX_DB; EQ_BANDS])),
    ));
    music_eq.apply(Command::Scene(in_game));

    let mf = render(&mut music_flat, SECOND / 4);
    let me = render(&mut music_eq, SECOND / 4);
    assert_ne!(mf, me);
    assert!(rms(&me) > rms(&mf));
}

#[test]
fn equalizer_applies_to_music_audition_but_not_effect_audition() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let boost = [EQ_MAX_DB; EQ_BANDS];
    let longest = Duration::from_millis(300);

    let run = |sound: &str, eq: [i8; EQ_BANDS]| {
        let mut engine = Engine::new(Arc::clone(&lib), 1);
        engine.apply(Command::Configure(lib.mix(&settings_with_eq(eq))));
        let mut clips = [None; MAX_CLIPS];
        clips[0] = lib.clip(sound, longest);
        engine.apply(Command::Audition(Audition { id: 1, clips }));
        render(&mut engine, SECOND / 4)
    };

    assert_eq!(run("card_pick", EQ_FLAT), run("card_pick", boost));
    let m_flat = run("jazz_001", EQ_FLAT);
    let m_boost = run("jazz_001", boost);
    assert_ne!(m_flat, m_boost);
    assert!(rms(&m_boost) > rms(&m_flat));
}

#[test]
fn equalizer_handles_clip_transition_from_music_to_effect_in_one_audition() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let boost = [EQ_MAX_DB; EQ_BANDS];
    let clip_len = Duration::from_millis(120);
    let run = |eq: [i8; EQ_BANDS]| {
        let mut engine = Engine::new(Arc::clone(&lib), 1);
        engine.apply(Command::Configure(lib.mix(&settings_with_eq(eq))));
        let mut clips = [None; MAX_CLIPS];
        clips[0] = lib.clip("jazz_001", clip_len);
        clips[1] = lib.clip("card_pick", clip_len);
        engine.apply(Command::Audition(Audition { id: 1, clips }));
        render(&mut engine, SECOND / 3)
    };
    let flat = run(EQ_FLAT);
    let boosted = run(boost);
    let split = (RATE as usize * 150) / 1000;
    assert_ne!(&flat[..split / 2], &boosted[..split / 2]);
    let effect_rms_flat = rms(&flat[split..]);
    let effect_rms_boosted = rms(&boosted[split..]);
    let diff = gain_db(effect_rms_boosted, effect_rms_flat).abs();
    assert!(
        diff < 0.2,
        "effect clip after music was altered by {diff:.2} dB"
    );
}

#[test]
fn boosted_bands_never_overload_output_or_produce_non_finite_samples() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let mut engine = Engine::new(Arc::clone(&lib), 3);
    let extreme = settings_with_eq([EQ_MAX_DB; EQ_BANDS]);
    engine.apply(Command::Configure(lib.mix(&extreme)));
    engine.apply(Command::Scene(lib.tag("in-game")));
    engine.apply(Command::Play(lib.sound("drum_roll_1").unwrap()));
    engine.apply(Command::Play(lib.sound("trumpets_1").unwrap()));
    for _ in 0..4 {
        engine.apply(Command::Play(lib.sound("card_pick").unwrap()));
    }

    let out = render(&mut engine, SECOND / 2);
    for &s in &out {
        assert!(s.is_finite(), "non-finite sample: {s}");
        assert!(s.abs() <= 1.0, "sample exceeded [-1.0, 1.0]: {s}");
    }
}

#[test]
fn changing_equalizer_mid_piece_is_gradual_and_keeps_piece_playing() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let mut engine = Engine::new(Arc::clone(&lib), 5);
    engine.apply(Command::Configure(
        lib.mix(&settings_with_eq([EQ_MIN_DB; EQ_BANDS])),
    ));
    engine.apply(Command::Scene(lib.tag("in-game")));
    let piece = engine.current_music().expect("music playing").to_owned();

    let before = render(&mut engine, 4096);
    engine.apply(Command::Configure(
        lib.mix(&settings_with_eq([EQ_MAX_DB; EQ_BANDS])),
    ));
    assert_eq!(engine.current_music(), Some(piece.as_str()));
    let after = render(&mut engine, 8192);

    let seam = (after[0] - before[before.len() - 1]).abs();
    let worst = seam.max(max_step(&after));
    assert!(worst <= CLICK_LIMIT, "EQ jump produced click step {worst}");
}

#[test]
fn out_of_range_equalizer_values_clamp_to_limits() {
    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let clamped = lib.mix(&settings_with_eq([
        EQ_MAX_DB, EQ_MIN_DB, EQ_MAX_DB, EQ_MIN_DB, 0,
    ]));
    let raw = lib.mix(&settings_with_eq([99, -99, 13, -13, 0]));
    assert_eq!(clamped, raw);
}

#[test]
fn equalizer_stays_finite_across_sample_rates() {
    for rate in [16_000_u32, 22_050, 44_100, 48_000, 96_000] {
        let mut eq = Equalizer::new(rate);
        eq.snap([EQ_MAX_DB; EQ_BANDS]);
        let mut buf = sine_block(1_000.0, 0.5, rate, 2048);
        for chunk in buf.chunks_mut(INTERNAL_BLOCK) {
            eq.process(chunk);
        }
        assert!(
            buf.iter().all(|s| s.is_finite()),
            "rate {rate} produced non-finite"
        );
    }
}

#[test]
#[ignore = "timing measurement for PR notes; run with --release -- --ignored --nocapture"]
fn measure_equalizer_block_cost() {
    let blocks = 50_000_usize;
    let base = sine_block(440.0, 0.25, RATE, INTERNAL_BLOCK);

    let mut flat = Equalizer::new(RATE);
    let mut buf = base.clone();
    let t0 = Instant::now();
    for _ in 0..blocks {
        flat.process(&mut buf);
    }
    let flat_ns = t0.elapsed().as_nanos() as f64 / blocks as f64;

    let mut active = Equalizer::new(RATE);
    active.snap([6, 3, -2, 4, 6]);
    let mut buf = base.clone();
    let t1 = Instant::now();
    for _ in 0..blocks {
        buf.copy_from_slice(&base);
        active.process(&mut buf);
    }
    let active_ns = t1.elapsed().as_nanos() as f64 / blocks as f64;

    let mut ramping = Equalizer::new(RATE);
    let mut buf = base.clone();
    let t2 = Instant::now();
    for i in 0..blocks {
        if i % 16 == 0 {
            let db = if (i / 16) % 2 == 0 {
                EQ_MAX_DB
            } else {
                EQ_MIN_DB
            };
            ramping.set_targets([db; EQ_BANDS]);
        }
        buf.copy_from_slice(&base);
        ramping.process(&mut buf);
    }
    let ramp_ns = t2.elapsed().as_nanos() as f64 / blocks as f64;

    let lib = Arc::new(load_bundle(&TestBundle::new()));
    let mut eng_flat = Engine::new(Arc::clone(&lib), 1);
    eng_flat.apply(Command::Configure(lib.mix(&settings_with_eq(EQ_FLAT))));
    eng_flat.apply(Command::Scene(lib.tag("in-game")));
    let mut block = [0.0_f32; INTERNAL_BLOCK];
    let t3 = Instant::now();
    for _ in 0..blocks {
        eng_flat.fill(&mut block);
    }
    let eng_flat_ns = t3.elapsed().as_nanos() as f64 / blocks as f64;

    let mut eng_eq = Engine::new(Arc::clone(&lib), 1);
    eng_eq.apply(Command::Configure(
        lib.mix(&settings_with_eq([6, 3, -2, 4, 6])),
    ));
    eng_eq.apply(Command::Scene(lib.tag("in-game")));
    let t4 = Instant::now();
    for _ in 0..blocks {
        eng_eq.fill(&mut block);
    }
    let eng_eq_ns = t4.elapsed().as_nanos() as f64 / blocks as f64;

    let budget_ns = (INTERNAL_BLOCK as f64 / f64::from(RATE)) * 1e9;
    println!(
        "64-sample block budget @ {RATE} Hz: {budget_ns:.0} ns\n\
         Equalizer::process flat:    {flat_ns:.1} ns ({:.3}%)\n\
         Equalizer::process active:  {active_ns:.1} ns ({:.3}%)\n\
         Equalizer::process ramping: {ramp_ns:.1} ns ({:.3}%)\n\
         Engine::fill flat:          {eng_flat_ns:.1} ns ({:.3}%)\n\
         Engine::fill active EQ:     {eng_eq_ns:.1} ns ({:.3}%)",
        100.0 * flat_ns / budget_ns,
        100.0 * active_ns / budget_ns,
        100.0 * ramp_ns / budget_ns,
        100.0 * eng_flat_ns / budget_ns,
        100.0 * eng_eq_ns / budget_ns,
    );
}
