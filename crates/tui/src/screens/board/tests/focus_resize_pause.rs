//! P8-66 PR 1: the docked Help takes the visible focus from the board, a resize closes a
//! Guide or moves window whose panel now fits, and Pause hides both panels.

use oxysol_core::{DrawCount, PileRef, Variant};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::Modal;
use crate::caps::ColorDepth;
use crate::layout::{BOARD_MIN_WIDTH, STANDARD_MIN_WIDTH, chrome_panels_for};
use crate::settings::Settings;
use crate::theme::Theme;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 12345;

fn shown(size: (u16, u16), guide_panel: bool, moves_panel: bool) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            guide_panel,
            moves_panel,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, size.0, size.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn panel_fits(size: (u16, u16), guide_panel: bool, moves_panel: bool) -> (bool, bool) {
    let chrome = chrome_panels_for(
        ratatui::layout::Rect::new(0, 0, size.0, size.1),
        guide_panel,
        moves_panel,
        false,
        Settings::default().interface_size,
    );
    (chrome.guide.is_some(), chrome.moves.is_some())
}

fn focus_panel(h: &mut Harness) {
    put_cursor(h, PileRef::Tableau(6));
    h.press(KeyCode::Tab);
    assert_eq!(board(h).panel_focus, Some(0));
}

#[test]
fn docked_help_focus_hides_the_card_focus_and_f6_restores_it_on_the_same_card() {
    let mut h = shown((160, 50), true, true);
    let focus_before = board(&h).marks().focus;
    assert!(focus_before.is_some());
    assert!(h.text().contains("══►"), "the card focus is drawn");

    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    let text = h.text();
    assert!(text.contains("Dock: right"), "{text}");
    assert!(
        !text.contains("══►"),
        "no card focus while Help has it:\n{text}"
    );
    assert_eq!(board(&h).marks().focus, None);
    assert_eq!(cursor(&h), (PileRef::Tableau(0), 1));

    h.press(KeyCode::F(6));
    assert!(h.text().contains("══►"), "the card focus is back");
    assert_eq!(board(&h).marks().focus, focus_before);
}

#[test]
fn docked_help_focus_keeps_the_picked_run_and_its_targets_marked() {
    let mut h = shown((160, 50), true, true);
    let Some((from, _, _)) = first_transfer(&h) else {
        unreachable!("seed {SEED} has a transfer");
    };
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    assert!(board(&h).marks().selected.is_some());
    assert!(!board(&h).marks().targets.is_empty());

    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    h.lines();
    assert_eq!(board(&h).marks().focus, None);
    assert!(board(&h).marks().selected.is_some(), "the run stays marked");
    assert!(
        !board(&h).marks().targets.is_empty(),
        "its targets stay marked"
    );
}

/// Whether the entry with the focus marker also has the style of the focus.
fn marked_entry_has_the_focus_style(h: &mut Harness) -> bool {
    let (column, row) = h.find("►• Turn stock").expect("the entry has the marker");
    let theme = Theme::new(h.app.settings().theme, ColorDepth::TrueColor);
    let style = h.terminal.backend().buffer()[(column + 3, row)].style();
    style.bg == theme.focus().bg
}

#[test]
fn docked_help_focus_leaves_the_moves_panel_entry_its_marker_and_f6_restores_its_style() {
    let mut h = shown((200, 60), true, true);
    focus_panel(&mut h);
    assert!(
        marked_entry_has_the_focus_style(&mut h),
        "the entry is focused"
    );

    h.type_char('?');
    h.type_char('d');
    h.press(KeyCode::F(6));
    assert!(!marked_entry_has_the_focus_style(&mut h), "{}", h.text());
    assert_eq!(board(&h).panel_focus, Some(0));

    h.press(KeyCode::F(6));
    assert!(
        marked_entry_has_the_focus_style(&mut h),
        "the same entry is focused again"
    );
    assert_eq!(board(&h).panel_focus, Some(0));
}

