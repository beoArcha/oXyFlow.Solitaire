use crate::{ProblemKind, parse};

fn has_kind(text: &str, pred: impl Fn(&ProblemKind) -> bool) {
    let list: Vec<ProblemKind> = parse(text)
        .unwrap_err()
        .into_iter()
        .map(|p| p.kind)
        .collect();
    assert!(
        list.iter().any(pred),
        "expected matching problem in {list:?}"
    );
}

#[test]
fn section_and_bar_structure_problems() {
    let head = "mst 1\ntitle \"x\"\ndescription \"A test sheet that checks the parser and its rules.\"\nkind win\ntags t\ntempo 120\ntime 4/4\nparts lead bass\norder a\n";
    has_kind(&format!("{head}section a extra\nlead | C4:1 |\n"), |k| {
        matches!(k, ProblemKind::InvalidSectionSyntax)
    });
    has_kind(&format!("{head}section a!b\nlead | C4:1 |\n"), |k| {
        matches!(k, ProblemKind::InvalidSectionName { .. })
    });
    has_kind(
        &format!("{head}section a\nlead | C4:1 |\nsection a\nlead | C4:1 |\n"),
        |k| matches!(k, ProblemKind::DuplicateSection { name } if name == "a"),
    );
    has_kind(
        "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts blip\nsection a\nblip C5:4\n",
        |k| matches!(k, ProblemKind::SectionWithoutTime),
    );
    has_kind(head, |k| matches!(k, ProblemKind::EmptyBody));
    has_kind(
        &format!("{head}section a\n"),
        |k| matches!(k, ProblemKind::EmptySection { name } if name == "a"),
    );
    has_kind(
        &format!("{head}lead | C4:1 |\nsection a\nlead | C4:1 |\n"),
        |k| matches!(k, ProblemKind::PartLineOutsideSection),
    );
    has_kind(
        &format!("{head}section a\nkeys | C4:1 |\n"),
        |k| matches!(k, ProblemKind::UndeclaredPart { name } if name == "keys"),
    );
    has_kind(
        &format!("{head}section a\nlead | C4:1 | C4:1 |\nbass | C3:1 |\n"),
        |k| {
            matches!(
                k,
                ProblemKind::SectionLengthMismatch {
                    bars: 1,
                    expected: 2,
                    ..
                }
            )
        },
    );
    has_kind(&format!("{head}section a\nlead C4:1\n"), |k| {
        matches!(k, ProblemKind::MissingBarLines)
    });
    has_kind(&format!("{head}section a\nlead | C4:1\n"), |k| {
        matches!(k, ProblemKind::UnclosedBar)
    });
    has_kind(
        "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts blip\nblip | C5:4 |\n",
        |k| matches!(k, ProblemKind::BarLineWithoutTime),
    );
    has_kind(&format!("{head}section a\nlead | |\n"), |k| {
        matches!(k, ProblemKind::EmptyBar { bar: 1, .. })
    });
    has_kind(&format!("{head}section a\nlead | % |\n"), |k| {
        matches!(k, ProblemKind::RepeatBarWithoutPrevious { bar: 1, .. })
    });
    has_kind(&format!("{head}section a\nlead | C4:1 | % C4:4 |\n"), |k| {
        matches!(k, ProblemKind::RepeatBarWithItems { bar: 2, .. })
    });
    has_kind(
        "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts blip\nblip C5:4 %\n",
        |k| matches!(k, ProblemKind::RepeatBarWithoutTime),
    );
}

#[test]
fn item_tie_hairpin_and_overflow_problems() {
    let base = "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts lead drums fireworks\n";
    has_kind(&format!("{base}lead badtoken\n"), |k| {
        matches!(k, ProblemKind::InvalidItem { .. })
    });
    has_kind(&format!("{base}drums C4:4\n"), |k| {
        matches!(k, ProblemKind::InvalidTargetForRole { role: "drums", .. })
    });
    has_kind(&format!("{base}fireworks k:4\n"), |k| {
        matches!(
            k,
            ProblemKind::InvalidTargetForRole {
                role: "fireworks",
                ..
            }
        )
    });
    has_kind(&format!("{base}lead G#9:4\n"), |k| {
        matches!(k, ProblemKind::PitchOutOfMidiRange { .. })
    });
    has_kind(&format!("{base}lead C4:3\n"), |k| {
        matches!(k, ProblemKind::InvalidLength { .. })
    });
    has_kind(&format!("{base}lead C4:4*999999999999\n"), |k| {
        matches!(k, ProblemKind::InvalidRepeatCount { .. })
    });
    has_kind(&format!("{base}lead C4:4*0\n"), |k| {
        matches!(k, ProblemKind::InvalidRepeatCount { .. })
    });
    has_kind(&format!("{base}lead C4:4@128\n"), |k| {
        matches!(k, ProblemKind::InvalidVelocity { .. })
    });
    has_kind(&format!("{base}lead C4:4@0\n"), |k| {
        matches!(k, ProblemKind::InvalidVelocity { .. })
    });
    has_kind(&format!("{base}lead C4:4~ R:4\n"), |k| {
        matches!(k, ProblemKind::TieHitsRest { .. })
    });
    has_kind(&format!("{base}lead C4:4~\n"), |k| {
        matches!(k, ProblemKind::UnclosedTie { .. })
    });
    has_kind(&format!("{base}lead p < C4:4 > D4:4 f\n"), |k| {
        matches!(k, ProblemKind::HairpinAlreadyOpen)
    });
    has_kind(&format!("{base}lead p < C4:4\n"), |k| {
        matches!(k, ProblemKind::UnclosedHairpin)
    });
    has_kind(&format!("{base}lead f < C4:4 p\n"), |k| {
        matches!(k, ProblemKind::HairpinWrongDirection { .. })
    });
    has_kind(&format!("{base}lead p > C4:4 f\n"), |k| {
        matches!(k, ProblemKind::HairpinWrongDirection { .. })
    });
    has_kind(&format!("{base}lead p < f C4:4\n"), |k| {
        matches!(k, ProblemKind::EmptyHairpin)
    });

    let huge = format!(
        "mst 1\ntitle \"x\"\nkind effect\ntags t\ntempo 120\nparts lead\n{}",
        "lead C4:1*256\n".repeat(4)
    );
    has_kind(&huge, |k| matches!(k, ProblemKind::DurationOverflow));
}
