//! The help window docked beside the board: its place, the focus between the two, the place in the
//! text over every change of size, and its own controls.

use std::path::Path;

use oxysol_core::PileRef;
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::settings::DockSide;
use ratatui::layout::Rect;
use tempfile::TempDir;

use crate::support::board::{
    assert_hidden, assert_shown, cell_of, focus_pile, folder, moves, returning, start_klondike,
};
use crate::support::harness::{Harness, STANDARD_SIZE, Setup, WIDE_SIZE};
use crate::support::help::{
    assert_scroll_bar_works, assert_scrolls, click_arrow, drag_thumb, game, position, tab, text,
    whole_text, window,
};
use crate::support::play::Hand;

type Input = fn(&mut Harness);

/// The end of the marked upper edge of the card under the cursor.
const CARD_FOCUS: &str = "►╗";

/// What the title of the window starts with while it has the keys.
const HELP_FOCUS: &str = "╔ ► Help";

/// The rows of the tabs and of the games inside the window.
const TAB_ROW: u16 = 0;
const GAME_ROW: u16 = 1;

fn open(folder: &Path, size: (u16, u16), dock: DockSide) -> Harness {
    let setup = returning(|settings| settings.help_dock = dock);
    let mut h = Setup { size, ..setup }.open(folder);
    start_klondike(&mut h);
    h.type_char('?');
    h
}

/// Help docked at the right of a Klondike board of the standard size.
fn docked(folder: &TempDir) -> Harness {
    open(folder.path(), STANDARD_SIZE, DockSide::Right)
}

/// The words of the lines without the spaces, which depend on the wrapping.
fn plain(lines: &[String]) -> String {
    let words = lines.iter().flat_map(|line| line.split_whitespace());
    words.collect()
}

#[test]
fn j_hlp_07_the_window_goes_right_left_and_back_and_the_choice_lasts() {
    for (size, width) in [(STANDARD_SIZE, 30), (WIDE_SIZE, 60)] {
        for hand in Hand::BOTH {
            let folder = folder();
            let mut h = open(folder.path(), size, DockSide::Centre);
            let centre = window(&mut h);
            let right = Rect::new(size.0 - width, 0, width, size.1);
            let left = Rect::new(0, 0, width, size.1);
            assert!(centre.x > 0 && centre.right() < size.0 && centre.y > 0);
            for (label, side, place, next) in [
                ("center", DockSide::Right, right, "right"),
                ("right", DockSide::Left, left, "left"),
                ("left", DockSide::Centre, centre, "center"),
                ("center", DockSide::Right, right, "right"),
            ] {
                match hand {
                    Hand::Keys => h.type_char('d'),
                    Hand::Mouse => h.click_on(&format!("Dock: {label} [d]")),
                }
                assert_eq!(window(&mut h), place);
                assert_eq!(h.saved_settings().help_dock, side);
                assert_shown(&mut h, &format!("Dock: {next} [d]"));
                if side != DockSide::Centre {
                    assert_shown(&mut h, "seed 5");
                    assert_shown(&mut h, CARD_FOCUS);
                }
            }
            drop(h);
            let mut h = Setup {
                size,
                ..Setup::default()
            }
            .open(folder.path());
            h.type_char('?');
            assert_eq!(window(&mut h), right);
        }
    }
}

/// The time in the row above the board, or in the panel beside it.
fn time(h: &mut Harness) -> String {
    let text = h.text();
    let (_, rest) = text.split_once("Time ").expect("the row shows the time");
    let (time, _) = rest.split_once(' ').expect("the time ends");
    time.to_owned()
}

fn assert_board_has_the_keys(h: &mut Harness) {
    assert_hidden(h, HELP_FOCUS);
    assert_shown(h, CARD_FOCUS);
    let (shown, pile, before) = (tab(h), focus_pile(h), time(h));
    h.press(KeyCode::Right);
    assert_ne!(focus_pile(h), pile);
    h.press(KeyCode::Left);
    assert_eq!(focus_pile(h), pile);
    assert_eq!(tab(h), shown);
    h.advance_secs(2);
    assert_ne!(time(h), before);
}

fn assert_help_has_the_keys(h: &mut Harness) {
    assert_shown(h, HELP_FOCUS);
    assert_hidden(h, CARD_FOCUS);
    let (pile, before) = (focus_pile(h), time(h));
    h.press(KeyCode::Tab);
    assert_eq!(tab(h), "Rules");
    h.press(KeyCode::Down);
    assert_eq!(position(h).0, 2);
    h.press(KeyCode::Up);
    h.press(KeyCode::BackTab);
    assert_eq!(tab(h), "Keys");
    assert_eq!(focus_pile(h), pile);
    h.advance_secs(5);
    assert_eq!(time(h), before);
}

#[test]
fn j_hlp_08_the_keys_and_the_clock_go_between_the_board_and_the_window() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = docked(&folder);
        assert_board_has_the_keys(&mut h);
        let inside = window(&mut h).x + 5;
        match hand {
            Hand::Keys => h.press(KeyCode::F(6)),
            Hand::Mouse => h.click(inside, 10),
        }
        assert_help_has_the_keys(&mut h);
        match hand {
            Hand::Keys => h.press(KeyCode::F(6)),
            Hand::Mouse => h.click(0, 1),
        }
        assert_board_has_the_keys(&mut h);
        assert_eq!(focus_pile(&mut h), Some(PileRef::Tableau(0)));
    }
}

#[test]
fn j_hlp_08_the_wheel_scrolls_the_window_while_the_board_keeps_the_keys() {
    let folder = folder();
    let mut h = docked(&folder);
    let cell = (window(&mut h).x + 5, 10);
    h.mouse(MouseEventKind::Moved, cell);
    h.mouse(MouseEventKind::ScrollDown, cell);
    assert!(position(&mut h).0 > 1);
    assert_board_has_the_keys(&mut h);
}

