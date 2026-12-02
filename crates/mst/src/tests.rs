//! Unit and integration tests for `oxysol-mst`.

mod body_problems;
mod description;
mod example;
mod format;
mod fuzz;
mod problems;
mod rules;
mod rules_borders;
mod rules_tags;

use midly::{Format, MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use oxysol_music::{EventKind, Hit, Role, Sequence};

use super::*;

pub(crate) const EXAMPLE_SHEET: &str = "\
mst 1
title \"Full Table\"
description \"A test sheet that checks the parser and its rules.\"
kind win
tags drums
tempo 138
time 4/4
parts lead keys bass drums fireworks
order intro main_1 main_2 outro

# Two short solo lines, one bar each: a snare roll that grows into the tune.
section intro
drums     | p < s:16*16 | s:32*24 f k+c:4 |

section main_1
lead      | f G5:4 E5:8 G5:8 C6:4. A5:8~ | A5:8 G5:8 F5:8 E5:8 D5:2 |
keys      | mf C4+E4+G4:4 R:4 C4+E4+G4:4 R:4 | F4+A4+C5:4 R:4 G4+B4+D5:4 R:4 |
bass      | mf C3:4 G2:4 C3:4 E3:4 | F2:4 A2:4 G2:4 B2:4 |
drums     | mf k+h:8 h:8 s+h:8 h:8 k+h:8 h:8 s+h:8 h:8 | % |
fireworks | b:4 R:2. | R:2 r:2 |

section main_2
lead      | f A5:4 F5:8 A5:8 C6:4. B5:8 | C6:4t B5:8t A5:4t B5:8t C6:2 |
keys      | mf F4+A4+C5:4 R:4 F4+A4+C5:4 R:4 | G4+B4+D5:4 R:4 C4+E4+G4:2 |
bass      | mf F2:4 C3:4 F2:4 A2:4 | G2:4 B2:4 C3:2 |
drums     | mf k+h:8 h:8 s+h:8 h:8 k+h:8 h:8 s+h:8 h:8 | k+h:8 h:8 s+h:8 s:8 k+c:4 R:4 |
fireworks | b:4 R:4 b:4 R:4 | R:2 r:2 |

# The solo line again, fading out.
section outro
drums     | f > s:32*16 s:16*8 | p s:8 s:8 s:4 pp k:2 |
";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct MidiNote {
    pub start_tick: u32,
    pub end_tick: u32,
    pub channel: u8,
    pub key: u8,
    pub velocity: u8,
}

pub(crate) fn collect_track_notes(track: &[midly::TrackEvent<'_>]) -> Vec<MidiNote> {
    let mut tick = 0u32;
    let mut active: Vec<(u8, u8, u32, u8)> = Vec::new();
    let mut notes = Vec::new();
    for event in track {
        tick += event.delta.as_int();
        if let TrackEventKind::Midi { channel, message } = event.kind {
            let ch = channel.as_int();
            match message {
                MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                    active.push((ch, key.as_int(), tick, vel.as_int()));
                }
                MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. } => {
                    if let Some(pos) = active
                        .iter()
                        .position(|&(c, k, _, _)| c == ch && k == key.as_int())
                    {
                        let (c, k, start, velocity) = active.remove(pos);
                        notes.push(MidiNote {
                            start_tick: start,
                            end_tick: tick,
                            channel: c,
                            key: k,
                            velocity,
                        });
                    }
                }
                _ => {}
            }
        }
    }
    notes
}

