use super::EXAMPLE_SHEET;
use super::rules_tags::trumpet_sheet;
use crate::{Problem, ProblemKind, check, parse};

fn check_text(text: &str) -> Vec<Problem> {
    let sheet = parse(text).expect("test sheet must parse");
    check(&sheet)
}

fn valid_music_sheet(
    order: &str,
    bars_per_section: usize,
    extra_sections: &str,
    tempo: u16,
) -> String {
    let bar = "C4:1";
    let bars = vec![bar; bars_per_section].join(" | ");
    let drum_bars = vec!["k:1"; bars_per_section].join(" | ");
    let fw_bars = vec!["b:1"; bars_per_section].join(" | ");
    format!(
        "mst 1\n\
         title \"Music\"\n\
         description \"A test sheet that checks the parser and its rules.\"\n\
         kind music\n\
         tags in-game jazz\n\
         tempo {tempo}\n\
         time 4/4\n\
         parts lead keys bass drums fireworks\n\
         order {order}\n\
         \n\
         section intro\n\
         lead | {bars} |\n\
         \n\
         section chorus\n\
         lead      | {bars} |\n\
         keys      | {bars} |\n\
         bass      | {bars} |\n\
         drums     | {drum_bars} |\n\
         fireworks | {fw_bars} |\n\
         \n\
         section verse\n\
         lead  | {bars} |\n\
         keys  | {bars} |\n\
         bass  | {bars} |\n\
         drums | {drum_bars} |\n\
         \n\
         section outro\n\
         lead | {bars} |\n\
         {extra_sections}"
    )
}

#[test]
fn example_sheet_passes_all_checker_rules() {
    assert_eq!(check_text(EXAMPLE_SHEET), Vec::new());
}

#[test]
fn unused_section_reports_exact_section_name_position() {
    let text = "\
mst 1
title \"Unused\"
kind effect
tags board
tempo 240
time 4/4
parts blip
order used

section used
blip | C4:4 R:2. |

section spare
blip | C4:1 |
";
    assert_eq!(
        check_text(text),
        vec![Problem::new(
            13,
            9,
            ProblemKind::UnusedSection {
                name: "spare".to_owned(),
            }
        )]
    );
}

#[test]
fn music_order_suffix_rule_and_held_notes_across_bars() {
    let extra = "\nsection chorus_2\nlead | C4:1 | C4:1 | C4:1 | C4:1 |\nkeys | C4:1 | C4:1 | C4:1 | C4:1 |\nbass | C4:1 | C4:1 | C4:1 | C4:1 |\ndrums | k:1 | k:1 | k:1 | k:1 |\n\nsection verse_2\nlead | C4:1 | C4:1 | C4:1 | C4:1 |\nkeys | C4:1 | C4:1 | C4:1 | C4:1 |\nbass | C4:1 | C4:1 | C4:1 | C4:1 |\ndrums | k:1 | k:1 | k:1 | k:1 |\n";
    let ok_music = valid_music_sheet(
        "intro chorus verse chorus_2 verse_2 chorus outro",
        4,
        extra,
        96,
    );
    assert_eq!(check_text(&ok_music), Vec::new());

    let bad_chorus_2 = ok_music.replace(
        "section chorus_2\nlead | C4:1 | C4:1 | C4:1 | C4:1 |\nkeys | C4:1 | C4:1 | C4:1 | C4:1 |",
        "section chorus_2\nlead | C4:1 | R:1 | C4:1 | C4:1 |\nkeys | C4:1 | C4:1 | C4:1 | C4:1 |",
    );
    assert_eq!(
        check_text(&bad_chorus_2),
        vec![Problem::new(
            30,
            9,
            ProblemKind::TooFewPartsInBar {
                section: "chorus_2".to_owned(),
                bar: 2,
                count: 3,
                min: 4,
            }
        )]
    );

    let bad_order = valid_music_sheet("intro verse chorus chorus verse chorus outro", 4, "", 96);
    assert_eq!(
        check_text(&bad_order),
        vec![Problem::new(
            9,
            13,
            ProblemKind::InvalidOrderForKind {
                kind: "music",
                expected: "intro chorus verse chorus verse chorus outro".to_owned(),
            }
        )]
    );

    let held_note_sheet = "\
mst 1
title \"Held\"
description \"A test sheet that checks the parser and its rules.\"
kind music
tags main-menu
tempo 96
time 4/4
parts lead lead_2 keys bass drums fireworks
order intro chorus verse chorus verse chorus outro

section intro
lead | C4:1 | C4:1 | C4:1 | C4:1 |

section chorus
lead      | C4:1~ | C4:2 R:2 | C4:1 | C4:1 |
keys      | C4:1 | C4:1 | C4:1 | C4:1 |
bass      | C4:1 | C4:1 | C4:1 | C4:1 |
drums     | k:1 | k:1 | k:1 | k:1 |
fireworks | b:1 | b:1 | b:1 | b:1 |

section verse
lead   | C4:1 | R:1 | C4:1 | C4:1 |
lead_2 | C4:1 | C4:1 | C4:1 | C4:1 |
keys   | C4:1 | C4:1 | C4:1 | C4:1 |
bass   | C4:1 | R:1 | C4:1 | C4:1 |
drums  | k:1 | k:1 | k:1 | k:1 |

section outro
lead | C4:1 | C4:1 | C4:1 | C4:1 |
";
    assert_eq!(
        check_text(held_note_sheet),
        vec![Problem::new(
            21,
            9,
            ProblemKind::TooFewPartsInBar {
                section: "verse".to_owned(),
                bar: 2,
                count: 3,
                min: 4,
            }
        )]
    );
}