#[test]
fn j_hlp_08_a_card_let_go_over_the_window_goes_back_and_its_drag_is_over() {
    let folder = folder();
    let mut h = docked(&folder);
    let inside = (window(&mut h).x + 5, 10);
    let [source, target] = [3, 0].map(|column| cell_of(&mut h, PileRef::Tableau(column)));
    let left = MouseButton::Left;
    h.mouse(MouseEventKind::Down(left), source);
    h.mouse(MouseEventKind::Drag(left), inside);
    assert!(h.app.board().marks().selected.is_some());
    h.mouse(MouseEventKind::Up(left), inside);
    assert!(h.app.board().marks().selected.is_none());
    assert_hidden(&mut h, HELP_FOCUS);
    h.mouse(MouseEventKind::Up(left), target);
    assert_eq!(moves(&h), 0);
    h.click(source.0, source.1);
    h.click(target.0, target.1);
    assert_eq!(moves(&h), 1);
}

#[test]
fn j_hlp_08_escape_closes_the_window_and_the_clock_runs_on() {
    for has_focus in [true, false] {
        let folder = folder();
        let mut h = docked(&folder);
        if has_focus {
            h.press(KeyCode::F(6));
        }
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
        assert_shown(&mut h, CARD_FOCUS);
        let before = time(&mut h);
        h.advance_secs(2);
        assert_ne!(time(&mut h), before);
    }
}

/// Whether the page starts in the row with the first of the `kept` lines, or is the last page and
/// has them.
fn keeps_the_place(h: &mut Harness, kept: &[String]) -> bool {
    let (from, to, total) = position(h);
    let page = text(h);
    let is_last_page = to == total && from > 1;
    let at = plain(&page).find(&plain(kept));
    at.is_some_and(|at| is_last_page || at < plain(&page[..1]).len())
}

#[test]
fn j_hlp_09_the_place_in_the_text_survives_every_side_and_size() {
    let scrolls: [(&str, Input); 2] = [
        ("Rules", |h| (0..10).for_each(|_| h.press(KeyCode::Down))),
        ("Command line", |h| drag_thumb(h, 3)),
    ];
    for (name, scroll) in scrolls {
        let folder = folder();
        let mut h = docked(&folder);
        h.press(KeyCode::F(6));
        h.press_until(KeyCode::Tab, |h| tab(h) == name);
        scroll(&mut h);
        let before = text(&mut h);
        let changes: [(&str, Input); 5] = [
            ("left", |h| h.type_char('d')),
            ("centre", |h| h.type_char('d')),
            ("centre, wide", |h| h.resize(WIDE_SIZE.0, WIDE_SIZE.1)),
            ("right, wide", |h| h.type_char('d')),
            ("right", |h| h.resize(STANDARD_SIZE.0, STANDARD_SIZE.1)),
        ];
        for (at, change) in changes {
            change(&mut h);
            let is_kept = keeps_the_place(&mut h, &before[..2]);
            assert!(is_kept, "{name} {at}: {before:#?}\n{}", h.text());
        }
        assert_eq!(text(&mut h), before, "{name}");
    }
}

#[test]
fn j_hlp_10_the_docked_text_is_one_column_with_the_words_of_the_centred_one() {
    let folder = folder();
    let mut h = docked(&folder);
    h.press(KeyCode::F(6));
    let keys = whole_text(&mut h);
    for rows in [
        [" Up / k         Up", " Down / j       Down"],
        [" +              Larger run", "                size"],
    ] {
        assert!(keys.windows(2).any(|pair| pair == rows), "{keys:#?}");
    }
    for name in ["Rules", "Command line"] {
        h.press(KeyCode::Tab);
        assert_eq!(tab(&mut h), name);
        let docked = whole_text(&mut h);
        h.type_char('d');
        h.type_char('d');
        assert_shown(&mut h, "Dock: center");
        assert_eq!(plain(&whole_text(&mut h)), plain(&docked), "{name}");
        h.type_char('d');
    }
}

#[test]
fn j_hlp_10_the_keys_and_the_arrows_change_tabs_and_games() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = docked(&folder);
        if hand == Hand::Keys {
            h.press(KeyCode::F(6));
        }
        let step = |h: &mut Harness, row: u16, forward: bool| match hand {
            Hand::Keys => h.press(if forward {
                KeyCode::Right
            } else {
                KeyCode::Left
            }),
            Hand::Mouse => click_arrow(h, row, forward),
        };
        step(&mut h, TAB_ROW, false);
        assert_eq!(tab(&mut h), "Command line");
        step(&mut h, TAB_ROW, true);
        assert_eq!(tab(&mut h), "Keys");
        match hand {
            Hand::Keys => assert_scrolls(&mut h),
            Hand::Mouse => assert_scroll_bar_works(&mut h),
        }
        step(&mut h, TAB_ROW, true);
        assert_eq!(tab(&mut h), "Rules");
        assert_eq!(game(&mut h), "Klondike");
        for (forward, name) in [
            (true, "Spider"),
            (false, "Klondike"),
            (false, "La Belle Lucie"),
        ] {
            step(&mut h, GAME_ROW, forward);
            assert_eq!(game(&mut h), name);
            assert_eq!(tab(&mut h), "Rules");
        }
        assert_shown(&mut h, HELP_FOCUS);
        match hand {
            Hand::Keys => h.press(KeyCode::Enter),
            Hand::Mouse => h.click_on("Close [Esc]"),
        }
        assert!(h.modal().is_none());
    }
}
