//! Tests for score parsing and MIDI file generation.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use midly::num::{u4, u7, u15, u24};
use midly::{Format, MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

use super::parse::{ScoreEvent, parse_duration_ticks, parse_note, parse_score};
use super::write::compile_score_to_smf;
use super::{MidiError, run};

#[test]
fn test_parse_note_pitches() {
    assert_eq!(parse_note("C-1").unwrap(), 0);
    assert_eq!(parse_note("C#-1").unwrap(), 1);
    assert_eq!(parse_note("Db-1").unwrap(), 1);
    assert_eq!(parse_note("C4").unwrap(), 60);
    assert_eq!(parse_note("A4").unwrap(), 69);
    assert_eq!(parse_note("F#3").unwrap(), 54);
    assert_eq!(parse_note("Bb-1").unwrap(), 10);
    assert_eq!(parse_note("G9").unwrap(), 127);

    assert!(parse_note("Cb-1").is_err());
    assert!(parse_note("A9").is_err());
    assert!(parse_note("C10").is_err());
    assert!(parse_note("X4").is_err());
}

#[test]
fn test_parse_duration_ticks() {
    assert_eq!(parse_duration_ticks("1").unwrap(), 1920);
    assert_eq!(parse_duration_ticks("2").unwrap(), 960);
    assert_eq!(parse_duration_ticks("4").unwrap(), 480);
    assert_eq!(parse_duration_ticks("8").unwrap(), 240);
    assert_eq!(parse_duration_ticks("16").unwrap(), 120);
    assert_eq!(parse_duration_ticks("32").unwrap(), 60);

    assert_eq!(parse_duration_ticks("1.").unwrap(), 2880);
    assert_eq!(parse_duration_ticks("2.").unwrap(), 1440);
    assert_eq!(parse_duration_ticks("4.").unwrap(), 720);
    assert_eq!(parse_duration_ticks("8.").unwrap(), 360);
    assert_eq!(parse_duration_ticks("16.").unwrap(), 180);
    assert_eq!(parse_duration_ticks("32.").unwrap(), 90);

    assert!(parse_duration_ticks("3").is_err());
    assert!(parse_duration_ticks("4..").is_err());
}

#[test]
fn test_known_score_compiles_and_roundtrips() {
    let text = "# Test score\ntempo 120\nprogram 0\nC4:4 E4:8 G4:16\n";
    let path = Path::new("test.txt");
    let score = parse_score(text, path).unwrap();

    assert_eq!(score.tempo, 120);
    assert_eq!(score.program, 0);
    assert_eq!(score.events.len(), 3);

    let smf = compile_score_to_smf(&score);
    assert_eq!(smf.header.format, Format::SingleTrack);
    assert_eq!(smf.header.timing, Timing::Metrical(u15::from(480)));

    let mut bytes = Vec::new();
    smf.write(&mut bytes).unwrap();
    let parsed = Smf::parse(&bytes).unwrap();

    assert_eq!(parsed.tracks.len(), 1);
    let events = &parsed.tracks[0];
    assert_eq!(
        events[0].kind,
        TrackEventKind::Meta(MetaMessage::Tempo(u24::from(500_000)))
    );
    assert_eq!(
        events[1].kind,
        TrackEventKind::Midi {
            channel: u4::from(0),
            message: MidiMessage::ProgramChange {
                program: u7::from(0)
            }
        }
    );
    assert_eq!(events[2].delta.as_int(), 0);
    assert_eq!(
        events[2].kind,
        TrackEventKind::Midi {
            channel: u4::from(0),
            message: MidiMessage::NoteOn {
                key: u7::from(60),
                vel: u7::from(96)
            }
        }
    );
    assert_eq!(events[3].delta.as_int(), 480);
    assert_eq!(
        events[3].kind,
        TrackEventKind::Midi {
            channel: u4::from(0),
            message: MidiMessage::NoteOff {
                key: u7::from(60),
                vel: u7::from(0)
            }
        }
    );
}

#[test]
fn test_chords_produce_simultaneous_note_ons() {
    let text = "tempo 100\nprogram 1\nC4+E4+G4:2\n";
    let score = parse_score(text, Path::new("chord.txt")).unwrap();
    let smf = compile_score_to_smf(&score);
    let track = &smf.tracks[0];

    assert_eq!(track[2].delta.as_int(), 0);
    assert_eq!(track[3].delta.as_int(), 0);
    assert_eq!(track[4].delta.as_int(), 0);

    assert_eq!(track[5].delta.as_int(), 960);
    assert_eq!(track[6].delta.as_int(), 0);
    assert_eq!(track[7].delta.as_int(), 0);
}

#[test]
fn test_rests_advance_time() {
    let text = "tempo 120\nprogram 0\nC4:4 R:4 E4:4\n";
    let score = parse_score(text, Path::new("rest.txt")).unwrap();
    let smf = compile_score_to_smf(&score);
    let track = &smf.tracks[0];

    assert_eq!(track[3].delta.as_int(), 480);
    assert_eq!(track[4].delta.as_int(), 480);
    assert_eq!(
        track[4].kind,
        TrackEventKind::Midi {
            channel: u4::from(0),
            message: MidiMessage::NoteOn {
                key: u7::from(64),
                vel: u7::from(96)
            }
        }
    );
}

#[test]
fn test_dotted_lengths() {
    let text = "tempo 120\nprogram 0\nC4:4. D4:8.\n";
    let score = parse_score(text, Path::new("dotted.txt")).unwrap();
    assert_eq!(
        score.events[0],
        ScoreEvent::Note {
            pitch: 60,
            duration_ticks: 720,
            velocity: 96
        }
    );
    assert_eq!(
        score.events[1],
        ScoreEvent::Note {
            pitch: 62,
            duration_ticks: 360,
            velocity: 96
        }
    );
}

#[test]
fn test_syntax_errors_report_file_line_token() {
    let path = PathBuf::from("scores/bad.txt");
    let text = "tempo 120\nprogram 0\nBADTOKEN:4\n";
    let err = parse_score(text, &path).unwrap_err();

    match err {
        MidiError::Syntax {
            path: err_path,
            line,
            token,
            ..
        } => {
            assert_eq!(err_path, path);
            assert_eq!(line, 3);
            assert_eq!(token, "BADTOKEN:4");
        }
        _ => panic!("expected syntax error"),
    }
}

fn note_ons(track: &[midly::TrackEvent<'_>]) -> Vec<(u8, u8, u8)> {
    track
        .iter()
        .filter_map(|event| match event.kind {
            TrackEventKind::Midi {
                channel,
                message: MidiMessage::NoteOn { key, vel },
            } => Some((channel.as_int(), key.as_int(), vel.as_int())),
            _ => None,
        })
        .collect()
}

#[test]
fn test_existing_scores_compile_to_committed_bytes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let audio_dir = root.join("assets").join("audio");
    let mut compared = 0;
    for folder in fs::read_dir(audio_dir).unwrap() {
        let folder = folder.unwrap().path();
        let scores_dir = folder.join("scores");
        if !scores_dir.is_dir() {
            continue;
        }
        for score_file in fs::read_dir(scores_dir).unwrap() {
            let score_path = score_file.unwrap().path();
            if score_path.extension().and_then(|ext| ext.to_str()) != Some("txt") {
                continue;
            }
            let text = fs::read_to_string(&score_path).unwrap();
            let score = parse_score(&text, &score_path).unwrap();
            let mut actual = Vec::new();
            compile_score_to_smf(&score).write(&mut actual).unwrap();
            let midi_path = folder
                .join(score_path.file_stem().unwrap())
                .with_extension("mid");
            let expected = fs::read(&midi_path).unwrap();
            assert_eq!(actual, expected, "score changed: {}", score_path.display());
            compared += 1;
        }
    }
    assert!(compared >= 22, "only {compared} scores compared");
}

#[test]
fn test_parts_velocity_and_crescendo_produce_expected_events() {
    let text = "tempo 120\n\
                part melody 0 2\n\
                velocity 72\n\
                C4:4@80 D4:4\n\
                p\n\
                crescendo f 4\n\
                E4:4 F4:4 G4:4 A4:4\n\
                part bass 32 1\n\
                pp\n\
                C2:1\n";
    let score = parse_score(text, Path::new("parts.txt")).unwrap();
    assert_eq!(score.parts.len(), 2);
    let smf = compile_score_to_smf(&score);
    assert_eq!(smf.header.format, Format::Parallel);
    assert_eq!(smf.tracks.len(), 3);
    assert_eq!(smf.tracks[0].len(), 2);
    assert_eq!(
        smf.tracks[1][0].kind,
        TrackEventKind::Midi {
            channel: u4::from(2),
            message: MidiMessage::ProgramChange {
                program: u7::from(0)
            }
        }
    );
    assert_eq!(
        smf.tracks[2][0].kind,
        TrackEventKind::Midi {
            channel: u4::from(1),
            message: MidiMessage::ProgramChange {
                program: u7::from(32)
            }
        }
    );
    assert_eq!(
        note_ons(&smf.tracks[1]),
        vec![
            (2, 60, 80),
            (2, 62, 72),
            (2, 64, 32),
            (2, 65, 53),
            (2, 67, 74),
            (2, 69, 96),
        ]
    );
    assert_eq!(note_ons(&smf.tracks[2]), vec![(1, 36, 16)]);
}

#[test]
fn test_dynamics_marks_and_diminuendo() {
    let text = "tempo 120\nprogram 0\npp\nC4:16\np\nC4:16\nmp\nC4:16\nmf\nC4:16\nf\nC4:16\nff\nC4:16\ndiminuendo pp 2\nD4:4 E4:4\n";
    let score = parse_score(text, Path::new("dynamics.txt")).unwrap();
    let velocities: Vec<u8> = score
        .events
        .iter()
        .map(|event| match event {
            ScoreEvent::Note { velocity, .. } => *velocity,
            _ => panic!("expected notes"),
        })
        .collect();
    assert_eq!(velocities, vec![16, 32, 48, 64, 96, 127, 127, 16]);
}

#[test]
fn test_new_syntax_errors_report_line_and_token() {
    let cases = [
        ("program 0\nC4:4\n", 2, "C4:4"),
        ("tempo 120\nprogram 128\nC4:4\n", 2, "128"),
        ("tempo 120\npart a 0 0\nprogram 1\n", 3, "program"),
        ("tempo 120\npart a 128 0\n", 2, "128"),
        ("tempo 120\npart a 0 16\n", 2, "16"),
        ("tempo 120\npart a 0 1\npart b 2 1\n", 3, "1"),
        ("tempo 120\nprogram 0\nC4:4@128\n", 3, "C4:4@128"),
        ("tempo 120\nprogram 0\nvelocity 0\n", 3, "0"),
        (
            "tempo 120\nprogram 0\npp\ndiminuendo pp 2\nC4:4 D4:4\n",
            4,
            "pp",
        ),
        (
            "tempo 120\nprogram 0\ncrescendo ff 3\nC4:4 D4:4\n",
            3,
            "crescendo",
        ),
    ];
    for (text, expected_line, expected_token) in cases {
        let err = parse_score(text, Path::new("err.txt")).unwrap_err();
        match err {
            MidiError::Syntax { line, token, .. } => {
                assert_eq!(line, expected_line, "for input:\n{text}");
                assert_eq!(token, expected_token, "for input:\n{text}");
            }
            other => panic!("expected syntax error, got {other:?}"),
        }
    }
}

#[test]
fn test_shared_score_folders_compile_when_present() {
    let root = temp_test_dir("shared");
    let audio_dir = root.join("assets").join("audio");
    for folder in ["classic", "music", "win"] {
        let scores_dir = audio_dir.join(folder).join("scores");
        fs::create_dir_all(&scores_dir).unwrap();
        fs::write(
            scores_dir.join(format!("{folder}.txt")),
            "tempo 120\nprogram 0\nC4:4\n",
        )
        .unwrap();
    }
    run(&root, "classic").unwrap();
    for folder in ["classic", "music", "win"] {
        assert!(
            audio_dir
                .join(folder)
                .join(format!("{folder}.mid"))
                .is_file()
        );
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn test_shared_folder_without_scores_dir_is_skipped() {
    let root = temp_test_dir("shared_no_scores");
    let audio_dir = root.join("assets").join("audio");
    let scores_dir = audio_dir.join("classic").join("scores");
    fs::create_dir_all(&scores_dir).unwrap();
    fs::write(scores_dir.join("pick.txt"), "tempo 120\nprogram 0\nC4:4\n").unwrap();
    fs::create_dir_all(audio_dir.join("win")).unwrap();
    run(&root, "classic").unwrap();
    assert!(audio_dir.join("classic").join("pick.mid").is_file());
    fs::remove_dir_all(&root).unwrap();
}

fn temp_test_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("oxysol_midi_{prefix}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn test_full_pipeline_in_temp_dir() {
    let root = temp_test_dir("pipeline");
    let style_dir = root.join("assets").join("audio").join("classic");
    let scores_dir = style_dir.join("scores");
    fs::create_dir_all(&scores_dir).unwrap();

    let score_file = scores_dir.join("pick.txt");
    fs::write(&score_file, "tempo 140\nprogram 10\nC4:8 G4:8\n").unwrap();

    run(&root, "classic").unwrap();

    let out_file = style_dir.join("pick.mid");
    assert!(out_file.is_file());
    let bytes = fs::read(&out_file).unwrap();
    let parsed = Smf::parse(&bytes).unwrap();
    assert_eq!(parsed.tracks.len(), 1);

    let err = run(&root, "nonexistent").unwrap_err();
    assert!(matches!(err, MidiError::MissingStyleDir { .. }));

    let empty_style = root.join("assets").join("audio").join("empty_style");
    fs::create_dir_all(empty_style.join("scores")).unwrap();
    let empty_err = run(&root, "empty_style").unwrap_err();
    assert!(matches!(empty_err, MidiError::EmptyScoresDir { .. }));

    fs::remove_dir_all(&root).unwrap();
}
