use std::fs;
use std::path::Path;

use super::super::check;
use super::super::fmt::fmt_at;
use super::super::pipeline::{build_at, check_report};
use super::abc::parse_abc;
use super::match_score::{THEME_MATCH_MIN_SCORE, best_match};
use crate::test_support::TempDir;

pub(super) const BASE_HEAD: &str = "\
X:1
T:Little Fixture Tune
O:PL
S:Example Tunebook, 1899, p. 12, no. 4
Z:Own reading from the print (public domain)
M:4/4
L:1/8
K:C
";

/// Invented 12-note fixture melody used only by tests.
const SAMPLE_THEME_ABC: &str = "\
X:1
T:Little Fixture Tune
C:Fixture Author
S:Example Tunebook, 1899, p. 12, no. 4
Z:Own reading from the print (public domain)
M:4/4
L:1/8
K:C
C2 E2 G2 F2 | A2 G2 E2 D2 | G2 E2 D2 C2 |
";

fn write_file(root: &Path, rel: &str, contents: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, contents).unwrap();
}

fn music_sheet_with_lead(
    tempo: u16,
    lead_section_intro: &str,
    lead_section_chorus: &str,
) -> String {
    let chorus_bars = lead_section_chorus.split('|').count();
    let pad_bars = 6usize.saturating_sub(chorus_bars);
    let mut lead_chorus = lead_section_chorus.to_owned();
    for _ in 0..pad_bars {
        lead_chorus.push_str(" | R:1");
    }
    let raw = format!(
        "\
mst 1
title \"Fixture Song\"
description \"A made-up fixture piece for checking theme matching.\"
kind music
tags in-game calm
tempo {tempo}
time 4/4
parts lead answer keys bass drums
order intro chorus verse chorus verse chorus outro

section intro
lead   | {lead_section_intro} |

section chorus
lead   | {lead_chorus} |
answer | C5:1 | % | % | % | % | % |
keys   | C3:1 | % | % | % | % | % |
bass   | C2:1 | % | % | % | % | % |
drums  | k:1 | % | % | % | % | % |

section verse
lead   | R:1 | % | % | % | % | % |
answer | G4:1 | % | % | % | % | % |
keys   | C3:1 | % | % | % | % | % |
bass   | C2:1 | % | % | % | % | % |
drums  | s:1 | % | % | % | % | % |

section outro
lead   | C4:1 |
"
    );
    oxysol_mst::format(&raw).unwrap_or(raw)
}

fn sheet_with_parts(tempo: u16, lead_chorus: &str, answer_verse: &str) -> oxysol_mst::Sheet {
    let text = format!(
        "\
mst 1
title \"Fixture Parts\"
description \"A made-up fixture piece testing part and bar positions.\"
kind music
tags in-game calm
tempo {tempo}
time 4/4
parts lead answer keys bass drums
order intro chorus verse chorus verse chorus outro

section intro
lead   | C4:1 |

section chorus
lead   | {lead_chorus} |
keys   | C3:1 | % | % | % |
bass   | C2:1 | % | % | % |
drums  | k:1 | % | % | % |

section verse
lead   | C4:1 | % | % | % |
answer | {answer_verse} |
keys   | C3:1 | % | % | % |
bass   | C2:1 | % | % | % |
drums  | s:1 | % | % | % |

section outro
lead   | C4:1 |
"
    );
    oxysol_mst::parse(&text).unwrap()
}

