use super::EXAMPLE_SHEET;
use crate::{Problem, ProblemKind, check, parse};

fn check_text(text: &str) -> Vec<Problem> {
    let sheet = parse(text).expect("test sheet must parse");
    check(&sheet)
}

#[test]
fn pitched_notes_enforce_c1_to_c7_inclusive_borders() {
    let ok = "\
mst 1
title \"Borders\"
kind effect
tags board
tempo 120
parts lead drums
lead C1:8 C7:8
drums k:8
";
    assert_eq!(check_text(ok), Vec::new());

    let bad = "\
mst 1
title \"Out\"
kind effect
tags board
tempo 120
parts lead drums
lead B0:16 Cb1:16 C#7:16 C4+C8:16
drums k:8
";
    assert_eq!(
        check_text(bad),
        vec![
            Problem::new(
                7,
                6,
                ProblemKind::PitchOutOfPlayableRange {
                    note: "B0".to_owned(),
                }
            ),
            Problem::new(
                7,
                12,
                ProblemKind::PitchOutOfPlayableRange {
                    note: "Cb1".to_owned(),
                }
            ),
            Problem::new(
                7,
                19,
                ProblemKind::PitchOutOfPlayableRange {
                    note: "C#7".to_owned(),
                }
            ),
            Problem::new(
                7,
                26,
                ProblemKind::PitchOutOfPlayableRange {
                    note: "C8".to_owned(),
                }
            ),
        ]
    );
}

#[test]
fn music_duration_borders_at_60_and_120_seconds() {
    let header = "\
mst 1
title \"Music\"
description \"A test sheet that checks the parser and its rules.\"
kind music
tags main-menu
tempo 120
time 4/4
parts lead keys bass drums
order intro chorus verse chorus verse chorus outro
";
    let make_bars = |count: usize, unit: &str| vec![unit; count].join(" | ");
    let make_music = |tempo: u16, intro: usize, mid: usize, outro: usize| {
        let ib = make_bars(intro, "C4:1");
        let mb = make_bars(mid, "C4:1");
        let md = make_bars(mid, "k:1");
        let ob = make_bars(outro, "C4:1");
        format!(
            "{}\nsection intro\nlead | {ib} |\n\nsection chorus\nlead | {mb} |\nkeys | {mb} |\nbass | {mb} |\ndrums | {md} |\n\nsection verse\nlead | {mb} |\nkeys | {mb} |\nbass | {mb} |\ndrums | {md} |\n\nsection outro\nlead | {ob} |\n",
            header.replace("tempo 120", &format!("tempo {tempo}"))
        )
    };

    assert_eq!(check_text(&make_music(120, 4, 4, 6)), Vec::new());
    assert_eq!(
        check_text(&make_music(120, 4, 4, 5)),
        vec![Problem::new(
            6,
            1,
            ProblemKind::DurationOutOfRange {
                kind: "music",
                actual_ticks: 55_680,
                tempo: 120,
                min_seconds: 60,
                max_seconds: 120,
            }
        )]
    );

    assert_eq!(check_text(&make_music(120, 8, 8, 12)), Vec::new());
    assert_eq!(
        check_text(&make_music(119, 8, 8, 12)),
        vec![Problem::new(
            6,
            1,
            ProblemKind::DurationOutOfRange {
                kind: "music",
                actual_ticks: 115_200,
                tempo: 119,
                min_seconds: 60,
                max_seconds: 120,
            }
        )]
    );
}

#[test]
fn win_and_effect_duration_exact_borders() {
    let make_win = |tempo: u16| EXAMPLE_SHEET.replace("tempo 138", &format!("tempo {tempo}"));
    assert_eq!(check_text(&make_win(240)), Vec::new());
    assert_eq!(check_text(&make_win(128)), Vec::new());
    assert_eq!(
        check_text(&make_win(241)),
        vec![Problem::new(
            6,
            1,
            ProblemKind::DurationOutOfRange {
                kind: "win",
                actual_ticks: 15_360,
                tempo: 241,
                min_seconds: 8,
                max_seconds: 15,
            }
        )]
    );
    assert_eq!(
        check_text(&make_win(127)),
        vec![Problem::new(
            6,
            1,
            ProblemKind::DurationOutOfRange {
                kind: "win",
                actual_ticks: 15_360,
                tempo: 127,
                min_seconds: 8,
                max_seconds: 15,
            }
        )]
    );

    let ok_effect =
        "mst 1\ntitle \"E\"\nkind effect\ntags board move\ntempo 120\nparts blip\nblip C4:2\n";
    assert_eq!(check_text(ok_effect), Vec::new());
    let bad_effect = ok_effect.replace("C4:2", "C4:2 C4:32");
    assert_eq!(
        check_text(&bad_effect),
        vec![Problem::new(
            5,
            1,
            ProblemKind::DurationOutOfRange {
                kind: "effect",
                actual_ticks: 1020,
                tempo: 120,
                min_seconds: 0,
                max_seconds: 1,
            }
        )]
    );
}
