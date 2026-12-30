use super::EXAMPLE_SHEET;
use crate::{Problem, ProblemKind, check, parse};

fn check_text(text: &str) -> Vec<Problem> {
    let sheet = parse(text).expect("test sheet must parse");
    check(&sheet)
}

#[test]
fn missing_genre_message_lists_every_music_genre() {
    let genres: Vec<String> = crate::rules::tags::genre_tags()
        .map(|genre| format!("`{genre}`"))
        .collect();
    assert_eq!(
        ProblemKind::MissingGenreTag.to_string(),
        format!(
            "`in-game` music sheet requires one genre tag ({})",
            genres.join(", ")
        )
    );
}

#[test]
fn tags_rules_cover_all_kinds_and_exact_positions() {
    let valid_cases = [
        "mst 1\ntitle \"M1\"\ndescription \"A test sheet that checks the parser and its rules.\"\nkind music\ntags in-game pop\ntempo 120\ntime 4/4\nparts lead keys bass drums\norder intro chorus verse chorus verse chorus outro\nsection intro\nlead | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\nsection chorus\nlead | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\nkeys | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\nbass | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\ndrums | k:1 | k:1 | k:1 | k:1 | k:1 | k:1 | k:1 | k:1 |\nsection verse\nlead | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\nkeys | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\nbass | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\ndrums | k:1 | k:1 | k:1 | k:1 | k:1 | k:1 | k:1 | k:1 |\nsection outro\nlead | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 | C4:1 |\n",
        "mst 1\ntitle \"E1\"\nkind effect\ntags board\ntempo 120\nparts blip\nblip C4:4\n",
        "mst 1\ntitle \"E2\"\nkind effect\ntags interface notice\ntempo 120\nparts blip\nblip C4:4\n",
    ];
    for text in valid_cases {
        assert_eq!(check_text(text), Vec::new());
    }

    let bad_effect = "mst 1\ntitle \"E\"\nkind effect\ntags board interface move notice bogus board\ntempo 120\nparts blip\nblip C4:4\n";
    assert_eq!(
        check_text(bad_effect),
        vec![
            Problem::new(
                4,
                12,
                ProblemKind::ConflictingPrimaryTags {
                    kind: "effect",
                    group: "`board` and `interface`",
                }
            ),
            Problem::new(4, 27, ProblemKind::ConflictingEffectTags),
            Problem::new(
                4,
                34,
                ProblemKind::UnknownTag {
                    tag: "bogus".to_owned(),
                }
            ),
            Problem::new(
                4,
                40,
                ProblemKind::DuplicateTag {
                    tag: "board".to_owned(),
                }
            ),
        ]
    );

    let b8 = ["C4:1"; 8].join(" | ");
    let bad_music_tags = format!(
        "mst 1\ntitle \"M\"\ndescription \"A test sheet that checks the parser and its rules.\"\nkind music\ntags main-menu calm drums\ntempo 120\ntime 4/4\nparts lead\norder intro chorus verse chorus verse chorus outro\nsection intro\nlead | {b8} |\nsection chorus\nlead | {b8} |\nsection verse\nlead | {b8} |\nsection outro\nlead | {b8} |\n"
    );
    let errs = check_text(&bad_music_tags);
    assert!(errs.contains(&Problem::new(
        5,
        21,
        ProblemKind::TagNotAllowedForKind {
            tag: "drums".to_owned(),
            kind: "music",
        }
    )));
}

/// The example sheet as a trumpet piece: the brass plays the solo of its first and last section.
pub(super) fn trumpet_sheet() -> String {
    EXAMPLE_SHEET
        .replace("tags drums", "tags trumpets")
        .replace(
            "parts lead keys bass drums fireworks",
            "parts lead brass keys bass drums fireworks",
        )
        .replace(
            "section intro\ndrums     | p < s:16*16 | s:32*24 f k+c:4 |",
            "section intro\nbrass     | C4:1 | C4:1 |",
        )
        .replace(
            "section outro\ndrums     | f > s:32*16 s:16*8 | p s:8 s:8 s:4 pp k:2 |",
            "section outro\nbrass     | C4:1 | C4:1 |",
        )
}