#[test]
fn example_sheet_compiles_with_expected_meta_events_and_determinism() {
    let sheet = parse(EXAMPLE_SHEET).expect("example sheet must parse");
    assert_eq!(sheet.total_ticks(), 15_360);
    let bytes_a = compile(&sheet);
    let bytes_b = compile(&sheet);
    assert_eq!(bytes_a, bytes_b);

    let smf = Smf::parse(&bytes_a).expect("compiled MIDI must parse");
    assert_eq!(smf.header.format, Format::Parallel);
    assert_eq!(smf.header.timing, Timing::Metrical(480.into()));
    assert_eq!(smf.tracks.len(), 6);

    let mut meta_tick = 0u32;
    let mut markers = Vec::new();
    let mut saw_title = false;
    let mut saw_tempo = false;
    let mut saw_time_sig = false;
    for ev in &smf.tracks[0] {
        meta_tick += ev.delta.as_int();
        if let TrackEventKind::Meta(meta) = ev.kind {
            match meta {
                MetaMessage::TrackName(name) => {
                    assert_eq!(name, b"Full Table");
                    saw_title = true;
                }
                MetaMessage::Tempo(us) => {
                    assert_eq!(us.as_int(), 60_000_000 / 138);
                    saw_tempo = true;
                }
                MetaMessage::TimeSignature(n, d_pow, _, _) => {
                    assert_eq!((n, d_pow), (4, 2));
                    saw_time_sig = true;
                }
                MetaMessage::Marker(name) => {
                    let text = std::str::from_utf8(name).unwrap().to_owned();
                    markers.push((meta_tick, text));
                }
                _ => {}
            }
        }
    }
    assert!(saw_title && saw_tempo && saw_time_sig);
    assert_eq!(
        markers,
        vec![
            (0, "intro".to_owned()),
            (3840, "main_1".to_owned()),
            (7680, "main_2".to_owned()),
            (11_520, "outro".to_owned()),
        ]
    );
}

#[test]
fn sequencer_reads_lead_2_and_fireworks_with_right_roles() {
    let text = "\
mst 1
title \"Duet\"
description \"A test sheet that checks the parser and its rules.\"
kind music
tags in-game jazz
tempo 120
time 4/4
parts lead lead_2 fireworks
order main

section main
lead      | C5:2 D5:2 |
lead_2    | E4:2 F4:2 |
fireworks | r:2 b:2 |
";
    let sheet = parse(text).unwrap();
    let bytes = compile(&sheet);
    let seq = Sequence::from_midi(&bytes, 44_100).unwrap();

    let mut lead_channels = std::collections::BTreeSet::new();
    let mut firework_hits = Vec::new();
    for ev in seq.events() {
        if let EventKind::NoteOn {
            channel,
            key,
            program,
            ..
        } = ev.kind
        {
            if channel == 9 {
                let hit = Hit::from_gm_key(key).unwrap();
                assert_eq!(hit.role(), Role::Fireworks);
                firework_hits.push(hit);
            } else {
                assert_eq!(Role::from_gm_program(program), Some(Role::Lead));
                lead_channels.insert(channel);
            }
        }
    }
    assert_eq!(lead_channels.len(), 2);
    assert_eq!(firework_hits, vec![Hit::Rocket, Hit::Burst]);
}

#[test]
fn free_cue_without_time_compiles_and_continues_repeated_part() {
    let text = "\
mst 1
title \"Blip\"
kind effect
tags interface notice
tempo 120
parts blip
blip E5:16
blip G5:8
";
    let sheet = parse(text).unwrap();
    assert_eq!(sheet.time, None);
    assert_eq!(sheet.total_ticks(), 120 + 240);
    let bytes = compile(&sheet);
    let smf = Smf::parse(&bytes).unwrap();
    assert_eq!(smf.tracks.len(), 2);
    let notes = collect_track_notes(&smf.tracks[1]);
    assert_eq!(
        notes,
        vec![
            MidiNote {
                start_tick: 0,
                end_tick: 120,
                channel: 0,
                key: 76,
                velocity: 96,
            },
            MidiNote {
                start_tick: 120,
                end_tick: 360,
                channel: 0,
                key: 79,
                velocity: 96,
            },
        ]
    );
    let seq = Sequence::from_midi(&bytes, 44_100).unwrap();
    assert_eq!(seq.events().len(), 4);
}

#[test]
fn tempo_boundaries_19_20_300_301() {
    let make = |tempo: u16| {
        format!(
            "mst 1\ntitle \"T\"\nkind effect\ntags board\ntempo {tempo}\nparts blip\nblip E5:4\n"
        )
    };
    assert!(matches!(
        parse(&make(19)).unwrap_err().as_slice(),
        [Problem {
            line: 5,
            column: 7,
            kind: ProblemKind::TempoOutOfRange { .. }
        }]
    ));
    assert!(parse(&make(20)).is_ok());
    assert!(parse(&make(300)).is_ok());
    assert!(matches!(
        parse(&make(301)).unwrap_err().as_slice(),
        [Problem {
            line: 5,
            column: 7,
            kind: ProblemKind::TempoOutOfRange { .. }
        }]
    ));
}
