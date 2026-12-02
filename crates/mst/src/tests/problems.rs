use crate::{Problem, ProblemKind, parse};

fn kinds(text: &str) -> Vec<ProblemKind> {
    parse(text)
        .unwrap_err()
        .into_iter()
        .map(|p| p.kind)
        .collect()
}

fn has_kind(text: &str, pred: impl Fn(&ProblemKind) -> bool) {
    let list = kinds(text);
    assert!(
        list.iter().any(pred),
        "expected matching problem in {list:?}"
    );
}

#[test]
fn multiple_mistakes_in_one_sheet_report_all_with_exact_line_and_column() {
    let text = "\
mst 2
title \"Żółć\"
description \"A test sheet that checks the parser and its rules.\"
kind music
tags in-game
tempo 400
time 4/4
parts lead piano
order main ghost

section main
lead | G5:4 E5:8 G5:8 | C6:4. A5:8~ |
lead | B5:8 G5:8 F5:8 E5:8 D5:2 |
";
    let errs = parse(text).unwrap_err();
    assert_eq!(
        errs,
        vec![
            Problem::new(
                1,
                5,
                ProblemKind::UnsupportedVersion {
                    found: "2".to_owned(),
                },
            ),
            Problem::new(
                6,
                7,
                ProblemKind::TempoOutOfRange {
                    found: "400".to_owned(),
                },
            ),
            Problem::new(
                8,
                12,
                ProblemKind::UnknownRole {
                    found: "piano".to_owned(),
                },
            ),
            Problem::new(
                9,
                12,
                ProblemKind::UnknownSectionInOrder {
                    name: "ghost".to_owned(),
                },
            ),
            Problem::new(
                12,
                8,
                ProblemKind::BarDurationMismatch {
                    bar: 1,
                    part: "lead".to_owned(),
                    actual_ticks: 960,
                    numerator: 4,
                    denominator: 4,
                },
            ),
            Problem::new(
                12,
                25,
                ProblemKind::BarDurationMismatch {
                    bar: 2,
                    part: "lead".to_owned(),
                    actual_ticks: 960,
                    numerator: 4,
                    denominator: 4,
                },
            ),
            Problem::new(
                13,
                8,
                ProblemKind::TiePitchMismatch {
                    expected: "A5".to_owned(),
                    found: "B5".to_owned(),
                },
            ),
        ]
    );
    assert_eq!(
        errs[4].to_string(),
        "12:8: bar 1 of lead has 2 beats, 4/4 needs 4"
    );
    assert_eq!(
        parse("mst 1\ntitle \"A\"\ndescription \"A test sheet that checks the parser and its rules.\"\nkind music\ntags t\ntempo 120\ntime 4/4\nparts lead\norder m\nsection m\nlead | C4:2 C4:4. |\n")
            .unwrap_err()[0]
            .to_string(),
        "11:8: bar 1 of lead has 3.5 beats, 4/4 needs 4"
    );
}

#[test]
fn unicode_columns_count_characters_not_bytes() {
    let text = "mst 1\ntitle \"Żółć\" extra\n";
    let errs = parse(text).unwrap_err();
    let title_err = errs
        .iter()
        .find(|p| p.kind == ProblemKind::InvalidTitleSyntax)
        .unwrap();
    assert_eq!(title_err.line, 2);
    assert_eq!(title_err.column, 14);
}

#[test]
fn version_and_header_problems() {
    has_kind("", |k| matches!(k, ProblemKind::MissingVersion));
    has_kind("title \"x\"\n", |k| {
        matches!(k, ProblemKind::MissingVersion)
    });
    has_kind("mst\n", |k| matches!(k, ProblemKind::InvalidVersionSyntax));
    has_kind("mst 1\nmst 1\n", |k| {
        matches!(k, ProblemKind::DuplicateVersion)
    });
    has_kind(
        "mst 1\nauthor \"x\"\n",
        |k| matches!(k, ProblemKind::UnknownHeader { name } if name == "author"),
    );
    has_kind("mst 1\ntitle \"a\"\ntitle \"b\"\n", |k| {
        matches!(k, ProblemKind::DuplicateHeader { name: "title" })
    });
    has_kind("mst 1\n", |k| {
        matches!(k, ProblemKind::MissingHeader { name: "title" })
    });
    has_kind(
        "mst 1\ntitle \"a\"\nkind effect\ntags t\ntempo 120\nparts blip\nblip C5:4\ntempo 100\n",
        |k| matches!(k, ProblemKind::HeaderAfterBody { name } if name == "tempo"),
    );
    has_kind("mst 1\ntitle unquoted\n", |k| {
        matches!(k, ProblemKind::InvalidTitleSyntax)
    });
    has_kind("mst 1\ntitle \"unclosed\n", |k| {
        matches!(k, ProblemKind::InvalidTitleSyntax)
    });
    has_kind(
        "mst 1\nkind symphony\n",
        |k| matches!(k, ProblemKind::InvalidKind { found } if found == "symphony"),
    );
    has_kind("mst 1\ntags\n", |k| {
        matches!(k, ProblemKind::InvalidHeaderArity { name: "tags" })
    });
    has_kind("mst 1\ntags \"bad\"\n", |k| {
        matches!(k, ProblemKind::InvalidTag { .. })
    });
    has_kind("mst 1\ntempo 999999999999999999999\n", |k| {
        matches!(k, ProblemKind::TempoOutOfRange { .. })
    });
    has_kind("mst 1\ntime 4/6\n", |k| {
        matches!(k, ProblemKind::InvalidTimeSignature { .. })
    });
    has_kind("mst 1\ntime 0/4\n", |k| {
        matches!(k, ProblemKind::InvalidTimeSignature { .. })
    });
}

#[test]
fn parts_order_and_kind_time_problems() {
    has_kind("mst 1\nparts lead_0\n", |k| {
        matches!(k, ProblemKind::InvalidPartName { .. })
    });
    has_kind(
        "mst 1\nparts lead lead\n",
        |k| matches!(k, ProblemKind::DuplicatePart { name } if name == "lead"),
    );
    let too_many = "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts \
        lead lead_2 answer brass keys pad bass pluck bell tick blip buzz ping lead_3 lead_4\n";
    has_kind(too_many, |k| {
        matches!(k, ProblemKind::TooManyPitchedParts { count: 15, max: 14 })
    });

    let long_order = format!(
        "mst 1\ntitle \"x\"\ndescription \"A test sheet that checks the parser and its rules.\"\nkind win\ntags t\ntempo 120\ntime 4/4\nparts lead\norder {}\nsection a\nlead | C4:1 |\n",
        vec!["a"; 257].join(" ")
    );
    has_kind(&long_order, |k| {
        matches!(
            k,
            ProblemKind::OrderTooLong {
                count: 257,
                max: 256
            }
        )
    });

    has_kind(
        "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts blip\norder a\nblip C5:4\n",
        |k| matches!(k, ProblemKind::OrderWithoutTime),
    );
    has_kind(
        "mst 1\ntitle \"x\"\ndescription \"A test sheet that checks the parser and its rules.\"\nkind music\ntags t\ntempo 120\nparts lead\n",
        |k| matches!(k, ProblemKind::TimeRequiredForKind { kind: "music" }),
    );
}
