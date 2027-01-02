use std::time::Duration;

use oxysol_music::Sequence;

use crate::check::workspace_root;
use crate::mst::{Command, MstError, parse_command};

use super::{build_timeline, format_json, format_table, timeline_for_id};

const SAMPLE_RATE: u32 = 44_100;

fn midi_length_ms(sheet: &oxysol_mst::Sheet) -> u64 {
    let bytes = oxysol_mst::compile(sheet);
    let seq = Sequence::from_midi(&bytes, SAMPLE_RATE).unwrap();
    let length = Duration::from_secs_f64(seq.length() as f64 / f64::from(SAMPLE_RATE));
    u64::try_from(length.as_millis()).unwrap()
}

#[test]
fn parses_timeline_cli_commands_and_rejects_bad_flags() {
    assert_eq!(
        parse_command(&["timeline".to_owned(), "paper_lanterns".to_owned()]),
        Some(Command::Timeline {
            id: "paper_lanterns".to_owned(),
            json: false,
        })
    );
    assert_eq!(
        parse_command(&[
            "timeline".to_owned(),
            "paper_lanterns".to_owned(),
            "--json".to_owned()
        ]),
        Some(Command::Timeline {
            id: "paper_lanterns".to_owned(),
            json: true,
        })
    );
    assert_eq!(
        parse_command(&[
            "timeline".to_owned(),
            "--json".to_owned(),
            "paper_lanterns".to_owned()
        ]),
        Some(Command::Timeline {
            id: "paper_lanterns".to_owned(),
            json: true,
        })
    );
    assert_eq!(parse_command(&["timeline".to_owned()]), None);
    assert_eq!(
        parse_command(&["timeline".to_owned(), "--json".to_owned()]),
        None
    );
    assert_eq!(
        parse_command(&[
            "timeline".to_owned(),
            "paper_lanterns".to_owned(),
            "--yaml".to_owned()
        ]),
        None
    );
}

#[test]
fn four_four_timeline_tracks_order_repeats_and_ends_at_piece_length() {
    let sheet_text = "\
mst 1
title \"Four Four Check\"
description \"A small fixture piece checking order, rests, and repeat bars.\"
kind music
tags in-game calm
tempo 120
time 4/4
parts lead bass
order a b a

section a
lead | C4:4 D4:4 E4:4 F4:4 | % |
bass | R:1 | G2:1 |

section b
lead | G4:1 |
bass | R:1 |
";
    let sheet = oxysol_mst::parse(sheet_text).unwrap();
    let timeline = build_timeline("four_four", &sheet).unwrap();

    assert_eq!(timeline.tempo, 120);
    assert_eq!(timeline.time.numerator, 4);
    assert_eq!(timeline.time.denominator, 4);
    assert_eq!(timeline.length_ms, 10_000);
    assert_eq!(timeline.bar_count, 5);
    assert_eq!(timeline.sections.len(), 3);

    assert_eq!(timeline.sections[0].name, "a");
    assert_eq!(timeline.sections[0].start_ms, 0);
    assert_eq!(timeline.sections[0].end_ms, 4_000);
    assert_eq!(timeline.sections[0].bars[0].bar, 1);
    assert_eq!(timeline.sections[0].bars[0].section_bar, 1);
    assert_eq!(timeline.sections[0].bars[0].start_ms, 0);
    assert_eq!(timeline.sections[0].bars[0].end_ms, 2_000);
    assert_eq!(timeline.sections[0].bars[0].beats, 4);
    assert_eq!(timeline.sections[0].bars[0].parts, vec!["lead"]);
    assert_eq!(timeline.sections[0].bars[1].bar, 2);
    assert_eq!(timeline.sections[0].bars[1].section_bar, 2);
    assert_eq!(timeline.sections[0].bars[1].start_ms, 2_000);
    assert_eq!(timeline.sections[0].bars[1].end_ms, 4_000);
    assert_eq!(timeline.sections[0].bars[1].parts, vec!["lead", "bass"]);

    assert_eq!(timeline.sections[1].name, "b");
    assert_eq!(timeline.sections[1].start_ms, 4_000);
    assert_eq!(timeline.sections[1].end_ms, 6_000);
    assert_eq!(timeline.sections[1].bars[0].bar, 3);
    assert_eq!(timeline.sections[1].bars[0].parts, vec!["lead"]);

    assert_eq!(timeline.sections[2].name, "a");
    assert_eq!(timeline.sections[2].start_ms, 6_000);
    assert_eq!(timeline.sections[2].end_ms, 10_000);
    assert_eq!(timeline.sections[2].bars[0].bar, 4);
    assert_eq!(timeline.sections[2].bars[1].bar, 5);
    assert_eq!(timeline.sections[2].bars[1].end_ms, timeline.length_ms);
    assert_eq!(timeline.length_ms, midi_length_ms(&sheet));
}

