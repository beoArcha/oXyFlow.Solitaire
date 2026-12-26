//! The mouse over a docked help window: which presses, drags and releases are the window's, and
//! what they do.

use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::*;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, both_panels};
use crate::widgets::overlay::dock;
use crate::widgets::scrollbar;

type Act = fn(&mut Harness);

const LEFT: MouseButton = MouseButton::Left;
const PRESS: MouseEventKind = MouseEventKind::Down(LEFT);
const DRAG: MouseEventKind = MouseEventKind::Drag(LEFT);
const RELEASE: MouseEventKind = MouseEventKind::Up(LEFT);

/// A cell of the board that holds nothing.
const BOARD_CELL: (u16, u16) = (1, 30);

/// A game with Help docked at its right, whose Keys tab scrolls.
fn docked() -> Harness {
    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(both_panels()),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        130,
        40,
    );
    h.start_first_game();
    h.type_char('?');
    h.type_char('d');
    h
}

fn send(h: &mut Harness, kind: MouseEventKind, (column, row): (u16, u16)) {
    h.send(Input::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn text_area(h: &Harness) -> Rect {
    let (rect, _) = h.app.dock_split().expect("the window is docked");
    dock::parts(rect).text
}

/// The first visible line of the shown tab and the last one it can have.
fn scroll(h: &Harness) -> (u16, u16) {
    let (rect, _) = h.app.dock_split().expect("the window is docked");
    let Some(Modal::Help(help)) = h.app.modal() else {
        panic!("help is open");
    };
    (help.scroll(), dock::max_scroll(help, rect))
}

#[test]
fn only_a_left_press_over_the_docked_window_takes_the_keys_from_the_board() {
    let mut h = docked();
    let text = text_area(&h);
    let cell = (text.x + 1, text.y + 1);
    for kind in [MouseEventKind::Moved, MouseEventKind::ScrollDown, RELEASE] {
        send(&mut h, kind, cell);
        assert!(h.app.board().clock_running(), "{kind:?}");
    }
    assert_eq!(scroll(&h).0, 3);
    send(&mut h, PRESS, cell);
    assert!(!h.app.board().clock_running());
}

#[test]
fn the_scroll_bar_of_the_docked_window_pages_and_drags_past_its_edge() {
    let mut h = docked();
    let text = text_area(&h);
    let bar = scrollbar::track_of(text);
    let (top, bottom) = ((bar.x, bar.y), (bar.x, bar.bottom() - 1));
    let (_, end) = scroll(&h);
    assert!(end > 0);

    send(&mut h, PRESS, bottom);
    assert_eq!(scroll(&h).0, end.min(text.height - 1));
    assert!(!h.app.board().clock_running());
    send(&mut h, RELEASE, bottom);
    h.press(KeyCode::Home);

    send(&mut h, PRESS, top);
    send(&mut h, DRAG, (BOARD_CELL.0, bottom.1));
    assert_eq!(scroll(&h).0, end);
    send(&mut h, DRAG, (BOARD_CELL.0, top.1));
    assert_eq!(scroll(&h).0, 0);
}

#[test]
fn a_held_thumb_is_let_go_by_everything_but_its_own_drag() {
    let ends: [(&str, Act); 7] = [
        ("release", |h| send(h, RELEASE, BOARD_CELL)),
        ("press on the board", |h| send(h, PRESS, BOARD_CELL)),
        ("press on the text", |h| {
            let text = text_area(h);
            send(h, PRESS, (text.x + 1, text.y));
        }),
        ("pointer without a button", |h| {
            send(h, MouseEventKind::Moved, BOARD_CELL);
        }),
        ("another tab and back", |h| {
            h.press(KeyCode::Tab);
            h.press(KeyCode::BackTab);
        }),
        ("quit question", |h| {
            h.type_char('q');
            h.press(KeyCode::Esc);
        }),
        ("resize", |h| h.resize(131, 40)),
    ];
    for (name, end) in ends {
        let mut h = docked();
        let bar = scrollbar::track_of(text_area(&h));
        send(&mut h, PRESS, (bar.x, bar.y));
        end(&mut h);
        send(&mut h, DRAG, (BOARD_CELL.0, bar.bottom() - 1));
        assert_eq!(scroll(&h).0, 0, "{name}");
    }
}

#[test]
fn drags_and_the_release_belong_to_the_side_of_the_press() {
    for over_the_window in [true, false] {
        let mut h = docked();
        let text = text_area(&h);
        let inside = (text.x + 1, text.y + 1);
        let (from, to) = if over_the_window {
            (inside, BOARD_CELL)
        } else {
            (BOARD_CELL, inside)
        };
        send(&mut h, PRESS, from);
        for (kind, cell) in [(DRAG, to), (RELEASE, to)] {
            let event = MouseEvent {
                kind,
                column: cell.0,
                row: cell.1,
                modifiers: KeyModifiers::NONE,
            };
            assert_eq!(h.app.dock_mouse(&event).is_some(), over_the_window);
        }
    }
}
