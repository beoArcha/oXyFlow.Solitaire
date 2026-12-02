use midly::num::{u4, u7, u15, u28};
use midly::{Format, MidiMessage, Timing, TrackEvent, TrackEventKind};

use super::*;
use crate::role::Role;
use crate::test_support::{Item, RATE, TICKS, smf_bytes, track, write};
use crate::timbre::{Kit, Timbre, Waveform};

const LEAD_PROGRAM: u8 = 73;
const ANSWER_PROGRAM: u8 = 71;

fn smooth_sine(gain: f32) -> Timbre {
    Timbre {
        waveform: Waveform::Sine,
        cutoff: None,
        attack: 0.005,
        decay: 0.0,
        sustain: 1.0,
        release: 0.5,
        gain,
        ..Timbre::default()
    }
}

fn load(events: &[(u32, Item)]) -> Arc<Sequence> {
    let mut with_program = vec![(0, Item::Program(LEAD_PROGRAM))];
    with_program.extend_from_slice(events);
    Arc::new(Sequence::from_midi(&smf_bytes(&with_program), RATE).unwrap())
}

fn note_on_program(delta: u32, key: u8, program: u8) -> Vec<TrackEvent<'static>> {
    track(&[(delta, Item::Program(program)), (0, Item::On(key))])
}

fn note_off(delta: u32, key: u8) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::from(delta),
        kind: TrackEventKind::Midi {
            channel: u4::from(0),
            message: MidiMessage::NoteOff {
                key: u7::from(key),
                vel: u7::from(0),
            },
        },
    }
}

fn max_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

fn goertzel_power(samples: &[f32], bin: usize) -> f64 {
    let n = samples.len() as f64;
    let omega = std::f64::consts::TAU * (bin as f64) / n;
    let coeff = 2.0 * omega.cos();
    let mut q1 = 0.0f64;
    let mut q2 = 0.0f64;
    for (index, &sample) in samples.iter().enumerate() {
        let window = 0.5 * (1.0 - (std::f64::consts::TAU * index as f64 / (n - 1.0)).cos());
        let q0 = coeff * q1 - q2 + f64::from(sample) * window;
        q2 = q1;
        q1 = q0;
    }
    q1 * q1 + q2 * q2 - coeff * q1 * q2
}

fn estimate_frequency(samples: &[f32], sample_rate: f32) -> f32 {
    let mut crossings = 0usize;
    let mut first = None;
    let mut last = 0usize;
    for index in 1..samples.len() {
        if samples[index - 1] < 0.0 && samples[index] >= 0.0 {
            if first.is_none() {
                first = Some(index);
            }
            last = index;
            crossings += 1;
        }
    }
    let Some(start) = first else {
        return 0.0;
    };
    if crossings <= 1 {
        return 0.0;
    }
    let periods = (crossings - 1) as f32;
    periods * sample_rate / (last - start) as f32
}

#[test]
fn default_voice_limit_is_32() {
    assert_eq!(DEFAULT_VOICE_LIMIT, 32);
    let chord: Vec<(u32, Item)> = (0..32u8)
        .map(|offset| (0, Item::On(40 + offset)))
        .chain([(480, Item::End)])
        .collect();
    let mut synth = Synth::new(RATE, Kit::uniform(smooth_sine(0.2)));
    synth.start(load(&chord)).unwrap();
    let mut block = [0.0f32; 64];
    synth.fill(&mut block);
    assert_eq!(synth.active_voices(), 32);
}