#[test]
fn win_trumpets_solo_and_fireworks_rules_pass_and_fail_at_exact_positions() {
    assert_eq!(check_text(&trumpet_sheet()), Vec::new());

    let bad_win = "\
mst 1
title \"Bad Win\"
description \"A test sheet that checks the parser and its rules.\"
kind win
tags drums
tempo 138
time 4/4
parts lead keys bass drums fireworks
order intro main_2 main_1 outro

section intro
drums     | R:1 | R:1 |
fireworks | b:1 | b:1 |

section main_1
lead      | C4:1 | C4:1 |
keys      | C4:1 | C4:1 |
bass      | C4:1 | C4:1 |
fireworks | b:1 | b:1 |

section main_2
lead      | C4:1 | C4:1 |
keys      | C4:1 | C4:1 |
bass      | C4:1 | C4:1 |
drums     | k:1 | k:1 |
fireworks | R:1 | R:1 |

section outro
lead      | C4:1 | C4:1 |
";
    assert_eq!(
        check_text(bad_win),
        vec![
            Problem::new(
                9,
                13,
                ProblemKind::InvalidOrderForKind {
                    kind: "win",
                    expected: "intro main_1 main_2 outro".to_owned(),
                }
            ),
            Problem::new(
                11,
                9,
                ProblemKind::MissingWinSolo {
                    section: "intro".to_owned(),
                    role: "drums",
                }
            ),
            Problem::new(
                13,
                1,
                ProblemKind::UnexpectedPartInWinSolo {
                    section: "intro".to_owned(),
                    part: "fireworks".to_owned(),
                    expected_role: "drums",
                }
            ),
            Problem::new(
                15,
                9,
                ProblemKind::TooFewPartsInBar {
                    section: "main_1".to_owned(),
                    bar: 1,
                    count: 3,
                    min: 4,
                }
            ),
            Problem::new(
                15,
                9,
                ProblemKind::TooFewPartsInBar {
                    section: "main_1".to_owned(),
                    bar: 2,
                    count: 3,
                    min: 4,
                }
            ),
            Problem::new(
                21,
                9,
                ProblemKind::MissingWinFireworks {
                    section: "main_2".to_owned(),
                }
            ),
            Problem::new(
                28,
                9,
                ProblemKind::MissingWinSolo {
                    section: "outro".to_owned(),
                    role: "drums",
                }
            ),
            Problem::new(
                29,
                1,
                ProblemKind::UnexpectedPartInWinSolo {
                    section: "outro".to_owned(),
                    part: "lead".to_owned(),
                    expected_role: "drums",
                }
            ),
        ]
    );
}

#[test]
fn sheet_with_multiple_broken_rules_reports_all_sorted_by_position() {
    let text = "\
mst 1
title \"Multi\"
description \"A test sheet that checks the parser and its rules.\"
kind music
tags in-game unknown
tempo 300
time 4/4
parts lead keys bass drums
order intro main

section intro
lead | C0:1 |

section main
lead | C4:1 |

section unused
lead | C4:1 |
";
    let problems = check_text(text);
    let positions: Vec<(usize, usize)> = problems.iter().map(|p| (p.line, p.column)).collect();
    let mut sorted = positions.clone();
    sorted.sort_unstable();
    assert_eq!(positions, sorted);
    assert_eq!(
        problems,
        vec![
            Problem::new(5, 1, ProblemKind::MissingGenreTag),
            Problem::new(
                5,
                14,
                ProblemKind::UnknownTag {
                    tag: "unknown".to_owned(),
                }
            ),
            Problem::new(
                6,
                1,
                ProblemKind::DurationOutOfRange {
                    kind: "music",
                    actual_ticks: 3840,
                    tempo: 300,
                    min_seconds: 60,
                    max_seconds: 120,
                }
            ),
            Problem::new(
                9,
                13,
                ProblemKind::InvalidOrderForKind {
                    kind: "music",
                    expected: "intro chorus verse chorus verse chorus outro".to_owned(),
                }
            ),
            Problem::new(
                12,
                8,
                ProblemKind::PitchOutOfPlayableRange {
                    note: "C0".to_owned(),
                }
            ),
            Problem::new(
                17,
                9,
                ProblemKind::UnusedSection {
                    name: "unused".to_owned(),
                }
            ),
        ]
    );
}
