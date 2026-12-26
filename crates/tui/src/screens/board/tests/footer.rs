//! The `Do:` row as buttons: `g` and `f` are shown and clickable, a click on the board interrupts
//! a running finish and a click on the `f` button starts it, and a narrow row keeps the way to the
//! key list and the way out.

use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::finish::{KLONDIKE, KLONDIKE_SEED, at_forced_win, is_won, win_open};
use super::{drag, first_transfer, start};
use crate::Modal;
use crate::action::{Action, BoardCommand, Nav};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::Effect;
use crate::screens::board::guidance::{Guidance, part};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, both_panels};
use crate::widgets::overlay::TextDialog;
use oxysol_core::{DrawCount, Variant};

fn click(h: &mut Harness, column: u16, row: u16) {
    h.send(crate::input::Input::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

/// The drawn text of an action in the `Do:` row, for example `f: finish game`.
fn do_text(action: impl Into<Action>, key: &str) -> String {
    let name = primary_key(action).unwrap_or_default();
    tf(key, &[("key", &name)])
}

fn finishing(h: &Harness) -> bool {
    h.app.board().is_finishing()
}

#[test]
fn the_guide_button_is_shown_on_a_compact_board_and_its_click_opens_the_guide_window() {
    let mut h = start(KLONDIKE, KLONDIKE_SEED);
    let text = do_text(BoardCommand::Guide, "board.action.guide");
    let Some((column, row)) = h.find(&text) else {
        panic!("{text:?} is not drawn");
    };
    click(&mut h, column + 1, row);
    assert!(matches!(h.app.modal(), Some(Modal::Guide(_))));
}

#[test]
fn the_finish_button_is_shown_when_offered_and_its_click_plays_the_win() {
    let (mut h, _, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, false);
    let text = do_text(BoardCommand::Finish, "board.action.finish");
    let Some((column, row)) = h.find(&text) else {
        panic!("{text:?} is not drawn");
    };
    click(&mut h, column + 1, row);
    assert!(is_won(&h));
    assert!(win_open(&h));
}

#[test]
fn a_click_on_the_board_interrupts_a_running_finish_and_the_finish_button_starts_it_again() {
    let (mut h, _, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, true);
    h.advance(1);
    assert!(finishing(&h), "the finish runs on the clock");
    click(&mut h, 0, 0);
    assert!(!finishing(&h), "a click on the board stops it");
    let text = do_text(BoardCommand::Finish, "board.action.finish");
    let Some((column, row)) = h.find(&text) else {
        panic!("{text:?} is not drawn after the interruption");
    };
    click(&mut h, column + 1, row);
    assert!(finishing(&h), "the finish button starts it again");
}

#[test]
fn a_narrow_do_row_drops_the_least_useful_entries_and_keeps_the_way_out() {
    let guidance = Guidance {
        now: String::new(),
        shorter: Vec::new(),
        possible: vec![
            part(BoardCommand::Undo, "board.action.undo", 3),
            part(BoardCommand::Guide, "board.action.guide", 8),
            part(Nav::Rules, "board.action.rules", 9),
        ],
        tail: vec![
            part(Nav::Help, "board.action.help", 0),
            part(Nav::Back, "board.action.menu", 0),
        ],
        usable: Vec::new(),
    };
    let text = |width: usize| -> String {
        guidance
            .do_segments(width)
            .iter()
            .map(|segment| segment.text.as_str())
            .collect()
    };
    assert_eq!(
        text(200),
        "Do: u: undo | g: guide | i: how to play | ?: keys | Esc: menu"
    );
    assert_eq!(text(40), "Do: u: undo | ?: keys | Esc: menu");
    assert_eq!(text(30), "Do: ?: keys | Esc: menu");
}

fn board_game_undrawn(
    locale: Locale,
    variant: Variant,
    seed: u64,
    width: u16,
    height: u16,
) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            ..both_panels()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, width, height);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    set_locale(locale);
    h
}

pub(super) fn board_game(
    locale: Locale,
    variant: Variant,
    seed: u64,
    width: u16,
    height: u16,
) -> Harness {
    let mut h = board_game_undrawn(locale, variant, seed, width, height);
    h.lines();
    h
}

fn board_in(locale: Locale, width: u16, height: u16) -> Harness {
    board_game(locale, Variant::Klondike(DrawCount::One), 5, width, height)
}

fn board_at(width: u16, height: u16) -> Harness {
    board_in(Locale::EnUs, width, height)
}