#[test]
fn stealing_prefers_quietest_released_voice_then_oldest() {
    let mut kit = Kit::uniform(smooth_sine(0.9));
    kit.set_role(Role::Answer, smooth_sine(0.2)).unwrap();
    let mut events = Vec::new();
    events.extend(note_on_program(0, 60, LEAD_PROGRAM));
    events.extend(note_on_program(10, 62, ANSWER_PROGRAM));
    events.push(note_off(10, 60));
    events.push(note_off(10, 62));
    events.extend(note_on_program(20, 64, LEAD_PROGRAM));
    events.push(TrackEvent {
        delta: u28::from(480),
        kind: midly::TrackEventKind::Meta(midly::MetaMessage::EndOfTrack),
    });
    let bytes = write(
        Format::SingleTrack,
        Timing::Metrical(u15::from(TICKS)),
        vec![events],
    );
    let seq = Arc::new(Sequence::from_midi(&bytes, RATE).unwrap());
    let mut synth = Synth::with_voice_limit(RATE, 2, kit.clone());
    synth.start(seq).unwrap();
    let mut block = [0.0f32; 5_000];
    synth.fill(&mut block);
    let active_orders: Vec<u64> = synth.voices.iter().map(Voice::order).collect();
    assert_eq!(active_orders, vec![1, 3]);

    let held_vs_released = load(&[
        (0, Item::On(60)),
        (10, Item::On(62)),
        (10, Item::Off(62)),
        (20, Item::On(64)),
        (480, Item::End),
    ]);
    let mut synth2 = Synth::with_voice_limit(RATE, 2, kit.clone());
    synth2.start(held_vs_released).unwrap();
    synth2.fill(&mut block);
    let orders2: Vec<u64> = synth2.voices.iter().map(Voice::order).collect();
    assert_eq!(orders2, vec![1, 3]);

    let all_held = load(&[
        (0, Item::On(60)),
        (10, Item::On(62)),
        (20, Item::On(64)),
        (480, Item::End),
    ]);
    let mut synth3 = Synth::with_voice_limit(RATE, 2, kit);
    synth3.start(all_held).unwrap();
    synth3.fill(&mut block);
    let orders3: Vec<u64> = synth3.voices.iter().map(Voice::order).collect();
    assert_eq!(orders3, vec![3, 2]);
}

#[test]
fn stealing_and_cutting_step_is_at_most_0_03() {
    let kit = Kit::uniform(smooth_sine(0.7));
    let steal_seq = load(&[
        (0, Item::On(57)),
        (0, Item::On(60)),
        (120, Item::On(64)),
        (480, Item::End),
    ]);
    let mut synth = Synth::with_voice_limit(RATE, 2, kit.clone());
    synth.start(steal_seq).unwrap();
    let mut out = vec![0.0f32; 16_000];
    synth.fill(&mut out);
    assert!(
        max_step(&out) <= 0.03,
        "voice steal step was {}",
        max_step(&out)
    );

    let mut many: Vec<(u32, Item)> = (0..32u8).map(|i| (0, Item::On(45 + i))).collect();
    many.push((5, Item::On(48)));
    for i in 1..20u8 {
        many.push((0, Item::On(48 + i)));
    }
    many.push((480, Item::End));
    let mut synth_many = Synth::new(RATE, Kit::uniform(smooth_sine(0.25)));
    synth_many.start(load(&many)).unwrap();
    let mut block = [0.0f32; 512];
    synth_many.fill(&mut block);
    assert!(
        max_step(&block) <= 0.03,
        "many-steal block step was {}",
        max_step(&block)
    );

    let mut cut_synth = Synth::new(RATE, kit);
    cut_synth
        .start(load(&[
            (0, Item::On(57)),
            (0, Item::On(60)),
            (960, Item::End),
        ]))
        .unwrap();
    let mut before = [0.0f32; 2_000];
    cut_synth.fill(&mut before);
    cut_synth
        .start(load(&[(0, Item::On(64)), (960, Item::End)]))
        .unwrap();
    let mut after = [0.0f32; 2_000];
    cut_synth.fill(&mut after);
    let restart_step = (after[0] - before[before.len() - 1])
        .abs()
        .max(max_step(&after));
    assert!(restart_step <= 0.03, "start cut step was {restart_step}");

    cut_synth.stop();
    let mut stopped = [0.0f32; 512];
    cut_synth.fill(&mut stopped);
    let stop_step = (stopped[0] - after[after.len() - 1])
        .abs()
        .max(max_step(&stopped));
    assert!(stop_step <= 0.03, "stop cut step was {stop_step}");
    assert!(cut_synth.is_finished());
}

