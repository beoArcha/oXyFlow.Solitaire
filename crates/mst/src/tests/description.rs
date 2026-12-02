use crate::{ProblemKind, compile, format, parse};

const VALID_DESCRIPTION: &str = "A slow evening loop of broken chords for the table.";
const OTHER_DESCRIPTION: &str = "An old home computer hums a cheerful tune for the player.";

fn music_text(header_lines: &str) -> String {
    format!(
        "mst 1\ntitle \"Loop\"\n{header_lines}kind music\ntags in-game calm\ntempo 120\ntime 4/4\nparts lead\norder a\n\nsection a\nlead | C4:1 |\n"
    )
}

fn win_text(header_lines: &str) -> String {
    format!(
        "mst 1\ntitle \"Fanfare\"\n{header_lines}kind win\ntags drums\ntempo 120\ntime 4/4\nparts lead\norder a\n\nsection a\nlead | C4:1 |\n"
    )
}

fn effect_text(header_lines: &str) -> String {
    format!(
        "mst 1\ntitle \"Blip\"\n{header_lines}kind effect\ntags board\ntempo 120\nparts blip\nblip C4:4\n"
    )
}

fn description_line(text: &str) -> String {
    format!("description \"{text}\"\n")
}

fn problem_kinds(text: &str) -> Vec<ProblemKind> {
    match parse(text) {
        Ok(_) => Vec::new(),
        Err(problems) => problems.into_iter().map(|p| p.kind).collect(),
    }
}

#[test]
fn music_and_win_require_a_description() {
    assert!(
        problem_kinds(&music_text(""))
            .contains(&ProblemKind::DescriptionRequiredForKind { kind: "music" })
    );
    assert!(
        problem_kinds(&win_text(""))
            .contains(&ProblemKind::DescriptionRequiredForKind { kind: "win" })
    );
}

#[test]
fn effect_must_not_have_a_description() {
    let text = effect_text(&description_line(VALID_DESCRIPTION));
    assert!(
        problem_kinds(&text)
            .contains(&ProblemKind::DescriptionNotAllowedForKind { kind: "effect" })
    );
    assert!(parse(&effect_text("")).is_ok());
}

#[test]
fn description_at_most_once() {
    let twice = music_text(&format!(
        "{}{}",
        description_line(VALID_DESCRIPTION),
        description_line(OTHER_DESCRIPTION)
    ));
    assert!(
        problem_kinds(&twice).contains(&ProblemKind::DuplicateHeader {
            name: "description",
        })
    );
}

#[test]
fn description_must_be_one_quoted_text() {
    let unquoted = music_text("description loop\n");
    assert!(problem_kinds(&unquoted).contains(&ProblemKind::InvalidDescriptionSyntax));
    let extra_word = music_text("description \"A slow evening loop.\" extra\n");
    assert!(problem_kinds(&extra_word).contains(&ProblemKind::InvalidDescriptionSyntax));
}

#[test]
fn description_length_bounds_are_inclusive_at_20_and_160() {
    let too_short = "a".repeat(19);
    assert!(
        problem_kinds(&music_text(&description_line(&too_short))).contains(
            &ProblemKind::DescriptionLength {
                found: 19,
                min: 20,
                max: 160,
            }
        )
    );
    let too_long = "a".repeat(161);
    assert!(
        problem_kinds(&music_text(&description_line(&too_long))).contains(
            &ProblemKind::DescriptionLength {
                found: 161,
                min: 20,
                max: 160,
            }
        )
    );
    for accepted in ["a".repeat(20), "a".repeat(160)] {
        assert!(parse(&music_text(&description_line(&accepted))).is_ok());
    }
}

#[test]
fn description_length_counts_characters_not_bytes() {
    let twenty_accented = "é".repeat(20);
    assert_eq!(twenty_accented.len(), 40);
    assert!(parse(&music_text(&description_line(&twenty_accented))).is_ok());

    let nineteen_accented = "é".repeat(19);
    assert!(
        problem_kinds(&music_text(&description_line(&nineteen_accented))).contains(
            &ProblemKind::DescriptionLength {
                found: 19,
                min: 20,
                max: 160,
            }
        )
    );
}

#[test]
fn formatter_places_description_right_after_title() {
    let misplaced = format!(
        "mst 1\ntitle \"Loop\"\nkind music\ntags in-game calm\ntempo 120\n{}time 4/4\nparts lead\norder a\n\nsection a\nlead | C4:1 |\n",
        description_line(VALID_DESCRIPTION)
    );
    let formatted = format(&misplaced).expect("valid sheet must format");
    let lines: Vec<&str> = formatted.lines().collect();
    assert_eq!(lines[0], "mst 1");
    assert_eq!(lines[1], "title \"Loop\"");
    assert_eq!(lines[2], format!("description \"{VALID_DESCRIPTION}\""));
    assert_eq!(lines[3], "kind music");
    assert_eq!(
        format(&formatted).expect("formatted sheet is valid"),
        formatted
    );
}

#[test]
fn description_does_not_change_compiled_bytes() {
    let first = compile(&parse(&music_text(&description_line(VALID_DESCRIPTION))).unwrap());
    let second = compile(&parse(&music_text(&description_line(OTHER_DESCRIPTION))).unwrap());
    assert_eq!(first, second);
}

#[test]
fn parsed_sheet_exposes_description_and_none_for_effect() {
    let music = parse(&music_text(&description_line(VALID_DESCRIPTION))).unwrap();
    assert_eq!(music.description.as_deref(), Some(VALID_DESCRIPTION));
    let effect = parse(&effect_text("")).unwrap();
    assert_eq!(effect.description, None);
}