#[test]
fn after_one_move_at_100_columns_the_now_row_has_no_buttons_in_every_locale() {
    for locale in Locale::offered() {
        for variant in [
            Variant::Klondike(DrawCount::One),
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
        ] {
            for (width, height) in [(100, 30), (130, 40)] {
                let mut h = board_game_undrawn(locale, variant, 5, width, height);
                let Some((from, to, _)) = first_transfer(&h) else {
                    panic!("{variant:?} seed 5 has a transfer");
                };
                drag(&mut h, from, to);
                let lines = h.lines();
                let reach = usize::from(h.app.board().chrome().now.width);
                let row = |line: &String| line.chars().take(reach).collect::<String>();
                let (now, possible) = (row(&lines[lines.len() - 2]), row(&lines[lines.len() - 1]));
                for (action, key) in [
                    (BoardCommand::Pause, "board.action.pause"),
                    (BoardCommand::Moves, "board.action.moves"),
                ] {
                    let text = do_text(action, key);
                    assert!(
                        !now.contains(&text),
                        "{locale:?} {variant:?} {width}x{height}: {text:?} in {now:?}"
                    );
                }
                assert!(possible.trim_end().chars().count() <= reach, "{possible}");
            }
        }
    }
    set_locale(Locale::EnUs);
}

fn click_button(h: &mut Harness, action: impl Into<Action>, key: &str) {
    let text = do_text(action, key);
    let Some((column, row)) = h.find(&text) else {
        panic!("{text:?} is not drawn");
    };
    click(h, column + 1, row);
}

#[test]
fn the_pause_button_is_drawn_and_its_click_opens_pause_at_100_and_130_columns() {
    for (width, height) in [(100, 30), (130, 40)] {
        let mut h = board_at(width, height);
        click_button(&mut h, BoardCommand::Pause, "board.action.pause");
        assert!(
            matches!(h.app.modal(), Some(Modal::Text(TextDialog::Pause { .. }))),
            "{width} x {height}"
        );
    }
}

#[test]
fn pause_and_moves_are_drawn_in_every_locale_at_the_narrowest_width_and_at_130_columns() {
    for locale in Locale::offered() {
        for (width, height) in [(100, 30), (130, 40)] {
            let mut h = board_in(locale, width, height);
            for (action, key) in [
                (BoardCommand::Pause, "board.action.pause"),
                (BoardCommand::Moves, "board.action.moves"),
            ] {
                let text = do_text(action, key);
                assert!(
                    h.find(&text).is_some(),
                    "{locale:?} {width}x{height}: {text:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_moves_button_opens_the_moves_window_at_100_columns() {
    let mut h = board_at(100, 30);
    click_button(&mut h, BoardCommand::Moves, "board.action.moves");
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));
}

#[test]
fn the_moves_button_toggles_the_moves_panel_at_130_columns() {
    let mut h = board_at(130, 40);
    assert!(h.app.settings().moves_panel);
    click_button(&mut h, BoardCommand::Moves, "board.action.moves");
    assert!(!h.app.settings().moves_panel);
    click_button(&mut h, BoardCommand::Moves, "board.action.moves");
    assert!(h.app.settings().moves_panel);
}

/// The text of a row template before its `{text}` slot, read from the locale of the running test.
fn row_prefix(key: &str) -> String {
    let template = t(key);
    let before = template
        .split("{text}")
        .next()
        .unwrap_or_default()
        .to_owned();
    assert!(!before.is_empty(), "{key} has no prefix");
    before
}

/// Asserts that the `Now:` and `Do:` rows, the last two lines, start with their full prefixes; under
/// a window, which takes the keys, the `Do:` row is empty.
fn assert_row_prefixes(h: &mut Harness, under_window: bool, case: &str) {
    let now_prefix = row_prefix("board.action.now");
    let do_prefix = row_prefix("board.action.possible");
    let lines = h.lines();
    let (now, possible) = (&lines[lines.len() - 2], &lines[lines.len() - 1]);
    assert!(now.starts_with(&now_prefix), "{case}: {now:?}");
    if under_window {
        assert_eq!(possible.trim(), "", "{case}");
    } else {
        assert!(possible.starts_with(&do_prefix), "{case}: {possible:?}");
    }
}

#[test]
fn both_footer_rows_keep_their_prefix_beside_each_side_panel_in_every_variant() {
    let combos = Locale::offered()
        .into_iter()
        .map(|locale| (locale, KLONDIKE))
        .chain(
            Variant::ALL
                .into_iter()
                .map(|variant| (Locale::EnUs, variant)),
        );
    for (locale, variant) in combos {
        for (width, height) in [(100, 30), (130, 40)] {
            let cases: [(&str, KeyCode); 2] = if width < 130 {
                [
                    ("guide window", KeyCode::Char('g')),
                    ("moves window", KeyCode::Char('v')),
                ]
            } else {
                [
                    ("guide panel", KeyCode::Char('v')),
                    ("moves panel", KeyCode::Char('g')),
                ]
            };
            for (panel, key) in cases {
                let mut h = board_game_undrawn(locale, variant, 5, width, height);
                h.lines();
                h.press(key);
                assert_eq!(h.app.modal().is_some(), width < 130);
                let case = format!("{locale:?} {variant:?} {width}x{height} {panel}");
                assert_row_prefixes(&mut h, width < 130, &case);
            }
        }
    }
    set_locale(Locale::EnUs);
}
