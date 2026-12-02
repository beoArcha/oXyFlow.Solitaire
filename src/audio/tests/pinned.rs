#[path = "kits.rs"]
mod kits;

use kits::{assert_kit_matches_spec, expected_hits, expected_roles};
use midly::{MidiMessage, TrackEventKind};
use oxysol_audio::Style;
use oxysol_music::Role;
use oxysol_tui::SoundCue;

use crate::audio::assets;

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
    let embedded = assets::embedded();
    for style in ["default", "retro"] {
        let style_asset = embedded
            .styles
            .iter()
            .find(|s| s.id == style)
            .expect("embedded style exists");
        let parsed = Style::parse(style_asset.toml).expect("the shipped style parses");
        assert_kit_matches_spec(
            style,
            &parsed.kit,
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
