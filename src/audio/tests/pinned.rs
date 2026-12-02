use midly::{MidiMessage, TrackEventKind};
use oxysol_music::timbre::{Timbre, Waveform};
use oxysol_music::{Hit, Kit, Role};
use oxysol_tui::SoundCue;

use crate::audio::bank::Bank;
use crate::audio::test_support::RATE;

const CUE_VELOCITY: u8 = 96;

struct PinnedCue {
    cue: SoundCue,
    role: Role,
    midi: &'static [u8],
    notes: &'static [(u8, u32, u32)],
}

fn pinned_cues(style: &str) -> &'static [PinnedCue] {
    match style {
        "default" => DEFAULT_CUES,
        _ => RETRO_CUES,
    }
}

static DEFAULT_CUES: &[PinnedCue] = &[
    PinnedCue {
        cue: SoundCue::CardPick,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/default/card_pick.mid"),
        notes: &[(76, 0, 120), (79, 120, 240)],
    },
    PinnedCue {
        cue: SoundCue::CardPlace,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/default/card_place.mid"),
        notes: &[(79, 0, 120), (76, 120, 240)],
    },
    PinnedCue {
        cue: SoundCue::CardFlip,
        role: Role::Tick,
        midi: include_bytes!("../../../assets/audio/default/card_flip.mid"),
        notes: &[(84, 0, 120)],
    },
    PinnedCue {
        cue: SoundCue::StockDeal,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/default/stock_deal.mid"),
        notes: &[(72, 0, 120), (76, 120, 120), (79, 240, 120)],
    },
    PinnedCue {
        cue: SoundCue::Illegal,
        role: Role::Buzz,
        midi: include_bytes!("../../../assets/audio/default/illegal.mid"),
        notes: &[(51, 0, 120), (50, 120, 240)],
    },
    PinnedCue {
        cue: SoundCue::Undo,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/default/undo.mid"),
        notes: &[(79, 0, 120), (76, 120, 120), (74, 240, 120), (72, 360, 240)],
    },
    PinnedCue {
        cue: SoundCue::Hint,
        role: Role::Ping,
        midi: include_bytes!("../../../assets/audio/default/hint.mid"),
        notes: &[(88, 0, 120), (95, 120, 240)],
    },
    PinnedCue {
        cue: SoundCue::MenuMove,
        role: Role::Tick,
        midi: include_bytes!("../../../assets/audio/default/menu_move.mid"),
        notes: &[(72, 0, 120)],
    },
    PinnedCue {
        cue: SoundCue::MenuSelect,
        role: Role::Tick,
        midi: include_bytes!("../../../assets/audio/default/menu_select.mid"),
        notes: &[(79, 0, 120), (84, 120, 240)],
    },
];

static RETRO_CUES: &[PinnedCue] = &[
    PinnedCue {
        cue: SoundCue::CardPick,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/retro/card_pick.mid"),
        notes: &[(72, 0, 120), (76, 120, 120), (79, 240, 120)],
    },
    PinnedCue {
        cue: SoundCue::CardPlace,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/retro/card_place.mid"),
        notes: &[(79, 0, 120), (76, 120, 120), (72, 240, 120)],
    },
    PinnedCue {
        cue: SoundCue::CardFlip,
        role: Role::Tick,
        midi: include_bytes!("../../../assets/audio/retro/card_flip.mid"),
        notes: &[(81, 0, 60)],
    },
    PinnedCue {
        cue: SoundCue::StockDeal,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/retro/stock_deal.mid"),
        notes: &[
            (60, 0, 60),
            (64, 60, 60),
            (67, 120, 60),
            (72, 180, 60),
            (76, 240, 60),
            (79, 300, 60),
            (84, 360, 120),
        ],
    },
    PinnedCue {
        cue: SoundCue::Illegal,
        role: Role::Buzz,
        midi: include_bytes!("../../../assets/audio/retro/illegal.mid"),
        notes: &[(51, 0, 240), (48, 240, 240)],
    },
    PinnedCue {
        cue: SoundCue::Undo,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/retro/undo.mid"),
        notes: &[
            (83, 0, 60),
            (79, 60, 60),
            (76, 120, 60),
            (72, 180, 60),
            (67, 240, 60),
            (64, 300, 60),
            (60, 360, 120),
        ],
    },
    PinnedCue {
        cue: SoundCue::Hint,
        role: Role::Ping,
        midi: include_bytes!("../../../assets/audio/retro/hint.mid"),
        notes: &[(88, 0, 120), (88, 240, 240)],
    },
    PinnedCue {
        cue: SoundCue::MenuMove,
        role: Role::Tick,
        midi: include_bytes!("../../../assets/audio/retro/menu_move.mid"),
        notes: &[(78, 0, 60)],
    },
    PinnedCue {
        cue: SoundCue::MenuSelect,
        role: Role::Blip,
        midi: include_bytes!("../../../assets/audio/retro/menu_select.mid"),
        notes: &[(74, 0, 120), (79, 120, 120)],
    },
];