#[test]
fn six_eight_paper_lanterns_matches_literal_times_and_repeat_bars() {
    let root = workspace_root().unwrap();
    let timeline = timeline_for_id(&root, "paper_lanterns").unwrap();

    assert_eq!(timeline.id, "paper_lanterns");
    assert_eq!(timeline.tempo, 150);
    assert_eq!(timeline.time.numerator, 6);
    assert_eq!(timeline.time.denominator, 8);
    assert_eq!(timeline.bar_count, 12);
    assert_eq!(timeline.length_ms, 14_400);

    assert_eq!(timeline.sections[0].name, "intro");
    assert_eq!(timeline.sections[0].start_ms, 0);
    assert_eq!(timeline.sections[0].end_ms, 3_600);
    assert_eq!(timeline.sections[0].bars[0].beats, 6);
    assert_eq!(timeline.sections[0].bars[0].start_ms, 0);
    assert_eq!(timeline.sections[0].bars[0].end_ms, 1_200);
    assert_eq!(timeline.sections[0].bars[0].parts, vec!["brass"]);

    let main_1 = &timeline.sections[1];
    assert_eq!(main_1.name, "main_1");
    assert_eq!(main_1.start_ms, 3_600);
    assert_eq!(main_1.end_ms, 8_400);
    assert_eq!(main_1.bars[0].bar, 4);
    assert_eq!(
        main_1.bars[0].parts,
        vec!["lead", "pluck", "pad", "bass", "fireworks"]
    );
    assert_eq!(main_1.bars[2].bar, 6);
    assert_eq!(main_1.bars[2].start_ms, 6_000);
    assert_eq!(main_1.bars[2].end_ms, 7_200);
    assert_eq!(main_1.bars[2].parts, vec!["lead", "pluck", "pad", "bass"]);

    let outro = &timeline.sections[3];
    assert_eq!(outro.name, "outro");
    assert_eq!(outro.start_ms, 13_200);
    assert_eq!(outro.end_ms, 14_400);
    assert_eq!(outro.bars[0].bar, 12);
    assert_eq!(outro.bars[0].end_ms, 14_400);
    assert_eq!(outro.bars[0].parts, vec!["brass"]);

    let table = format_table(&timeline);
    assert!(table.contains("paper_lanterns: Paper Lanterns over Still Water"));
    assert!(table.contains("6/8"));
    let json = format_json(&timeline).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["length_ms"], 14_400);
}

#[test]
fn three_four_trumpets_one_matches_literal_times_and_beats() {
    let root = workspace_root().unwrap();
    let timeline = timeline_for_id(&root, "trumpets_1").unwrap();

    assert_eq!(timeline.id, "trumpets_1");
    assert_eq!(timeline.tempo, 92);
    assert_eq!(timeline.time.numerator, 3);
    assert_eq!(timeline.time.denominator, 4);
    assert_eq!(timeline.bar_count, 7);
    assert_eq!(timeline.length_ms, 13_696);

    assert_eq!(timeline.sections[0].name, "intro");
    assert_eq!(timeline.sections[0].start_ms, 0);
    assert_eq!(timeline.sections[0].end_ms, 3_913);
    assert_eq!(timeline.sections[0].bars[0].beats, 3);
    assert_eq!(timeline.sections[0].bars[0].start_ms, 0);
    assert_eq!(timeline.sections[0].bars[0].end_ms, 1_957);
    assert_eq!(timeline.sections[0].bars[0].parts, vec!["brass"]);

    let main_1 = &timeline.sections[1];
    assert_eq!(main_1.name, "main_1");
    assert_eq!(main_1.start_ms, 3_913);
    assert_eq!(main_1.bars[0].bar, 3);
    assert_eq!(
        main_1.bars[0].parts,
        vec!["brass", "keys", "pad", "bass", "drums", "fireworks"]
    );
    assert_eq!(main_1.bars[1].bar, 4);
    assert_eq!(
        main_1.bars[1].parts,
        vec![
            "brass",
            "answer",
            "keys",
            "pad",
            "bell",
            "bass",
            "drums",
            "fireworks"
        ]
    );
    let last_bar = timeline.sections[3].bars.last().unwrap();
    assert_eq!(last_bar.bar, 7);
    assert_eq!(last_bar.end_ms, 13_696);
}

#[test]
fn every_win_timeline_ends_at_the_built_piece_length() {
    let root = workspace_root().unwrap();
    let manifest_text = std::fs::read_to_string(root.join("assets/audio/manifest.toml")).unwrap();
    let manifest: toml::Value = toml::from_str(&manifest_text).unwrap();
    let sounds = manifest["sound"].as_array().unwrap();
    let mut win_count = 0usize;

    for sound in sounds {
        if sound["kind"].as_str() != Some("win") {
            continue;
        }
        win_count += 1;
        let id = sound["id"].as_str().unwrap();
        let file = sound["file"].as_str().unwrap();
        let sheet_path = root.join("assets/audio").join(file).with_extension("mst");
        let sheet_text = std::fs::read_to_string(sheet_path).unwrap();
        let sheet = oxysol_mst::parse(&sheet_text).unwrap();
        let timeline = timeline_for_id(&root, id).unwrap();
        let last_bar_end = timeline
            .sections
            .last()
            .and_then(|section| section.bars.last())
            .map(|bar| bar.end_ms)
            .unwrap();
        let built_ms = midi_length_ms(&sheet);

        assert_eq!(last_bar_end, timeline.length_ms, "{id}");
        assert!(
            last_bar_end.abs_diff(built_ms) <= 1,
            "{id}: timeline={last_bar_end} ms, built={built_ms} ms"
        );
    }

    assert!(
        win_count >= 12,
        "expected at least 12 wins, got {win_count}"
    );
}

#[test]
fn unknown_id_and_free_effect_sheet_return_clear_errors() {
    let root = workspace_root().unwrap();
    let unknown = timeline_for_id(&root, "no_such_piece");
    assert!(
        matches!(unknown, Err(MstError::UnknownPiece { ref id, .. }) if id == "no_such_piece"),
        "expected UnknownPiece, got {unknown:?}"
    );
    let free = timeline_for_id(&root, "card_pick");
    assert!(
        matches!(free, Err(MstError::NoTimeline { ref id }) if id == "card_pick"),
        "expected NoTimeline, got {free:?}"
    );
}
