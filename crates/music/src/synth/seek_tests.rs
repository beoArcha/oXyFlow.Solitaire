use std::sync::Arc;

use super::*;
use crate::test_support::{Item, RATE, smf_bytes};
use crate::timbre::{Kit, Timbre, Waveform};

const PAD_PROGRAM: u8 = 89;
const LEAD_PROGRAM: u8 = 73;
const FADE_SAMPLES: usize = (FADE_SECONDS * RATE as f32) as usize;

fn pad_timbre() -> Timbre {
    Timbre {
        waveform: Waveform::Sine,
        cutoff: None,
        attack: 0.2,
        decay: 0.2,
        sustain: 0.6,
        release: 0.3,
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

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0_f32, f32::max)
}

fn rms(samples: &[f32]) -> f32 {
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len().max(1) as f32).sqrt()
}

fn fill_vec(synth: &mut Synth, count: usize) -> Vec<f32> {
    let mut out = vec![0.0_f32; count];
    synth.fill(&mut out);
    out
}

#[test]
fn seeking_into_a_held_note_keeps_it_audible_at_the_matching_envelope_stage() {
    let seq = load_with_program(
        PAD_PROGRAM,
        &[(0, Item::On(60)), (1920, Item::Off(60)), (960, Item::End)],
    );
    let kit = Kit::uniform(pad_timbre());
    let mut reference = Synth::new(RATE, kit.clone());
    reference.start(seq.clone()).unwrap();
    let full = fill_vec(&mut reference, usize::try_from(seq.length()).unwrap());

    for target_ms in [50usize, 280, 1_000, 2_100] {
        let target = target_ms * (RATE as usize) / 1_000;
        let mut synth = Synth::new(RATE, kit.clone());
        synth.start(seq.clone()).unwrap();
        synth.seek_to(target as u64);
        assert_eq!(synth.position(), Some(target as u64));
        let after = fill_vec(&mut synth, 2_048);
        let settled = &after[FADE_SAMPLES + 32..];
        let expected = &full[target + FADE_SAMPLES + 32..target + 2_048];
        let max_diff = settled
            .iter()
            .zip(expected)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f32, f32::max);
        assert!(
            rms(settled) > 0.05,
            "held note silent at {target_ms} ms (rms={})",
            rms(settled)
        );
        assert!(
            max_diff < 1e-3,
            "envelope/phase mismatch at {target_ms} ms: max_diff={max_diff}"
        );
    }
}

#[test]
fn seeking_to_zero_and_past_the_end_behave_as_start_and_stop() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[(0, Item::On(64)), (960, Item::Off(64)), (480, Item::End)],
    );
    let kit = Kit::uniform(pad_timbre());
    let mut synth = Synth::new(RATE, kit);
    synth.start(seq.clone()).unwrap();
    fill_vec(&mut synth, 20_000);
    synth.seek_to(0);
    assert_eq!(synth.position(), Some(0));
    let from_start = fill_vec(&mut synth, 4_096);
    assert!(rms(&from_start) > 0.01);

    synth.seek_to(seq.length() + 10_000);
    assert_eq!(synth.position(), None);
    let tail = fill_vec(&mut synth, FADE_SAMPLES + 64);
    assert!(synth.is_finished());
    assert!(tail.last().copied() == Some(0.0));
}

#[test]
fn seeking_and_rapid_re_seeks_have_no_click_beyond_normal_playback() {
    let seq = load_with_program(
        PAD_PROGRAM,
        &[
            (0, Item::On(60)),
            (960, Item::Off(60)),
            (0, Item::On(67)),
            (960, Item::Off(67)),
            (960, Item::On(72)),
            (960, Item::Off(72)),
        ],
    );
    let kit = Kit::uniform(Timbre {
        attack: 0.01,
        decay: 0.02,
        sustain: 0.9,
        release: 0.2,
        gain: 0.9,
        ..pad_timbre()
    });
    let normal = render(seq.clone(), kit.clone());
    let normal_max_step = max_step(&normal);

    let mut synth = Synth::new(RATE, kit);
    synth.start(seq).unwrap();
    let mut combined = fill_vec(&mut synth, 12_000);
    let jump_start = combined.len();
    synth.seek_to(40_000);
    combined.extend(fill_vec(&mut synth, 30));
    synth.seek_to(80_000);
    combined.extend(fill_vec(&mut synth, 40));
    synth.seek_to(25_000);
    combined.extend(fill_vec(&mut synth, FADE_SAMPLES + 512));

    let jump_window = &combined[jump_start - 4..];
    let jump_max_step = max_step(jump_window);
    assert!(
        jump_max_step <= normal_max_step * 1.25 + 0.01,
        "jump clicked: jump_max_step={jump_max_step}, normal_max_step={normal_max_step}"
    );
}

#[test]
fn seeking_after_stop_is_a_noop_and_set_kit_keeps_position() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[(0, Item::On(60)), (1920, Item::Off(60)), (480, Item::End)],
    );
    let mut synth = Synth::new(RATE, Kit::uniform(pad_timbre()));
    synth.seek_to(10_000);
    assert_eq!(synth.position(), None);

    synth.start(seq).unwrap();
    synth.seek_to(20_000);
    assert_eq!(synth.position(), Some(20_000));
    let mut square_kit = Kit::uniform(Timbre {
        waveform: Waveform::Square,
        ..pad_timbre()
    });
    square_kit
        .set_role(
            crate::Role::Lead,
            Timbre {
                waveform: Waveform::Square,
                ..pad_timbre()
            },
        )
        .unwrap();
    synth.set_kit(square_kit);
    assert_eq!(synth.position(), Some(20_000));
}

#[test]
fn seeking_across_swept_and_filtered_notes_produces_finite_audio_and_keeps_future_onsets() {
    let seq = load_with_program(
        LEAD_PROGRAM,
        &[
            (0, Item::On(48)),
            (960, Item::Off(48)),
            (480, Item::On(72)),
            (480, Item::Off(72)),
            (0, Item::End),
        ],
    );
    let timbre = Timbre {
        waveform: Waveform::Saw,
        cutoff: Some(1_800.0),
        attack: 0.01,
        decay: 0.05,
        sustain: 0.7,
        release: 0.1,
        gain: 0.7,
        sweep: 12.0,
        sweep_time: 0.25,
    };
    let mut synth = Synth::new(RATE, Kit::uniform(timbre));
    synth.start(seq).unwrap();
    synth.seek_to(22_050);
    let rest = fill_vec(&mut synth, 66_150);
    assert!(rest.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    assert!(rms(&rest[FADE_SAMPLES..10_000]) > 0.01);
    assert!(rms(&rest[45_000..55_000]) > 0.01);
}