#[test]
fn pinned_cue_notes_and_timbres_match_spec() {
    for style in ["default", "retro"] {
        let bank = Bank::load(style, RATE).expect("the shipped style loads");
        assert_kit_matches_spec(
            style,
            bank.kit(),
            expected_roles(style),
            expected_hits(style),
        );
        for pinned in pinned_cues(style) {
            assert_eq!(
                note_events(pinned.midi),
                expected_events(pinned),
                "style {style}, cue {:?}",
                pinned.cue
            );
        }
    }
}

fn note_events(bytes: &[u8]) -> Vec<(u8, u8, u8, u32, u32)> {
    let smf = midly::Smf::parse(bytes).expect("a pinned cue is a valid MIDI file");
    let mut events = Vec::new();
    for track in &smf.tracks {
        let mut tick = 0u32;
        let mut program = 0u8;
        let mut open: Vec<(u8, u8, u32, u8, u8)> = Vec::new();
        for event in track {
            tick += event.delta.as_int();
            let TrackEventKind::Midi { channel, message } = event.kind else {
                continue;
            };
            let channel = channel.as_int();
            match message {
                MidiMessage::ProgramChange { program: change } => program = change.as_int(),
                MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                    open.push((channel, key.as_int(), tick, program, vel.as_int()));
                }
                MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                    let key = key.as_int();
                    let position = open
                        .iter()
                        .position(|(open_channel, open_key, _, _, _)| {
                            *open_channel == channel && *open_key == key
                        })
                        .expect("every pinned note ends");
                    let (_, _, start, program, velocity) = open.remove(position);
                    events.push((program, key, velocity, start, tick - start));
                }
                _ => {}
            }
        }
    }
    events.sort_by_key(|(_, _, _, start, _)| *start);
    events
}

fn expected_events(pinned: &PinnedCue) -> Vec<(u8, u8, u8, u32, u32)> {
    let program = pinned.role.gm_program().expect("a cue role is pitched");
    pinned
        .notes
        .iter()
        .map(|&(key, start, length)| (program, key, CUE_VELOCITY, start, length))
        .collect()
}

const fn timbre(
    waveform: Waveform,
    cutoff: Option<f32>,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    gain: f32,
) -> Timbre {
    Timbre {
        waveform,
        cutoff,
        attack,
        decay,
        sustain,
        release,
        gain,
        sweep: 0.0,
        sweep_time: 0.0,
    }
}

fn expected_roles(style: &str) -> &'static [(Role, Timbre)] {
    match style {
        "default" => &DEFAULT_ROLES,
        _ => &RETRO_ROLES,
    }
}

fn expected_hits(style: &str) -> &'static [(Hit, Timbre)] {
    match style {
        "default" => &DEFAULT_HITS,
        _ => &RETRO_HITS,
    }
}

static DEFAULT_ROLES: [(Role, Timbre); 12] = [
    (
        Role::Lead,
        timbre(Waveform::Triangle, None, 0.012, 0.15, 0.7, 0.12, 0.34),
    ),
    (
        Role::Answer,
        timbre(Waveform::Sine, None, 0.02, 0.15, 0.7, 0.15, 0.28),
    ),
    (
        Role::Brass,
        timbre(Waveform::Saw, Some(2600.0), 0.02, 0.08, 0.75, 0.10, 0.30),
    ),
    (
        Role::Keys,
        timbre(Waveform::Triangle, None, 0.004, 0.35, 0.25, 0.12, 0.20),
    ),
    (
        Role::Pad,
        timbre(Waveform::Triangle, Some(1200.0), 0.15, 0.3, 0.7, 0.5, 0.16),
    ),
    (
        Role::Bass,
        timbre(Waveform::Triangle, None, 0.006, 0.12, 0.65, 0.06, 0.46),
    ),
    (
        Role::Pluck,
        timbre(Waveform::Triangle, None, 0.002, 0.20, 0.0, 0.10, 0.30),
    ),
    (
        Role::Bell,
        timbre(Waveform::Sine, None, 0.001, 0.60, 0.0, 0.30, 0.26),
    ),
    (
        Role::Tick,
        timbre(Waveform::Triangle, None, 0.008, 0.18, 0.15, 0.12, 0.28),
    ),
    (
        Role::Blip,
        timbre(Waveform::Sine, None, 0.005, 0.15, 0.1, 0.15, 0.30),
    ),
    (
        Role::Buzz,
        timbre(Waveform::Triangle, None, 0.010, 0.20, 0.1, 0.15, 0.25),
    ),
    (
        Role::Ping,
        timbre(Waveform::Sine, None, 0.005, 0.15, 0.1, 0.15, 0.30),
    ),
];

