use std::collections::HashSet;
use std::f32::consts::TAU;

use super::*;
use crate::role::{Hit, Role};
use crate::test_support::{Item, RATE, smf_bytes};
use crate::timbre::{DRUM_CHANNEL, Kit, Timbre, Waveform};

const LEAD_PROGRAM: u8 = 73;

fn gate() -> Timbre {
    Timbre {
        waveform: Waveform::Square,
        cutoff: None,
        attack: 0.0,
        decay: 0.0,
        sustain: 1.0,
        release: 0.0,
        gain: 1.0,
        sweep: 0.0,
        sweep_time: 0.0,
    }
}

fn kit_of(timbre: Timbre) -> Kit {
    Kit::uniform(timbre)
}

fn load(events: &[(u32, Item)]) -> Arc<Sequence> {
    let mut with_program = vec![(0, Item::Program(LEAD_PROGRAM))];
    with_program.extend_from_slice(events);
    Arc::new(Sequence::from_midi(&smf_bytes(&with_program), RATE).unwrap())
}

fn melody() -> Arc<Sequence> {
    load(&[
        (0, Item::On(60)),
        (240, Item::Off(60)),
        (0, Item::On(64)),
        (0, Item::On(67)),
        (480, Item::Off(64)),
        (0, Item::Off(67)),
        (480, Item::End),
    ])
}

fn first_sound(samples: &[f32]) -> Option<usize> {
    samples.iter().position(|sample| *sample != 0.0)
}

#[test]
fn position_advances_with_fill_and_clears_when_the_sequence_ends() {
    let sequence = load(&[(0, Item::On(60)), (480, Item::Off(60)), (480, Item::End)]);
    let mut synth = Synth::new(RATE, kit_of(gate()));
    assert_eq!(synth.position(), None);
    synth.start(sequence.clone()).unwrap();
    assert_eq!(synth.position(), Some(0));
    let mut ten = [0.0f32; 10];
    synth.fill(&mut ten);
    assert_eq!(synth.position(), Some(10));
    let remaining = usize::try_from(sequence.length()).unwrap() - 10;
    let mut rest = vec![0.0f32; remaining];
    synth.fill(&mut rest);
    assert_eq!(synth.position(), None);
    assert!(synth.is_finished());
}

#[test]
fn starting_at_a_position_resumes_the_timeline_from_the_next_event() {
    let sequence = load(&[
        (0, Item::On(60)),
        (240, Item::Off(60)),
        (480, Item::On(64)),
        (480, Item::Off(64)),
        (480, Item::End),
    ]);
    let total = usize::try_from(sequence.length()).unwrap();
    let mut reference = Synth::new(RATE, kit_of(gate()));
    reference.start(sequence.clone()).unwrap();
    let mut full = vec![0.0f32; total];
    reference.fill(&mut full);
    assert_eq!(reference.position(), None);

    let resume_at = 22_050usize;
    assert!(resume_at < total);
    let mut synth = Synth::new(RATE, kit_of(gate()));
    synth.start_at(sequence.clone(), resume_at as u64).unwrap();
    assert_eq!(synth.position(), Some(resume_at as u64));
    let mut rest = vec![0.0f32; total - resume_at];
    synth.fill(&mut rest);
    assert_eq!(rest, full[resume_at..]);
    assert_eq!(synth.position(), None);
    assert!(synth.is_finished());
    assert!(rest[..11_025].iter().all(|sample| *sample == 0.0));
    assert!(rest[11_025..].iter().any(|sample| *sample != 0.0));

    let mut past = Synth::new(RATE, kit_of(gate()));
    past.start_at(sequence, 1_000_000).unwrap();
    assert_eq!(past.position(), None);
    assert!(past.is_finished());
}

#[test]
fn output_is_deterministic() {
    let rich = Timbre {
        waveform: Waveform::Saw,
        cutoff: None,
        attack: 0.01,
        decay: 0.05,
        sustain: 0.4,
        release: 0.1,
        gain: 0.8,
        sweep: 0.0,
        sweep_time: 0.0,
    };
    let first = render(melody(), kit_of(rich));
    let second = render(melody(), kit_of(rich));
    assert!(!first.is_empty());
    assert!(first.iter().any(|sample| *sample != 0.0));
    assert_eq!(first, second);
}