#[test]
fn polyblep_saw_c6_non_harmonic_energy_at_most_minus_28_db() {
    let saw = Timbre {
        waveform: Waveform::Saw,
        cutoff: None,
        attack: 0.0,
        decay: 0.0,
        sustain: 1.0,
        release: 0.0,
        gain: 1.0,
        ..Timbre::default()
    };
    let mut voice = Voice::idle();
    let note = NoteStart {
        channel: 0,
        key: 84,
        velocity: 127,
    };
    voice.start(note, &saw, RATE as f32, 1);
    let n = 4096usize;
    let samples: Vec<f32> = (0..n).map(|_| voice.next_sample()).collect();
    let f0 = 440.0f64 * ((84.0f64 - 69.0) / 12.0).exp2();
    let bin_hz = f64::from(RATE) / n as f64;
    let mut harmonic = 0.0f64;
    let mut non_harmonic = 0.0f64;
    for bin in 3..=(n / 2) {
        let power = goertzel_power(&samples, bin);
        let freq = bin as f64 * bin_hz;
        let nearest = (freq / f0).round().max(1.0);
        let dist_bins = (freq - nearest * f0).abs() / bin_hz;
        if dist_bins <= 3.0 {
            harmonic += power;
        } else {
            non_harmonic += power;
        }
    }
    let ratio_db = 10.0 * (non_harmonic / harmonic).log10();
    assert!(
        ratio_db <= -28.0,
        "saw C6 non-harmonic energy was {ratio_db:.2} dB (expected <= -28.0 dB)"
    );
}

#[test]
fn the_widest_sweep_of_the_highest_note_stays_in_range() {
    for waveform in [Waveform::Sine, Waveform::Saw, Waveform::Triangle] {
        let timbre = Timbre {
            waveform,
            attack: 0.0,
            sustain: 1.0,
            gain: 1.0,
            sweep: crate::timbre::MAX_SWEEP_SEMITONES,
            sweep_time: 0.5,
            ..Timbre::default()
        };
        let note = NoteStart {
            channel: 0,
            key: 127,
            velocity: 127,
        };
        let mut voice = Voice::idle();
        voice.start(note, &timbre, RATE as f32, 1);
        let peak = (0..RATE)
            .map(|_| voice.next_sample().abs())
            .fold(0.0, f32::max);
        assert!(peak <= 1.1, "{waveform:?}: {peak}");
    }
}

#[test]
fn sweep_start_end_and_direction() {
    let down_timbre = Timbre {
        waveform: Waveform::Sine,
        attack: 0.0,
        decay: 0.0,
        sustain: 1.0,
        release: 0.0,
        gain: 1.0,
        sweep: 12.0,
        sweep_time: 0.05,
        ..Timbre::default()
    };
    let up_timbre = Timbre {
        sweep: -12.0,
        ..down_timbre
    };
    let note = NoteStart {
        channel: 0,
        key: 69,
        velocity: 127,
    };
    let mut down = Voice::idle();
    down.start(note, &down_timbre, RATE as f32, 1);
    let down_samples: Vec<f32> = (0..10_000).map(|_| down.next_sample()).collect();
    let down_early = estimate_frequency(&down_samples[..500], RATE as f32);
    let down_late = estimate_frequency(&down_samples[3_000..], RATE as f32);
    assert!(down_early > 700.0, "down sweep early freq {down_early}");
    assert!(
        (down_late - 440.0).abs() < 5.0,
        "down sweep late freq {down_late}"
    );
    assert!(down_early > down_late);

    let mut up = Voice::idle();
    up.start(note, &up_timbre, RATE as f32, 1);
    let up_samples: Vec<f32> = (0..10_000).map(|_| up.next_sample()).collect();
    let up_early = estimate_frequency(&up_samples[..600], RATE as f32);
    let up_late = estimate_frequency(&up_samples[3_000..], RATE as f32);
    assert!(up_early < 300.0, "up sweep early freq {up_early}");
    assert!(
        (up_late - 440.0).abs() < 5.0,
        "up sweep late freq {up_late}"
    );
    assert!(up_early < up_late);
}