static DEFAULT_HITS: [(Hit, Timbre); 7] = [
    (
        Hit::Kick,
        timbre(Waveform::Sine, None, 0.001, 0.14, 0.0, 0.04, 0.70),
    ),
    (
        Hit::Snare,
        timbre(Waveform::Noise, Some(5000.0), 0.001, 0.11, 0.0, 0.04, 0.30),
    ),
    (
        Hit::Tom,
        timbre(Waveform::Sine, None, 0.001, 0.22, 0.0, 0.05, 0.50),
    ),
    (
        Hit::Hat,
        timbre(
            Waveform::Noise,
            Some(12000.0),
            0.001,
            0.035,
            0.0,
            0.02,
            0.10,
        ),
    ),
    (
        Hit::Cymbal,
        timbre(Waveform::Noise, Some(9000.0), 0.001, 0.80, 0.0, 0.30, 0.16),
    ),
    (
        Hit::Rocket,
        timbre(Waveform::Sine, None, 0.05, 0.4, 0.3, 0.15, 0.14),
    ),
    (
        Hit::Burst,
        timbre(Waveform::Noise, Some(1800.0), 0.002, 0.60, 0.0, 0.30, 0.34),
    ),
];

static RETRO_ROLES: [(Role, Timbre); 12] = [
    (
        Role::Lead,
        timbre(Waveform::Square, None, 0.004, 0.05, 0.6, 0.04, 0.17),
    ),
    (
        Role::Answer,
        timbre(Waveform::Square, None, 0.006, 0.05, 0.5, 0.05, 0.13),
    ),
    (
        Role::Brass,
        timbre(Waveform::Square, None, 0.004, 0.10, 0.7, 0.05, 0.17),
    ),
    (
        Role::Keys,
        timbre(Waveform::Square, None, 0.002, 0.10, 0.2, 0.04, 0.10),
    ),
    (
        Role::Pad,
        timbre(Waveform::Triangle, None, 0.03, 0.1, 0.7, 0.15, 0.15),
    ),
    (
        Role::Bass,
        timbre(Waveform::Triangle, None, 0.002, 0.05, 0.8, 0.03, 0.46),
    ),
    (
        Role::Pluck,
        timbre(Waveform::Square, None, 0.001, 0.08, 0.0, 0.04, 0.16),
    ),
    (
        Role::Bell,
        timbre(Waveform::Triangle, None, 0.001, 0.30, 0.0, 0.10, 0.28),
    ),
    (
        Role::Tick,
        timbre(Waveform::Square, None, 0.001, 0.02, 0.1, 0.01, 0.25),
    ),
    (
        Role::Blip,
        timbre(Waveform::Square, None, 0.002, 0.04, 0.5, 0.02, 0.30),
    ),
    (
        Role::Buzz,
        timbre(Waveform::Square, None, 0.003, 0.08, 0.6, 0.04, 0.32),
    ),
    (
        Role::Ping,
        timbre(Waveform::Triangle, None, 0.002, 0.06, 0.4, 0.05, 0.35),
    ),
];

static RETRO_HITS: [(Hit, Timbre); 7] = [
    (
        Hit::Kick,
        timbre(Waveform::Triangle, None, 0.001, 0.09, 0.0, 0.02, 0.70),
    ),
    (
        Hit::Snare,
        timbre(Waveform::Noise, None, 0.001, 0.08, 0.0, 0.02, 0.22),
    ),
    (
        Hit::Tom,
        timbre(Waveform::Triangle, None, 0.001, 0.14, 0.0, 0.03, 0.55),
    ),
    (
        Hit::Hat,
        timbre(Waveform::Noise, None, 0.001, 0.02, 0.0, 0.01, 0.09),
    ),
    (
        Hit::Cymbal,
        timbre(Waveform::Noise, None, 0.001, 0.45, 0.0, 0.10, 0.13),
    ),
    (
        Hit::Rocket,
        timbre(Waveform::Square, None, 0.02, 0.2, 0.4, 0.05, 0.07),
    ),
    (
        Hit::Burst,
        timbre(Waveform::Noise, Some(3000.0), 0.001, 0.35, 0.0, 0.10, 0.30),
    ),
];

fn assert_kit_matches_spec(
    style: &str,
    kit: &Kit,
    roles: &[(Role, Timbre)],
    hits: &[(Hit, Timbre)],
) {
    for &(role, expected) in roles {
        assert_eq!(
            kit.role(role),
            Some(expected),
            "style {style}, role {role:?}"
        );
    }
    for &(hit, expected) in hits {
        assert_eq!(kit.hit(hit), expected, "style {style}, hit {hit:?}");
    }
}