fn borrowed_credit(id: &str, theme: &str) -> String {
    format!(
        "\
version = 1

[[piece]]
id = \"{id}\"
origin = \"folk-tune\"
work = \"Little Fixture Tune\"
country = \"PL\"
first_print = {{ year = 1899 }}
theme = \"{theme}\"
sources = [{{ use = \"melody\", title = \"Example\", url = \"https://example.org\" }}]
"
    )
}

#[test]
fn comparison_scores_show_clear_margin_across_all_cases() {
    let theme = parse_abc(SAMPLE_THEME_ABC).unwrap();
    let cases = [
        (
            "exact",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:4 E4:4 G4:4 F4:4 | A4:4 G4:4 E4:4 D4:4 | G4:4 E4:4 D4:4 C4:4",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "transposed key and octave + faster tempo",
            music_sheet_with_lead(
                168,
                "R:1",
                "R:1 | F5:8 A5:8 C6:8 Bb5:8 R:2 | D6:8 C6:8 A5:8 G5:8 R:2 | C6:8 A5:8 G5:8 F5:8 R:2",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "with repeated notes",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:8 C4:8 E4:4 G4:8 G4:8 F4:4 | A4:4 G4:4 E4:8 E4:8 D4:4 | G4:4 E4:4 D4:4 C4:4",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "with grace notes",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:8. C4:32 D4:32 E4:4 G4:8. G4:32 F#4:32 F4:4 | A4:8. A4:32 G#4:32 G4:4 E4:4 D4:4 | G4:4 E4:4 D4:4 C4:4",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "with changed rhythm",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:2 E4:8 G4:8 F4:4 | A4:4. G4:8 E4:4 D4:4 | G4:8 E4:4. D4:4 C4:4",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "one wrong middle note",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:4 E4:4 B4:4 F4:4 | A4:4 G4:4 E4:4 D4:4 | G4:4 E4:4 D4:4 C4:4",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "one wrong first note",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | D4:4 E4:4 G4:4 F4:4 | A4:4 G4:4 E4:4 D4:4 | G4:4 E4:4 D4:4 C4:4",
            ),
            true,
            ("chorus", 2, "lead"),
        ),
        (
            "another tune (contrasting leaps)",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:4 B4:4 D4:4 A4:4 | F4:4 C5:4 G4:4 B3:4 | D4:4 Bb4:4 F4:4 A4:4",
            ),
            false,
            ("chorus", 1, "lead"),
        ),
        (
            "another tune (ascending scale)",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C4:4 D4:4 E4:4 F4:4 | G4:4 A4:4 B4:4 C5:4 | D5:4 E5:4 F5:4 G5:4",
            ),
            false,
            ("chorus", 1, "lead"),
        ),
        (
            "another tune (descending arpeggio)",
            music_sheet_with_lead(
                120,
                "R:1",
                "R:1 | C5:4 G4:4 E4:4 C4:4 | B4:4 G4:4 D4:4 B3:4 | A4:4 E4:4 C4:4 A3:4",
            ),
            false,
            ("chorus", 1, "lead"),
        ),
    ];

    eprintln!("THEME_MATCH_MIN_SCORE = {THEME_MATCH_MIN_SCORE:.2}");
    for (label, raw, should_match, expected_place) in cases {
        let sheet = oxysol_mst::parse(&raw).unwrap();
        let found = best_match(&sheet, &theme.notes).unwrap();
        eprintln!(
            "  {label}: score = {:.3}, at section `{}`, bar {}, part `{}`",
            found.score, found.section, found.bar, found.part
        );
        if should_match {
            assert!(
                found.score >= THEME_MATCH_MIN_SCORE,
                "{label}: score {:.3} below limit {THEME_MATCH_MIN_SCORE:.2}",
                found.score
            );
            assert_eq!(
                (found.section.as_str(), found.bar, found.part.as_str()),
                expected_place,
                "{label}: unexpected match place"
            );
        } else {
            assert!(
                found.score < THEME_MATCH_MIN_SCORE,
                "{label}: score {:.3} unexpectedly met limit {THEME_MATCH_MIN_SCORE:.2}",
                found.score
            );
        }
    }
}

#[test]
fn comparison_finds_theme_in_another_part_and_bar() {
    let theme = parse_abc(SAMPLE_THEME_ABC).unwrap();
    let sheet = sheet_with_parts(
        120,
        "C4:1 | % | % | %",
        "R:1 | G4:4 B4:4 D5:4 C5:4 | E5:4 D5:4 B4:4 A4:4 | D5:4 B4:4 A4:4 G4:4",
    );

    let found = best_match(&sheet, &theme.notes).unwrap();

    assert!(found.score >= THEME_MATCH_MIN_SCORE, "{found:?}");
    assert_eq!(found.section, "verse");
    assert_eq!(found.bar, 2);
    assert_eq!(found.part, "answer");
}

#[test]
fn check_allows_missing_themes_folder_when_no_piece_names_a_theme() {
    let dir = TempDir::new("mst-no-themes-dir");
    let sheet = music_sheet_with_lead(120, "R:1", "C4:1 | % | % | %");
    write_file(dir.path(), "assets/audio/music/song_001.mst", &sheet);
    write_file(
        dir.path(),
        "assets/audio/credits.toml",
        "version = 1\n\n[[piece]]\nid = \"song_001\"\norigin = \"own\"\n",
    );
    fmt_at(dir.path(), false).unwrap();
    build_at(dir.path()).unwrap();

    let report = check_report(dir.path()).unwrap();

    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
}

#[test]
fn check_warns_without_failing_when_theme_is_not_found() {
    let dir = TempDir::new("mst-theme-warning");
    let sheet = music_sheet_with_lead(
        120,
        "R:1",
        "R:1 | C4:4 B4:4 D4:4 A4:4 | F4:4 C5:4 G4:4 B3:4 | D4:4 Bb4:4 F4:4 A4:4",
    );
    write_file(dir.path(), "assets/audio/music/song_001.mst", &sheet);
    write_file(
        dir.path(),
        "assets/audio/themes/fixture_tune.abc",
        SAMPLE_THEME_ABC,
    );
    write_file(
        dir.path(),
        "assets/audio/credits.toml",
        &borrowed_credit("song_001", "fixture_tune"),
    );
    fmt_at(dir.path(), false).unwrap();
    build_at(dir.path()).unwrap();

    let report = check_report(dir.path()).unwrap();

    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
    let warning = report.warnings[0].to_string();
    assert!(warning.contains("song_001"), "{warning}");
    assert!(warning.contains("fixture_tune"), "{warning}");
    assert!(warning.contains("section `"), "{warning}");
    assert!(warning.contains("bar "), "{warning}");
    assert!(warning.contains("part `"), "{warning}");
    assert!(check(dir.path()).is_ok());
}

#[test]
fn check_reports_missing_file_own_theme_and_orphan_file_as_errors() {
    let dir = TempDir::new("mst-theme-errors");
    let sheet_a = music_sheet_with_lead(
        120,
        "R:1",
        "C4:4 E4:4 G4:4 F4:4 | A4:4 G4:4 E4:4 D4:4 | G4:4 E4:4 D4:4 C4:4 | R:1",
    );
    let sheet_b = sheet_a.replace(
        "A made-up fixture piece for checking theme matching.",
        "A second made-up fixture piece for error checks.",
    );
    write_file(dir.path(), "assets/audio/music/own_001.mst", &sheet_a);
    write_file(dir.path(), "assets/audio/music/borrowed_001.mst", &sheet_b);
    write_file(
        dir.path(),
        "assets/audio/themes/unused_tune.abc",
        SAMPLE_THEME_ABC,
    );
    write_file(
        dir.path(),
        "assets/audio/credits.toml",
        "\
version = 1

[[piece]]
id = \"own_001\"
origin = \"own\"
theme = \"missing_tune\"

[[piece]]
id = \"borrowed_001\"
origin = \"folk-tune\"
work = \"Missing\"
country = \"PL\"
first_print = { year = 1899 }
theme = \"missing_tune\"
sources = [{ use = \"melody\", title = \"Example\", url = \"https://example.org\" }]
",
    );
    build_at(dir.path()).unwrap();

    let report = check_report(dir.path()).unwrap();
    let texts: Vec<String> = report.errors.iter().map(ToString::to_string).collect();

    assert!(
        texts
            .iter()
            .any(|t| t.contains("assets/audio/credits.toml:6:1:") && t.contains("origin = \"own\"")),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.contains("assets/audio/credits.toml:14:1:")
                && t.contains("assets/audio/themes/missing_tune.abc")),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.contains("assets/audio/themes/unused_tune.abc:1:1:")
                && t.contains("not named by any piece")),
        "{texts:?}"
    );
}

#[test]
fn check_passes_when_two_pieces_share_one_theme() {
    let dir = TempDir::new("mst-shared-theme");
    let sheet_a = music_sheet_with_lead(
        120,
        "R:1",
        "C4:4 E4:4 G4:4 F4:4 | A4:4 G4:4 E4:4 D4:4 | G4:4 E4:4 D4:4 C4:4 | R:1",
    );
    let sheet_b = music_sheet_with_lead(
        120,
        "R:1",
        "G4:4 B4:4 D5:4 C5:4 | E5:4 D5:4 B4:4 A4:4 | D5:4 B4:4 A4:4 G4:4 | R:1",
    )
    .replace(
        "A made-up fixture piece for checking theme matching.",
        "A second made-up fixture piece sharing the same theme.",
    );
    write_file(dir.path(), "assets/audio/music/shared_001.mst", &sheet_a);
    write_file(dir.path(), "assets/audio/music/shared_002.mst", &sheet_b);
    write_file(
        dir.path(),
        "assets/audio/themes/fixture_tune.abc",
        SAMPLE_THEME_ABC,
    );
    write_file(
        dir.path(),
        "assets/audio/credits.toml",
        "\
version = 1

[[piece]]
id = \"shared_001\"
origin = \"folk-tune\"
work = \"Little Fixture Tune\"
country = \"PL\"
first_print = { year = 1899 }
theme = \"fixture_tune\"
sources = [{ use = \"melody\", title = \"Example\", url = \"https://example.org\" }]

[[piece]]
id = \"shared_002\"
origin = \"folk-tune\"
work = \"Little Fixture Tune\"
country = \"PL\"
first_print = { year = 1899 }
theme = \"fixture_tune\"
sources = [{ use = \"melody\", title = \"Example\", url = \"https://example.org\" }]
",
    );
    fmt_at(dir.path(), false).unwrap();
    build_at(dir.path()).unwrap();

    let report = check_report(dir.path()).unwrap();

    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
}

#[test]
fn check_reports_abc_parse_error_with_file_and_line() {
    let dir = TempDir::new("mst-theme-abc-error");
    let sheet = music_sheet_with_lead(120, "R:1", "C4:1 | % | % | %");
    write_file(dir.path(), "assets/audio/music/song_001.mst", &sheet);
    write_file(
        dir.path(),
        "assets/audio/themes/bad_tune.abc",
        &format!("{BASE_HEAD}{{g}}C D E F |\n"),
    );
    write_file(
        dir.path(),
        "assets/audio/credits.toml",
        &borrowed_credit("song_001", "bad_tune"),
    );
    fmt_at(dir.path(), false).unwrap();
    build_at(dir.path()).unwrap();

    let report = check_report(dir.path()).unwrap();
    let texts: Vec<String> = report.errors.iter().map(ToString::to_string).collect();

    assert!(
        texts
            .iter()
            .any(|t| t.starts_with("assets/audio/themes/bad_tune.abc:9:1:")
                && t.contains("unsupported ABC sign `{`")),
        "{texts:?}"
    );
}
