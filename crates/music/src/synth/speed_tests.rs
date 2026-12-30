use std::sync::Arc;

use super::*;
use crate::test_support::{Item, RATE, smf_bytes};
use crate::timbre::{Kit, Timbre, Waveform};

const LEAD_PROGRAM: u8 = 73;
const PAD_PROGRAM: u8 = 89;

fn sine_timbre() -> Timbre {
    Timbre {
        waveform: Waveform::Sine,
        cutoff: None,
        attack: 0.005,
        decay: 0.01,
        sustain: 1.0,
        release: 0.02,
        gain: 0.8,
        sweep: 0.0,
        sweep_time: 0.0,
    }
}

fn load_with_program(program: u8, events: &[(u32, Item)]) -> Arc<Sequence> {
    let mut with_program = vec![(0, Item::Program(program))];
    with_program.extend_from_slice(events);
    Arc::new(Sequence::from_midi(&smf_bytes(&with_program), RATE).unwrap())
}

fn fill_vec(synth: &mut Synth, count: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; count];
    synth.fill(&mut out);
    out
}

fn zero_crossing_frequency(samples: &[f32], sample_rate: u32) -> f32 {
    let mut crossings = 0u32;
    for pair in samples.windows(2) {
        if pair[0] <= 0.0 && pair[1] > 0.0 {
            crossings += 1;
        }
    }
    crossings as f32 * sample_rate as f32 / samples.len() as f32
}

fn rms(samples: &[f32]) -> f32 {
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len().max(1) as f32).sqrt()
}

#[test]
fn speed_is_clamped_and_defaults_to_100() {
    let mut synth = Synth::new(RATE, Kit::uniform(sine_timbre()));
    assert_eq!(synth.speed_percent(), DEFAULT_SPEED_PERCENT);
    synth.set_speed_percent(10);
    assert_eq!(synth.speed_percent(), MIN_SPEED_PERCENT);
    synth.set_speed_percent(250);
    assert_eq!(synth.speed_percent(), MAX_SPEED_PERCENT);
    synth.set_speed_percent(125);
    assert_eq!(synth.speed_percent(), 125);
}

#[test]
fn output_at_100_percent_matches_reference_sample_for_sample() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[
            (0, Item::On(60)),
            (240, Item::Off(60)),
            (120, Item::On(64)),
            (240, Item::Off(64)),
            (120, Item::On(67)),
            (240, Item::Off(67)),
            (120, Item::End),
        ],
    );
    let kit = Kit::uniform(sine_timbre());
    let expected = render(seq.clone(), kit.clone());

    let mut synth = Synth::new(RATE, kit);
    synth.set_speed_percent(DEFAULT_SPEED_PERCENT);
    synth.start(seq).unwrap();
    let mut actual = Vec::new();
    while !synth.is_finished() {
        actual.push(synth.next_sample());
    }
    assert_eq!(actual, expected);
}

#[test]
fn pitch_stays_the_same_at_50_100_and_150_percent() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[(0, Item::On(69)), (1920, Item::Off(69)), (480, Item::End)],
    );
    let kit = Kit::uniform(sine_timbre());
    for speed in [MIN_SPEED_PERCENT, DEFAULT_SPEED_PERCENT, MAX_SPEED_PERCENT] {
        let mut synth = Synth::new(RATE, kit.clone());
        synth.set_speed_percent(speed);
        synth.start(seq.clone()).unwrap();
        let samples = fill_vec(&mut synth, RATE as usize);
        let freq = zero_crossing_frequency(&samples[2_000..22_050], RATE);
        assert!(
            (freq - 440.0).abs() < 3.0,
            "speed {speed}% changed pitch to {freq} Hz"
        );
    }
}

