use super::abc::{ThemeNote, parse_abc};
use super::tests::BASE_HEAD;

#[test]
fn abc_parses_notes_lengths_key_signature_and_bar_accidentals() {
    let text = "\
X:1
T:Accidental Test
O:DE
S:Example Print, no. 1
Z:Own reading (public domain)
M:4/4
L:1/8
K:G
=F F f F | F z2 G3/2 A/ B// c |
";
    let theme = parse_abc(text).unwrap();
    let pitches: Vec<u8> = theme.notes.iter().map(|n| n.pitch).collect();
    let beats: Vec<f64> = theme.notes.iter().map(|n| n.beats).collect();
    assert_eq!(pitches, vec![65, 65, 78, 65, 66, 67, 69, 71, 72]);
    assert_eq!(beats, vec![0.5, 0.5, 0.5, 0.5, 0.5, 0.75, 0.25, 0.125, 0.5]);
}

#[test]
fn abc_supports_double_accidentals_and_octaves() {
    let text = format!("{BASE_HEAD}^^C, __B' =C c | D E |\n");
    let theme = parse_abc(&text).unwrap();
    let pitches: Vec<u8> = theme.notes.iter().map(|n| n.pitch).collect();
    assert_eq!(pitches, vec![50, 81, 60, 72, 62, 64]);
}

#[test]
fn abc_expands_repeats_in_order() {
    let text = format!("{BASE_HEAD}|: C D :| E F :: G A :|\n");
    let theme = parse_abc(&text).unwrap();
    let pitches: Vec<u8> = theme.notes.iter().map(|n| n.pitch).collect();
    assert_eq!(
        pitches,
        vec![60, 62, 60, 62, 64, 65, 64, 65, 67, 69, 67, 69]
    );
}

#[test]
fn abc_expands_implicit_opening_repeat() {
    let text = format!("{BASE_HEAD}C D :| E F |\n");
    let theme = parse_abc(&text).unwrap();
    let pitches: Vec<u8> = theme.notes.iter().map(|n| n.pitch).collect();
    assert_eq!(pitches, vec![60, 62, 60, 62, 64, 65]);
}

#[test]
fn abc_default_unit_length_depends_on_meter() {
    let short_meter = "\
X:1
T:Short Meter
O:PL
S:Example, p. 1
Z:Own reading
M:2/4
K:C
C D |
";
    let theme = parse_abc(short_meter).unwrap();
    assert_eq!(
        theme.notes,
        vec![
            ThemeNote {
                pitch: 60,
                beats: 0.25,
            },
            ThemeNote {
                pitch: 62,
                beats: 0.25,
            },
        ]
    );
}

#[test]
fn abc_accepts_minor_and_modal_keys() {
    let dorian = format!("{}D E F G |\n", BASE_HEAD.replace("K:C", "K:Ddor"));
    let minor = format!("{}B C D |\n", BASE_HEAD.replace("K:C", "K:Bm"));
    assert_eq!(
        parse_abc(&dorian)
            .unwrap()
            .notes
            .iter()
            .map(|n| n.pitch)
            .collect::<Vec<_>>(),
        vec![62, 64, 65, 67]
    );
    assert_eq!(
        parse_abc(&minor)
            .unwrap()
            .notes
            .iter()
            .map(|n| n.pitch)
            .collect::<Vec<_>>(),
        vec![71, 61, 62]
    );
}

#[test]
fn abc_rejects_unsupported_signs_with_line_numbers() {
    let body_line = BASE_HEAD.lines().count() + 1;
    let cases = [
        ("grace note", "{g}C D E F |", "unsupported ABC sign `{`"),
        ("chord", "[CEG] D E F |", "unsupported ABC sign `[`"),
        ("slur", "(CD) E F |", "unsupported ABC sign `(`"),
        ("tie", "C-C D E |", "unsupported ABC sign `-`"),
        ("broken rhythm", "C>D E F |", "unsupported ABC sign `>`"),
        (
            "guitar chord",
            "\"C\"C D E F |",
            "unsupported ABC sign `\"`",
        ),
        ("ornament tilde", "~C D E F |", "unsupported ABC sign `~`"),
        (
            "decoration",
            "!fermata!C D E F |",
            "unsupported ABC sign `!`",
        ),
        (
            "directive",
            "%%midi program 1\nC D E F |",
            "unsupported ABC directive",
        ),
        (
            "lyric line",
            "w: la la\nC D E F |",
            "unsupported ABC sign `w`",
        ),
        ("unclosed repeat", "|: C D E F |", "unclosed repeat marker"),
        ("dangling accidental", "^| C D |", "accidental must precede"),
        ("zero length", "C0 D E |", "invalid note length"),
        ("zero denominator", "C1/0 D E |", "invalid note length"),
    ];

    for (label, body, expected_msg) in cases {
        let input = format!("{BASE_HEAD}{body}\n");
        let errors = parse_abc(&input).expect_err(&format!("expected error for {label}"));
        assert!(
            errors
                .iter()
                .any(|err| err.line == body_line && err.message.contains(expected_msg)),
            "{label}: expected line {body_line} containing `{expected_msg}`, got {errors:?}"
        );
    }
}

#[test]
fn abc_rejects_missing_or_unsupported_head_fields() {
    let missing_source = "\
X:1
T:No Source
O:PL
Z:Own reading
K:C
C D E F |
";
    let errs = parse_abc(missing_source).unwrap_err();
    assert!(
        errs.iter()
            .any(|e| e.message.contains("`S:`") && e.line == 5),
        "{errs:?}"
    );

    let missing_author_or_origin = "\
X:1
T:No Author
S:Example, p. 3
Z:Own reading
K:C
C D E F |
";
    let errs = parse_abc(missing_author_or_origin).unwrap_err();
    assert!(
        errs.iter()
            .any(|e| e.message.contains("`C:` or `O:`") && e.line == 5),
        "{errs:?}"
    );

    let voice_field = "\
X:1
T:With Voice
C:Author
S:Example, p. 3
Z:Own reading
V:1
K:C
C D E F |
";
    let errs = parse_abc(voice_field).unwrap_err();
    assert!(
        errs.iter()
            .any(|e| e.line == 6 && e.message.contains("`V:`")),
        "{errs:?}"
    );
}
