//! The order in which the parts of the guide panel take the rows of a short panel.

use oxysol_core::Variant;

use super::super::tests::with_ctx;
use super::*;
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::i18n::{Locale, set_locale};
use crate::settings::GlyphMode;

/// The text widths of the panel at the default interface scale, Standard and Wide.
const WIDTHS: [usize; 2] = [26, 36];
const MOST_ROWS: usize = 60;
/// What the possible moves panel lists in most games.
const LISTED: [BoardInput; 9] = [
    BoardInput::Command(BoardCommand::Stock),
    BoardInput::Nav(Nav::Select),
    BoardInput::Command(BoardCommand::QuickMove),
    BoardInput::Command(BoardCommand::WasteQuickMove),
    BoardInput::Nav(Nav::Back),
    BoardInput::Command(BoardCommand::Hint),
    BoardInput::Command(BoardCommand::Winnable),
    BoardInput::Command(BoardCommand::Undo),
    BoardInput::Command(BoardCommand::Redo),
];

fn each_panel(mut check: impl FnMut(&Content, usize, &str)) {
    for locale in Locale::offered() {
        set_locale(locale);
        for variant in Variant::ALL {
            let guide = Guide {
                variant,
                options: oxysol_core::GameOptions::DEFAULT,
                usable: &[],
                undo_allowed: true,
                game: &[],
                wins: &[],
                listed: &LISTED,
            };
            with_ctx(GlyphMode::Unicode, |ctx| {
                for width in WIDTHS {
                    let content = Content::new(&guide, width, ctx, true);
                    for rows in content.least_rows()..MOST_ROWS {
                        check(
                            &content,
                            rows,
                            &format!("{locale:?} {variant:?} {width}x{rows}"),
                        );
                    }
                }
            });
        }
    }
    set_locale(Locale::EnUs);
}

/// The rows of the parts that are not shown, and the number of rows the shown ones take.
fn hidden_and_used(content: &Content, choice: &Choice) -> (Vec<usize>, usize) {
    let sections = [
        (choice.goal, content.goal.len()),
        (choice.mouse, content.mouse.len()),
        (choice.legend, content.legend.len()),
    ];
    let keys = choice.keys.iter().copied();
    let keys = keys.zip(content.keys.iter().map(|row| row.lines.len()));
    let (shown, hidden): (Vec<_>, Vec<_>) = sections
        .into_iter()
        .chain(keys)
        .partition(|(shown, _)| *shown);
    let rows = |parts: Vec<(bool, usize)>| parts.into_iter().map(|(_, rows)| rows);
    (rows(hidden).collect(), 1 + rows(shown).sum::<usize>())
}

#[test]
fn a_part_is_left_out_only_when_the_free_rows_cannot_hold_it() {
    each_panel(|content, rows, place| {
        let (hidden, used) = hidden_and_used(content, &content.choose(rows));
        assert!(used <= rows, "{place}: {used} rows");
        let free = rows - used;
        assert!(
            hidden.iter().all(|part| *part > free),
            "{place}: {free} free rows, hidden parts of {hidden:?} rows"
        );
    });
}

#[test]
fn the_goal_comes_right_after_the_keys_that_stand_nowhere_else() {
    each_panel(|content, rows, place| {
        let choice = content.choose(rows);
        for (shown, row) in choice.keys.iter().zip(&content.keys) {
            assert!(*shown || !row.is_kept(), "{place}: a key is lost");
        }
        let fits = content.least_rows() + content.goal.len() <= rows;
        assert_eq!(choice.goal, fits, "{place}");
    });
}

/// The groups shown whole by `choice`, in the order in which they take their rows.
fn whole_groups(content: &Content, choice: &Choice) -> String {
    let rows = || choice.keys.iter().zip(&content.keys);
    let groups = [
        ("goal", choice.goal),
        ("listed", rows().all(|(shown, row)| *shown || row.new_game)),
        ("legend", choice.legend),
        ("mouse", choice.mouse),
        ("n", rows().any(|(shown, row)| *shown && row.new_game)),
    ];
    let shown = groups.into_iter().filter(|(_, shown)| *shown);
    shown.map(|(name, _)| name).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_growing_panel_gets_its_groups_in_the_fixed_order() {
    set_locale(Locale::EnUs);
    let guide = Guide {
        variant: Variant::ALL[0],
        options: oxysol_core::GameOptions::DEFAULT,
        usable: &[],
        undo_allowed: true,
        game: &[],
        wins: &[],
        listed: &LISTED,
    };
    with_ctx(GlyphMode::Unicode, |ctx| {
        let content = Content::new(&guide, WIDTHS[0], ctx, true);
        let mut steps: Vec<String> = (content.least_rows()..MOST_ROWS)
            .map(|rows| whole_groups(&content, &content.choose(rows)))
            .collect();
        steps.dedup();
        let expected = [
            "",
            "goal",
            "goal listed",
            "goal listed n",
            "goal listed legend",
            "goal listed legend n",
            "goal listed legend mouse",
            "goal listed legend mouse n",
        ];
        assert_eq!(steps, expected);
    });
}

#[test]
fn a_panel_too_short_for_its_keys_shortens_their_labels_to_one_row() {
    set_locale(Locale::EsEs);
    let guide = Guide {
        variant: Variant::ALL[0],
        options: oxysol_core::GameOptions::DEFAULT,
        usable: &[],
        undo_allowed: true,
        game: &[],
        wins: &[],
        listed: &[],
    };
    with_ctx(GlyphMode::Unicode, |ctx| {
        let wrapped = Content::new(&guide, WIDTHS[0], ctx, true).least_rows();
        let fit = fit(&guide, WIDTHS[0], ctx, wrapped - 1);
        let used: usize = fit.parts.iter().map(|part| part.lines.len()).sum();
        assert!(used < wrapped, "{used} rows of {wrapped}");
    });
    set_locale(Locale::EnUs);
}