#[test]
fn a_guide_window_closes_on_resize_when_its_panel_fits() {
    let compact = (BOARD_MIN_WIDTH, 30);
    let wide = (STANDARD_MIN_WIDTH, 40);
    assert_eq!(panel_fits(compact, true, true), (false, false));
    assert_eq!(panel_fits(wide, true, true), (true, true));

    let mut h = shown(compact, true, true);
    h.type_char('g');
    assert!(matches!(h.app.modal(), Some(Modal::Guide(_))));

    h.resize(wide.0, wide.1);
    assert!(h.app.modal().is_none(), "the window closes");
    let text = h.text();
    assert_eq!(
        text.matches("Guide (g:").count(),
        1,
        "the guide shows once, as the panel:\n{text}"
    );

    h.type_char('s');
    assert_eq!(moves_made(&h), 1, "the keys are back on the board");
}

#[test]
fn a_moves_window_closes_on_resize_when_its_panel_fits() {
    let compact = (BOARD_MIN_WIDTH, 30);
    let wide = (STANDARD_MIN_WIDTH, 40);
    assert_eq!(panel_fits(compact, true, true), (false, false));
    assert_eq!(panel_fits(wide, true, true), (true, true));

    let mut h = shown(compact, true, true);
    h.type_char('v');
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));

    h.resize(wide.0, wide.1);
    assert!(h.app.modal().is_none(), "the window closes");
    let text = h.text();
    assert_eq!(
        text.matches("Possible moves (v:").count(),
        1,
        "the entries show once, as the panel:\n{text}"
    );

    h.type_char('s');
    assert_eq!(moves_made(&h), 1, "the keys are back on the board");
}

#[test]
fn the_guide_row_closes_a_moves_window_that_stayed_open_on_a_wide_screen() {
    let mut h = shown((BOARD_MIN_WIDTH, 30), false, false);
    h.type_char('v');
    h.resize(STANDARD_MIN_WIDTH + 30, 50);
    assert!(matches!(h.app.modal(), Some(Modal::Moves(_))));
    let Some((column, row)) = h.find("\u{2022} Guide") else {
        panic!("the window has a row for the guide");
    };
    h.click(column + 1, row);
    assert!(h.app.modal().is_none(), "the panel is in sight");
    assert!(h.app.settings().guide_panel);
    assert!(h.text().contains("Guide (g:"));
}

#[test]
fn a_guide_window_stays_on_resize_when_the_panel_setting_is_off() {
    let compact = (BOARD_MIN_WIDTH, 30);
    let wide = (STANDARD_MIN_WIDTH + 30, 50);
    assert_eq!(panel_fits(wide, false, false), (false, false));

    let mut h = shown(compact, false, false);
    h.type_char('g');
    h.press(KeyCode::End);
    assert!(h.text().contains("Legend"), "scrolled to the last section");

    h.resize(wide.0, wide.1);
    assert!(
        matches!(h.app.modal(), Some(Modal::Guide(_))),
        "the window stays"
    );
    let text = h.text();
    assert_eq!(text.matches("Guide (g:").count(), 0, "no panel:\n{text}");
    assert!(
        text.contains("Legend"),
        "the scroll range fits the new size:\n{text}"
    );
    for line in text.lines() {
        assert_eq!(line.chars().count(), usize::from(wide.0), "{line}");
    }
}

#[test]
fn a_moves_window_stays_on_resize_when_the_panel_setting_is_off_and_keeps_its_focus() {
    let compact = (BOARD_MIN_WIDTH, 30);
    let wide = (STANDARD_MIN_WIDTH + 30, 50);
    assert_eq!(panel_fits(wide, false, false), (false, false));

    let mut h = shown(compact, false, false);
    h.type_char('v');
    h.press(KeyCode::Down);
    let focused_label = match h.app.modal() {
        Some(Modal::Moves(state)) => {
            assert_eq!(state.focus, 1);
            state.entries[state.focus].label.clone()
        }
        other => unreachable!("the moves window is open: {other:?}"),
    };

    h.resize(wide.0, wide.1);
    match h.app.modal() {
        Some(Modal::Moves(state)) => assert_eq!(state.focus, 1),
        other => unreachable!("the moves window stays: {other:?}"),
    }
    let text = h.text();
    assert!(
        text.contains(&format!("► • {focused_label}")),
        "the same entry keeps the focus:\n{text}"
    );
    assert_eq!(text.matches("Possible moves (v:").count(), 0);
}

