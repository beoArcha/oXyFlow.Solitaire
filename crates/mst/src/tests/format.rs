use super::EXAMPLE_SHEET;
use crate::{Problem, ProblemKind, compile, format, parse};

const FREE_CUE_SHEET: &str = "\
mst 1
title \"Blip\"
kind effect
tags interface notice
tempo 120
parts blip
blip E5:16 G5:8
";

#[test]
fn example_and_free_cue_stay_identical_after_format() {
    assert_eq!(format(EXAMPLE_SHEET).unwrap(), EXAMPLE_SHEET);
    assert_eq!(format(FREE_CUE_SHEET).unwrap(), FREE_CUE_SHEET);
}

#[test]
fn messy_crlf_reordered_headers_and_comments_format_to_expected() {
    let messy = concat!(
        "  # File banner\r\n",
        "mst   1\r\n",
        "order   intro   main_1   main_2   outro\r\n",
        "  # Tempo comment\r\n",
        "tempo   138\r\n",
        "parts   lead   keys   bass   drums   fireworks\r\n",
        "time   4/4\r\n",
        "tags   drums\r\n",
        "kind   win\r\n",
        "description \"A test sheet that checks the parser and its rules.\"\r\n",
        "  # Title comment\r\n",
        "title \"Full Table\"\r\n",
        "\r\n",
        "# Two short solo lines, one bar each: a snare roll that grows into the tune.\r\n",
        "section   intro\r\n",
        "drums |p < s:16*16|s:32*24 f k+c:4|\r\n",
        "\r\n",
        "section main_1\r\n",
        "lead   | f  G5:4 E5:8 G5:8 C6:4. A5:8~ | A5:8 G5:8 F5:8 E5:8 D5:2 |\r\n",
        "keys | mf C4+E4+G4:4 R:4 C4+E4+G4:4 R:4 | F4+A4+C5:4 R:4 G4+B4+D5:4 R:4 |\r\n",
        "# Bass enters here\r\n",
        "bass | mf C3:4 G2:4 C3:4 E3:4 | F2:4 A2:4 G2:4 B2:4 |\r\n",
        "drums | mf k+h:8 h:8 s+h:8 h:8 k+h:8 h:8 s+h:8 h:8 | % |\r\n",
        "fireworks | b:4 R:2. | R:2 r:2 |\r\n",
        "section main_2\r\n",
        "lead | f A5:4 F5:8 A5:8 C6:4. B5:8 | C6:4t B5:8t A5:4t B5:8t C6:2 |\r\n",
        "keys | mf F4+A4+C5:4 R:4 F4+A4+C5:4 R:4 | G4+B4+D5:4 R:4 C4+E4+G4:2 |\r\n",
        "bass | mf F2:4 C3:4 F2:4 A2:4 | G2:4 B2:4 C3:2 |\r\n",
        "drums | mf k+h:8 h:8 s+h:8 h:8 k+h:8 h:8 s+h:8 h:8 | k+h:8 h:8 s+h:8 s:8 k+c:4 R:4 |\r\n",
        "fireworks | b:4 R:4 b:4 R:4 | R:2 r:2 |\r\n",
        "# The solo line again, fading out.\r\n",
        "section outro\r\n",
        "drums | f > s:32*16 s:16*8 | p s:8 s:8 s:4 pp k:2 |\r\n",
        "   # End of sheet   "
    );

    let expected = "\
# File banner
mst 1
# Title comment
title \"Full Table\"
description \"A test sheet that checks the parser and its rules.\"
kind win
tags drums
# Tempo comment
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
# Bass enters here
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
# End of sheet
";

    let formatted = format(messy).unwrap();
    assert_eq!(formatted, expected);
    assert_eq!(format(&formatted).unwrap(), expected);
    assert_eq!(
        compile(&parse(messy).unwrap()),
        compile(&parse(&formatted).unwrap())
    );
}

#[test]
fn long_lines_wrap_at_bar_boundary_and_oversized_single_bar_stays_on_own_line() {
    let input = "\
mst 1
title \"Long\"
kind effect
tags board
tempo 120
time 4/4
parts lead fireworks
order a

section a
lead | C5:4 D5:4 E5:4 F5:4 | G5:4 A5:4 B5:4 C6:4 | D6:4 C6:4 B5:4 A5:4 | G5:4 F5:4 E5:4 D5:4 | C5:1 | R:1 |
fireworks | b:1 | C4:1 |
";
    let invalid = input.replace(
        "fireworks | b:1 | C4:1 |",
        "fireworks | R:1 | R:1 | R:1 | R:1 | R:1 | R:1 |",
    );
    let formatted = format(&invalid).unwrap();
    let expected = "\
mst 1
title \"Long\"
kind effect
tags board
tempo 120
time 4/4
parts lead fireworks
order a

section a
lead      | C5:4 D5:4 E5:4 F5:4 | G5:4 A5:4 B5:4 C6:4 | D6:4 C6:4 B5:4 A5:4 | G5:4 F5:4 E5:4 D5:4 |
lead      | C5:1 | R:1 |
fireworks | R:1 | R:1 | R:1 | R:1 | R:1 | R:1 |
";
    assert_eq!(formatted, expected);
    assert!(formatted.lines().all(|line| line.chars().count() <= 100));

    let single_bar = "C4:16 D4:16 E4:16 F4:16 G4:16 A4:16 B4:16 C5:16 D5:16 E5:16 F5:16 G5:16 A5:16 B5:16 C6:16 D6:16";
    let huge_bar_sheet = format!(
        "mst 1\ntitle \"Huge\"\nkind effect\ntags board\ntempo 120\ntime 4/4\nparts lead\norder a\n\nsection a\nlead | {single_bar} | C4:1 |\n"
    );
    let huge_formatted = format(&huge_bar_sheet).unwrap();
    let lines: Vec<&str> = huge_formatted.lines().collect();
    assert_eq!(lines[10], format!("lead | {single_bar} |"));
    assert!(lines[10].chars().count() > 100);
    assert_eq!(lines[11], "lead | C4:1 |");
}

#[test]
fn format_preserves_item_spellings_and_returns_errors_without_rewriting() {
    let spelled = "\
mst 1
title \"Spellings\"
kind effect
tags board
tempo 120
time 4/4
parts lead
order a

section a
lead | Bb4:8@90 A#4:8 C5:16*8 C5:4 | % |
";
    assert_eq!(format(spelled).unwrap(), spelled);

    let bad = "mst 2\ntitle \"Bad\"\n";
    let fmt_errs = format(bad).unwrap_err();
    let parse_errs = parse(bad).unwrap_err();
    assert_eq!(fmt_errs, parse_errs);
    assert!(fmt_errs.contains(&Problem::new(
        1,
        5,
        ProblemKind::UnsupportedVersion {
            found: "2".to_owned(),
        }
    )));
}