#[test]
fn length_at_50_percent_is_double_and_150_percent_is_two_thirds() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[(0, Item::On(60)), (480, Item::Off(60)), (480, Item::End)],
    );
    let seq_len = seq.length();
    let kit = Kit::uniform(sine_timbre());

    let body_samples = |speed: u8| {
        let mut synth = Synth::new(RATE, kit.clone());
        synth.set_speed_percent(speed);
        synth.start(seq.clone()).unwrap();
        let mut count = 0u64;
        while synth.position().is_some() {
            let _ = synth.next_sample();
            count += 1;
        }
        count
    };

    assert_eq!(body_samples(DEFAULT_SPEED_PERCENT), seq_len);
    assert_eq!(body_samples(MIN_SPEED_PERCENT), seq_len * 2);
    assert_eq!(
        body_samples(MAX_SPEED_PERCENT),
        (seq_len * 100).div_ceil(150)
    );
}

#[test]
fn changing_speed_in_the_middle_keeps_position_and_held_notes() {
    let seq = load_with_program(
        PAD_PROGRAM,
        &[
            (0, Item::On(60)),
            (1920, Item::Off(60)),
            (480, Item::On(67)),
            (960, Item::Off(67)),
            (480, Item::End),
        ],
    );
    let mut synth = Synth::new(RATE, Kit::uniform(sine_timbre()));
    synth.start(seq.clone()).unwrap();
    fill_vec(&mut synth, 20_000);
    let before = synth.position().unwrap();
    assert_eq!(before, 20_000);

    synth.set_speed_percent(50);
    assert_eq!(synth.position(), Some(before));
    let during_hold = fill_vec(&mut synth, 10_000);
    assert!(rms(&during_hold) > 0.1, "held note should keep sounding");
    assert_eq!(synth.position(), Some(before + 5_000));

    synth.set_speed_percent(150);
    assert_eq!(synth.position(), Some(before + 5_000));
    fill_vec(&mut synth, 10_000);
    assert_eq!(synth.position(), Some(before + 20_000));

    synth.set_speed_percent(DEFAULT_SPEED_PERCENT);
    assert_eq!(synth.position(), Some(before + 20_000));
    let mut reference = Synth::new(RATE, Kit::uniform(sine_timbre()));
    reference.start(seq).unwrap();
    fill_vec(&mut reference, 40_000);
    assert_eq!(synth.position(), reference.position());
    let resumed = fill_vec(&mut synth, 4_000);
    let expected = fill_vec(&mut reference, 4_000);
    assert_eq!(
        synth.position(),
        reference.position(),
        "position advances identically after returning to 100%"
    );
    assert!(rms(&resumed) > 0.1);
    assert!(rms(&expected) > 0.1);
}

#[test]
fn changing_to_another_speed_for_exact_samples_and_back_to_100_resumes_exact_position() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[
            (0, Item::On(60)),
            (480, Item::Off(60)),
            (480, Item::On(64)),
            (480, Item::Off(64)),
            (480, Item::End),
        ],
    );
    let kit = Kit::uniform(sine_timbre());
    let mut reference = Synth::new(RATE, kit.clone());
    reference.start(seq.clone()).unwrap();
    fill_vec(&mut reference, 25_000);

    let mut synth = Synth::new(RATE, kit);
    synth.start(seq).unwrap();
    synth.set_speed_percent(50);
    fill_vec(&mut synth, 50_000);
    assert_eq!(synth.position(), Some(25_000));
    synth.set_speed_percent(DEFAULT_SPEED_PERCENT);
    let note_onset_window = 30_000;
    let a = fill_vec(&mut synth, note_onset_window);
    let b = fill_vec(&mut reference, note_onset_window);
    assert_eq!(a[20_000..], b[20_000..]);
}

#[test]
fn seeking_while_speed_is_not_100_moves_in_sequence_time_and_keeps_speed() {
    let seq = load_with_program(
        PAD_PROGRAM,
        &[(0, Item::On(60)), (1920, Item::Off(60)), (960, Item::End)],
    );
    let mut synth = Synth::new(RATE, Kit::uniform(sine_timbre()));
    synth.set_speed_percent(50);
    synth.start(seq).unwrap();
    fill_vec(&mut synth, 10_000);
    assert_eq!(synth.position(), Some(5_000));

    synth.seek_to(30_000);
    assert_eq!(synth.position(), Some(30_000));
    assert_eq!(synth.speed_percent(), 50);
    let after = fill_vec(&mut synth, 10_000);
    assert_eq!(synth.position(), Some(35_000));
    assert!(rms(&after[500..]) > 0.1);
}