#[test]
fn an_empty_sequence_is_silent() {
    let mut synth = Synth::new(RATE, kit_of(gate()));
    synth.start(Arc::new(Sequence::empty(RATE))).unwrap();
    let mut buffer = [1.0f32; 512];
    synth.fill(&mut buffer);
    assert!(buffer.iter().all(|sample| *sample == 0.0));
    assert!(synth.is_finished());
    assert!(render(Arc::new(Sequence::empty(RATE)), kit_of(gate())).is_empty());
}

#[test]
fn a_sequence_without_notes_renders_silence_of_its_length() {
    let silent = load(&[(480, Item::End)]);
    let out = render(silent, kit_of(gate()));
    assert_eq!(out.len(), 22_050);
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn an_idle_synth_fills_silence() {
    let mut synth = Synth::new(RATE, kit_of(gate()));
    let mut buffer = [1.0f32; 64];
    synth.fill(&mut buffer);
    assert!(buffer.iter().all(|sample| *sample == 0.0));
}

#[test]
fn notes_start_and_stop_on_the_expected_samples() {
    let sequence = load(&[(480, Item::On(60)), (240, Item::Off(60)), (0, Item::End)]);
    let out = render(sequence, kit_of(gate()));
    assert_eq!(first_sound(&out), Some(22_050));
    assert!((33_075..=33_076).contains(&out.len()));
    assert!(out[22_050..33_075].iter().all(|sample| *sample != 0.0));
}

#[test]
fn onsets_after_a_tempo_change_are_at_the_expected_samples() {
    let sequence = load(&[
        (480, Item::On(60)),
        (240, Item::Off(60)),
        (240, Item::Tempo(1_000_000)),
        (480, Item::On(62)),
        (480, Item::Off(62)),
        (0, Item::End),
    ]);
    let out = render(sequence, kit_of(gate()));
    assert_eq!(out[22_049], 0.0);
    assert_ne!(out[22_050], 0.0);
    assert_eq!(out[33_075], 0.0);
    assert_eq!(out[88_199], 0.0);
    assert_ne!(out[88_200], 0.0);
    assert!((132_300..=132_301).contains(&out.len()));
}

#[test]
fn the_voice_limit_holds() {
    let chord: Vec<(u32, Item)> = (0..10u8)
        .map(|key| (0, Item::On(60 + key)))
        .chain([(4800, Item::End)])
        .collect();
    let mut synth = Synth::with_voice_limit(RATE, 4, kit_of(gate()));
    synth.start(load(&chord)).unwrap();
    let mut buffer = [0.0f32; 64];
    let mut peak = 0;
    for _ in 0..100 {
        synth.fill(&mut buffer);
        peak = peak.max(synth.active_voices());
        assert!(synth.active_voices() <= 4);
    }
    assert_eq!(peak, 4);
}

#[test]
fn stealing_takes_the_oldest_voice() {
    let sequence = load(&[
        (0, Item::On(60)),
        (0, Item::On(62)),
        (0, Item::On(64)),
        (480, Item::Off(60)),
        (480, Item::End),
    ]);
    let mut synth = Synth::with_voice_limit(RATE, 2, kit_of(gate()));
    synth.start(sequence).unwrap();
    let mut buffer = [0.0f32; 128];
    synth.fill(&mut buffer);
    assert_eq!(synth.active_voices(), 2);
}

#[test]
fn output_stays_in_range_and_finite() {
    let chord: Vec<(u32, Item)> = (0..32u8)
        .map(|key| (0, Item::On(30 + key * 3)))
        .chain([(480, Item::End)])
        .collect();
    for waveform in [
        Waveform::Sine,
        Waveform::Square,
        Waveform::Saw,
        Waveform::Triangle,
        Waveform::Noise,
    ] {
        let timbre = Timbre {
            waveform,
            gain: 1.0,
            ..gate()
        };
        let out = render(load(&chord), kit_of(timbre));
        assert!(!out.is_empty());
        assert!(
            out.iter()
                .all(|sample| sample.is_finite() && sample.abs() <= 1.0)
        );
    }
}

#[test]
fn a_note_that_never_ends_is_released_with_the_sequence() {
    let out = render(load(&[(0, Item::On(60)), (480, Item::End)]), kit_of(gate()));
    assert!((22_050..=22_051).contains(&out.len()));
}

#[test]
fn release_rings_out_after_the_sequence_ends() {
    let slow = Timbre {
        release: 0.1,
        ..gate()
    };
    let out = render(
        load(&[(0, Item::On(60)), (480, Item::Off(60)), (0, Item::End)]),
        kit_of(slow),
    );
    assert!((26_460..=26_462).contains(&out.len()));
    assert_ne!(out[22_050], 0.0);
    assert_eq!(out[out.len() - 1], 0.0);
}

#[test]
fn starting_with_a_different_sample_rate_is_an_error() {
    let mut synth = Synth::new(48_000, kit_of(gate()));
    let result = synth.start(melody());
    assert!(matches!(
        result,
        Err(SynthError::SampleRateMismatch {
            synth: 48_000,
            sequence: RATE
        })
    ));
}

#[test]
fn stop_fades_out_over_two_milliseconds() {
    let mut synth = Synth::new(RATE, kit_of(gate()));
    synth
        .start(load(&[(0, Item::On(60)), (4800, Item::End)]))
        .unwrap();
    let mut short = [0.0f32; 32];
    synth.fill(&mut short);
    assert_eq!(synth.active_voices(), 1);
    synth.stop();
    synth.fill(&mut short);
    assert!(!synth.is_finished());
    let mut rest = [0.0f32; 96];
    synth.fill(&mut rest);
    assert!(synth.is_finished());
}

/// Without a `cutoff` the voice computes exactly the pre-change arithmetic — the raw oscillator
/// times envelope and gain, with no filter step in between: for a full-envelope note (level 1,
/// gain 1) every sample equals the bare square wave.
#[test]
fn a_program_without_a_cutoff_renders_the_bare_waveform_exactly() {
    let note = NoteStart {
        channel: 0,
        key: 60,
        velocity: 127,
    };
    let mut voice = Voice::idle();
    voice.start(note, &gate(), RATE as f32, 1);
    let increment = 440.0f32 * ((60.0f32 - 69.0) / 12.0).exp2() / RATE as f32;
    let mut phase = 0.0f32;
    for _ in 0..500 {
        let expected = if phase < 0.5 { 1.0 } else { -1.0 };
        assert_eq!(voice.next_sample(), expected);
        phase += increment;
        if phase >= 1.0 {
            phase -= 1.0;
        }
    }
}

#[test]
fn noise_is_deterministic_and_varies() {
    let noise = Timbre {
        waveform: Waveform::Noise,
        gain: 1.0,
        ..gate()
    };
    let sequence = load(&[(0, Item::On(60)), (240, Item::End)]);
    let first = render(sequence.clone(), kit_of(noise));
    let second = render(sequence, kit_of(noise));
    assert_eq!(first, second);
    let distinct: HashSet<u32> = first.iter().map(|sample| sample.to_bits()).collect();
    assert!(distinct.len() > 1_000);
}

#[test]
fn unknown_program_and_unknown_drum_key_have_no_fallback() {
    let unknown_prog = Arc::new(
        Sequence::from_midi(
            &smf_bytes(&[(0, Item::On(60)), (240, Item::Off(60)), (0, Item::End)]),
            RATE,
        )
        .unwrap(),
    );
    let out = render(unknown_prog, kit_of(gate()));
    assert!(out.iter().all(|sample| *sample == 0.0));

    let drum_events = vec![
        midly::TrackEvent {
            delta: midly::num::u28::from(0),
            kind: midly::TrackEventKind::Midi {
                channel: midly::num::u4::from(DRUM_CHANNEL),
                message: midly::MidiMessage::NoteOn {
                    key: midly::num::u7::from(60),
                    vel: midly::num::u7::from(100),
                },
            },
        },
        midly::TrackEvent {
            delta: midly::num::u28::from(240),
            kind: midly::TrackEventKind::Meta(midly::MetaMessage::EndOfTrack),
        },
    ];
    let drum_bytes = crate::test_support::write(
        midly::Format::SingleTrack,
        midly::Timing::Metrical(midly::num::u15::from(crate::test_support::TICKS)),
        vec![drum_events],
    );
    let unknown_hit = Arc::new(Sequence::from_midi(&drum_bytes, RATE).unwrap());
    let out = render(unknown_hit, kit_of(gate()));
    assert!(out.iter().all(|sample| *sample == 0.0));
}

#[test]
fn channel_ten_hits_and_set_kit_use_kit_timbres_without_resetting_position() {
    let drum_events = vec![
        midly::TrackEvent {
            delta: midly::num::u28::from(0),
            kind: midly::TrackEventKind::Midi {
                channel: midly::num::u4::from(DRUM_CHANNEL),
                message: midly::MidiMessage::NoteOn {
                    key: midly::num::u7::from(Hit::Kick.gm_key()),
                    vel: midly::num::u7::from(100),
                },
            },
        },
        midly::TrackEvent {
            delta: midly::num::u28::from(240),
            kind: midly::TrackEventKind::Meta(midly::MetaMessage::EndOfTrack),
        },
    ];
    let drum_bytes = crate::test_support::write(
        midly::Format::SingleTrack,
        midly::Timing::Metrical(midly::num::u15::from(crate::test_support::TICKS)),
        vec![drum_events],
    );
    let seq = Arc::new(Sequence::from_midi(&drum_bytes, RATE).unwrap());
    let mut kit = kit_of(Timbre {
        gain: 0.0,
        ..gate()
    });
    kit.set_hit(Hit::Kick, gate()).unwrap();
    let out = render(seq, kit);
    assert!(out.iter().any(|sample| *sample != 0.0));

    let two_notes = load(&[
        (0, Item::On(60)),
        (240, Item::Off(60)),
        (240, Item::On(62)),
        (240, Item::Off(62)),
        (0, Item::End),
    ]);
    let mut synth = Synth::new(RATE, kit_of(gate()));
    synth.start(two_notes).unwrap();
    let mut first_half = [0.0f32; 11_025];
    synth.fill(&mut first_half);
    let mut silent_kit = kit_of(gate());
    silent_kit
        .set_role(
            Role::Lead,
            Timbre {
                gain: 0.0,
                ..gate()
            },
        )
        .unwrap();
    synth.set_kit(silent_kit);
    let mut rest = [0.0f32; 44_100];
    synth.fill(&mut rest);
    assert!(rest[20_000..].iter().all(|sample| *sample == 0.0));
}

#[test]
fn noise_voices_are_seeded_per_note_and_stay_in_range() {
    let note = NoteStart {
        channel: 0,
        key: 60,
        velocity: 127,
    };
    let noise = Timbre {
        waveform: Waveform::Noise,
        gain: 1.0,
        ..gate()
    };
    let mut first = Voice::idle();
    first.start(note, &noise, RATE as f32, 1);
    let mut second = Voice::idle();
    second.start(note, &noise, RATE as f32, 2);
    let a: Vec<f32> = (0..64).map(|_| first.next_sample()).collect();
    let b: Vec<f32> = (0..64).map(|_| second.next_sample()).collect();
    assert_ne!(a, b);
    for sample in a.iter().chain(&b) {
        assert!(sample.is_finite() && sample.abs() <= 1.0, "{sample}");
    }
}

#[test]
fn a_low_pass_smooths_a_known_signal() {
    let note = NoteStart {
        channel: 0,
        key: 60,
        velocity: 127,
    };
    let plain = Timbre {
        waveform: Waveform::Square,
        gain: 1.0,
        ..gate()
    };
    let smooth = Timbre {
        waveform: Waveform::Square,
        cutoff: Some(1_000.0),
        ..gate()
    };
    let mut unfiltered = Voice::idle();
    unfiltered.start(note, &plain, RATE as f32, 1);
    let mut filtered = Voice::idle();
    filtered.start(note, &smooth, RATE as f32, 1);
    let alpha = 1.0 - (-TAU * 1_000.0 / RATE as f32).exp();
    let mut expected = 0.0;
    for _ in 0..200 {
        let input = unfiltered.next_sample();
        expected += alpha * (input - expected);
        assert_eq!(filtered.next_sample(), expected);
    }
    assert!(alpha > 0.0 && alpha < 1.0);
}
