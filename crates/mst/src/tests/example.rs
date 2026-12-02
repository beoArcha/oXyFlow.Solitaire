use midly::Smf;
use oxysol_music::{EventKind, Hit, Role, Sequence};

use super::{EXAMPLE_SHEET, MidiNote, collect_track_notes};
use crate::{compile, parse};

#[test]
fn example_sheet_exact_notes_intro_ties_triplets_dotted_repeat_hairpin_fireworks() {
    let sheet = parse(EXAMPLE_SHEET).unwrap();
    let bytes = compile(&sheet);
    let smf = Smf::parse(&bytes).unwrap();

    let lead_notes = collect_track_notes(&smf.tracks[1]);
    assert_eq!(
        lead_notes[0],
        MidiNote {
            start_tick: 3840,
            end_tick: 3840 + 480,
            channel: 0,
            key: 79,
            velocity: 96,
        }
    );
    assert_eq!(
        lead_notes[3],
        MidiNote {
            start_tick: 3840 + 960,
            end_tick: 3840 + 960 + 720,
            channel: 0,
            key: 84,
            velocity: 96,
        }
    );
    assert_eq!(
        lead_notes[4],
        MidiNote {
            start_tick: 3840 + 1680,
            end_tick: 3840 + 1680 + 480,
            channel: 0,
            key: 81,
            velocity: 96,
        }
    );
    assert_eq!(
        lead_notes[14],
        MidiNote {
            start_tick: 7680 + 1920,
            end_tick: 7680 + 1920 + 320,
            channel: 0,
            key: 84,
            velocity: 96,
        }
    );
    assert_eq!(
        lead_notes[15],
        MidiNote {
            start_tick: 7680 + 1920 + 320,
            end_tick: 7680 + 1920 + 480,
            channel: 0,
            key: 83,
            velocity: 96,
        }
    );

    let drum_notes = collect_track_notes(&smf.tracks[4]);
    let intro_snares: Vec<&MidiNote> = drum_notes
        .iter()
        .filter(|n| n.start_tick < 3360 && n.key == Hit::Snare.gm_key())
        .collect();
    assert_eq!(intro_snares.len(), 40);
    assert_eq!(intro_snares[0].channel, 9);
    assert_eq!(intro_snares[0].velocity, 32);
    assert_eq!(intro_snares[0].end_tick - intro_snares[0].start_tick, 120);
    assert_eq!(intro_snares[16].end_tick - intro_snares[16].start_tick, 60);
    assert_eq!(intro_snares[16].velocity, 68);
    assert_eq!(intro_snares[39].velocity, 94);
    assert!(
        intro_snares
            .windows(2)
            .all(|w| w[0].velocity <= w[1].velocity)
    );

    let intro_end: Vec<&MidiNote> = drum_notes.iter().filter(|n| n.start_tick == 3360).collect();
    assert_eq!(intro_end.len(), 2);
    assert_eq!(intro_end[0].velocity, 96);

    let main1_bar1_drums: Vec<u32> = drum_notes
        .iter()
        .filter(|n| (3840..5760).contains(&n.start_tick))
        .map(|n| n.start_tick - 3840)
        .collect();
    let main1_bar2_drums: Vec<u32> = drum_notes
        .iter()
        .filter(|n| (5760..7680).contains(&n.start_tick))
        .map(|n| n.start_tick - 5760)
        .collect();
    assert_eq!(main1_bar1_drums, main1_bar2_drums);
    assert!(!main1_bar1_drums.is_empty());

    let firework_notes = collect_track_notes(&smf.tracks[5]);
    assert_eq!(
        firework_notes,
        vec![
            MidiNote {
                start_tick: 3840,
                end_tick: 3840 + 480,
                channel: 9,
                key: Hit::Burst.gm_key(),
                velocity: 96,
            },
            MidiNote {
                start_tick: 3840 + 1920 + 960,
                end_tick: 3840 + 3840,
                channel: 9,
                key: Hit::Rocket.gm_key(),
                velocity: 96,
            },
            MidiNote {
                start_tick: 7680,
                end_tick: 7680 + 480,
                channel: 9,
                key: Hit::Burst.gm_key(),
                velocity: 96,
            },
            MidiNote {
                start_tick: 7680 + 960,
                end_tick: 7680 + 960 + 480,
                channel: 9,
                key: Hit::Burst.gm_key(),
                velocity: 96,
            },
            MidiNote {
                start_tick: 7680 + 1920 + 960,
                end_tick: 7680 + 3840,
                channel: 9,
                key: Hit::Rocket.gm_key(),
                velocity: 96,
            },
        ]
    );
}

#[test]
fn example_sheet_reads_back_with_oxysol_music_at_13_91_seconds() {
    let sheet = parse(EXAMPLE_SHEET).unwrap();
    let bytes = compile(&sheet);
    let sample_rate = 44_100;
    let sequence = Sequence::from_midi(&bytes, sample_rate).unwrap();
    let seconds = sequence.length() as f64 / f64::from(sample_rate);
    assert!((seconds - 13.913).abs() < 0.01, "got {seconds}");

    let mut roles_seen = std::collections::BTreeSet::new();
    for ev in sequence.events() {
        if let EventKind::NoteOn {
            channel,
            key,
            program,
            ..
        } = ev.kind
        {
            if channel == 9 {
                let hit = Hit::from_gm_key(key).expect("known drum/firework key");
                roles_seen.insert(hit.role());
            } else {
                let role = Role::from_gm_program(program).expect("known GM program");
                roles_seen.insert(role);
            }
        }
    }
    assert_eq!(
        roles_seen.into_iter().collect::<Vec<_>>(),
        vec![
            Role::Lead,
            Role::Keys,
            Role::Bass,
            Role::Drums,
            Role::Fireworks
        ]
    );
}