#[test]
fn shrinking_to_a_compact_screen_opens_no_window() {
    let wide = (STANDARD_MIN_WIDTH, 40);
    let compact = (BOARD_MIN_WIDTH, 30);
    assert_eq!(panel_fits(wide, true, true), (true, true));
    assert_eq!(panel_fits(compact, true, true), (false, false));

    let mut h = shown(wide, true, true);
    assert!(h.app.modal().is_none());
    h.resize(compact.0, compact.1);
    assert!(h.app.modal().is_none(), "no window opens by itself");
    assert!(!h.text().contains("Possible moves (v:"));
}

#[test]
fn pause_hides_both_panels_keeps_the_clock_and_restores_the_same_focus() {
    for size in [(130, 40), (160, 50), (200, 60)] {
        assert_eq!(panel_fits(size, true, true), (true, true), "{size:?}");
        let mut h = shown(size, true, true);
        focus_panel(&mut h);
        let before = h.text();
        assert!(before.contains("Guide (g:"), "{size:?}:\n{before}");
        assert!(before.contains("Possible moves (v:"), "{size:?}:\n{before}");

        h.type_char('p');
        assert!(
            matches!(h.app.modal(), Some(Modal::Text(_))),
            "{size:?}: paused"
        );
        let text = h.text();
        assert!(!text.contains("Guide (g:"), "{size:?}:\n{text}");
        assert!(!text.contains("Possible moves"), "{size:?}:\n{text}");
        assert!(!text.contains("Goal"), "{size:?}:\n{text}");
        assert!(!text.contains("Turn stock"), "{size:?}:\n{text}");
        assert!(
            text.lines()
                .next()
                .is_some_and(|line| line.contains("Time 0:00")),
            "{size:?}: the clock stays in the header row:\n{text}"
        );

        h.press(KeyCode::Enter);
        assert!(h.app.modal().is_none(), "{size:?}: continued");
        let text = h.text();
        assert!(text.contains("Guide (g:"), "{size:?}:\n{text}");
        assert!(text.contains("Possible moves (v:"), "{size:?}:\n{text}");
        assert_eq!(board(&h).panel_focus, Some(0), "{size:?}");
        assert!(text.contains("►• Turn stock"), "{size:?}:\n{text}");
    }
}

#[test]
fn pause_hides_a_single_panel_too() {
    for (guide_panel, moves_panel, hidden) in [
        (true, false, "Guide (g:"),
        (false, true, "Possible moves (v:"),
    ] {
        let size = (STANDARD_MIN_WIDTH + 30, 50);
        assert_eq!(panel_fits(size, guide_panel, moves_panel).0, guide_panel);
        let mut h = shown(size, guide_panel, moves_panel);
        assert!(h.text().contains(hidden), "the panel is drawn");

        h.type_char('p');
        let text = h.text();
        assert!(!text.contains(hidden), "{hidden} hidden:\n{text}");
        assert!(
            text.lines()
                .next()
                .is_some_and(|line| line.contains("Time 0:00")),
            "the clock stays:\n{text}"
        );

        h.press(KeyCode::Enter);
        assert!(h.text().contains(hidden), "the panel is back");
    }
}

#[test]
fn the_clock_stands_still_while_the_terminal_is_too_small() {
    let mut h = shown((120, 40), true, true);
    h.advance(5);
    h.resize(90, 28);
    assert!(h.text().contains("Terminal too small"), "{}", h.text());
    h.advance(60);
    assert!(!board(&h).clock_running());
    h.resize(120, 40);
    assert!(board(&h).clock_running());
    h.advance(2);
    assert_eq!(board(&h).elapsed(h.now).as_secs(), 7);

    h.type_char('p');
    h.resize(90, 28);
    h.resize(120, 40);
    assert!(!board(&h).clock_running(), "the pause still holds it");
}

#[test]
fn a_game_first_drawn_in_a_terminal_too_small_does_not_run_its_clock() {
    let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, 90, 28);
    h.app.apply(Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    assert!(!board(&h).clock_running());
}