#[test]
fn a_season_piece_allows_the_song_form_and_the_ordinary_form() {
    let of_genre = |genre: &str, order: &str| {
        let tags = format!("tags in-game {genre}");
        valid_music_sheet(order, 6, "", 96).replace("tags in-game jazz", &tags)
    };
    let song = "intro chorus verse chorus outro";
    let ordinary = "intro chorus verse chorus verse chorus outro";
    for genre in ["holiday", "carnival", "valentine"] {
        assert_eq!(check_text(&of_genre(genre, song)), Vec::new(), "{genre}");
        assert_eq!(
            check_text(&of_genre(genre, ordinary)),
            Vec::new(),
            "{genre}"
        );
    }

    let jazz_song = valid_music_sheet(song, 6, "", 96);
    assert_eq!(
        check_text(&jazz_song),
        vec![Problem::new(
            9,
            33,
            ProblemKind::InvalidOrderForKind {
                kind: "music",
                expected: ordinary.to_owned(),
            }
        )]
    );

    let wrong_five = of_genre("holiday", "intro chorus chorus verse outro");
    assert!(matches!(
        check_text(&wrong_five).as_slice(),
        [Problem { kind: ProblemKind::InvalidOrderForKind { expected, .. }, .. }]
            if expected.as_str() == song
    ));

    let wrong_seven = of_genre("holiday", "intro chorus verse chorus verse verse outro");
    assert!(matches!(
        check_text(&wrong_seven).as_slice(),
        [Problem { kind: ProblemKind::InvalidOrderForKind { expected, .. }, .. }]
            if expected.as_str() == ordinary
    ));
}

#[test]
fn a_main_menu_piece_has_one_genre_or_none() {
    let menu_piece = |order: &str, tags: &str| {
        valid_music_sheet(order, 6, "", 96).replace("tags in-game jazz", tags)
    };
    let song = "intro chorus verse chorus verse chorus outro";
    let carol = "intro chorus verse chorus outro";
    for (order, tags) in [
        (song, "tags main-menu"),
        (song, "tags main-menu calm"),
        (carol, "tags main-menu holiday"),
        (carol, "tags main-menu carnival"),
        (carol, "tags main-menu valentine"),
    ] {
        assert_eq!(check_text(&menu_piece(order, tags)), Vec::new(), "{tags}");
    }
    assert_eq!(
        check_text(&menu_piece(song, "tags main-menu calm jazz")),
        vec![Problem::new(5, 21, ProblemKind::ConflictingGenreTags)]
    );
}

#[test]
fn a_win_piece_may_be_one_of_a_season() {
    let tagged = |tags: &str| check_text(&EXAMPLE_SHEET.replace("tags drums", tags));
    assert_eq!(tagged("tags drums winter"), Vec::new());
    assert_eq!(tagged("tags drums confetti"), Vec::new());
    assert_eq!(tagged("tags drums sweetheart"), Vec::new());
    let trumpets = trumpet_sheet().replace("tags trumpets", "tags trumpets winter");
    assert_eq!(check_text(&trumpets), Vec::new());
    assert_eq!(
        tagged("tags winter"),
        vec![Problem::new(
            5,
            1,
            ProblemKind::MissingPrimaryTag {
                kind: "win",
                expected: "`drums`, `trumpets`",
            }
        )]
    );
    assert_eq!(
        tagged("tags drums trumpets winter"),
        vec![Problem::new(
            5,
            12,
            ProblemKind::ConflictingPrimaryTags {
                kind: "win",
                group: "`drums` and `trumpets`",
            }
        )]
    );

    let song = valid_music_sheet("intro chorus verse chorus verse chorus outro", 6, "", 96);
    assert_eq!(
        check_text(&song.replace("tags in-game jazz", "tags in-game jazz winter")),
        vec![Problem::new(
            5,
            19,
            ProblemKind::TagNotAllowedForKind {
                tag: "winter".to_owned(),
                kind: "music",
            }
        )]
    );
    let effect =
        "mst 1\ntitle \"Blip\"\nkind effect\ntags board winter\ntempo 120\nparts blip\nblip C4:4\n";
    assert_eq!(
        check_text(effect),
        vec![Problem::new(
            4,
            12,
            ProblemKind::TagNotAllowedForKind {
                tag: "winter".to_owned(),
                kind: "effect",
            }
        )]
    );
}
