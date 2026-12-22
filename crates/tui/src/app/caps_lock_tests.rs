//! Keys pressed with Caps Lock on, as the Windows console and a Unix terminal report them.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::Modal;
use super::menu_cues_tests::playing;
use crate::action::Screen;
use crate::dialog::DialogRequest;
use crate::input::Input;
use crate::screens::Effect;
use crate::test_support::Harness;
use crate::widgets::overlay::TextDialog;

const HELD: KeyModifiers = KeyModifiers::SHIFT;
const FREE: KeyModifiers = KeyModifiers::NONE;

fn press(h: &mut Harness, letter: char, modifiers: KeyModifiers) {
    h.send(Input::Key(KeyEvent::new(KeyCode::Char(letter), modifiers)));
}

fn can_redo(h: &Harness) -> bool {
    h.app.board().session().is_some_and(|s| s.can_redo())
}

fn win_flags(h: &Harness) -> Option<(bool, bool)> {
    let Some(Modal::Win(dialog)) = h.app.modal() else {
        return None;
    };
    Some((dialog.win.muted_now, dialog.win.win_channel.enabled))
}

#[test]
fn undo_and_redo_work_with_caps_lock_and_restart_still_needs_shift() {
    let mut h = playing();
    press(&mut h, 'S', FREE);
    press(&mut h, 'U', FREE);
    assert!(can_redo(&h));
    press(&mut h, 'R', FREE);
    assert!(h.app.modal().is_none());
    assert!(!can_redo(&h));
    press(&mut h, 'r', HELD);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::Confirm { .. }))
    ));
}

#[test]
fn a_hint_with_caps_lock_is_the_hint_of_the_plain_key() {
    let mut plain = playing();
    let before = plain.text();
    press(&mut plain, 'h', FREE);
    let hinted = plain.text();
    assert_ne!(hinted, before);
    for modifiers in [FREE, HELD] {
        let mut h = playing();
        press(&mut h, 'H', modifiers);
        assert_eq!(h.text(), hinted);
    }
}

#[test]
fn the_statistics_check_one_deal_or_all_by_shift_and_not_by_caps_lock() {
    for (letter, modifiers, checked) in [('W', FREE, 1), ('w', HELD, 2), ('W', HELD, 2)] {
        let mut h = playing();
        h.app.apply(Effect::Start {
            variant: oxysol_core::Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            seed: Some(6),
            undo_allowed: true,
        });
        h.app.apply(Effect::Goto(Screen::Stats));
        h.lines();
        h.solver.borrow_mut().held = true;
        let asked = h.solver.borrow().submitted.len();
        press(&mut h, letter, modifiers);
        for _ in 0..2 {
            h.solver.borrow_mut().release(1);
            h.send(Input::Tick);
        }
        let submitted = h.solver.borrow().submitted.len() - asked;
        assert_eq!(submitted, checked, "{letter} {modifiers:?}");
    }
}

#[test]
fn the_win_dialog_mutes_once_or_always_by_shift_and_not_by_caps_lock() {
    for (letter, modifiers, flags) in [('X', FREE, (true, true)), ('x', HELD, (true, false))] {
        let mut h = playing();
        h.app.apply(Effect::Open(DialogRequest::Win));
        assert_eq!(win_flags(&h), Some((false, true)));
        press(&mut h, letter, modifiers);
        assert_eq!(win_flags(&h), Some(flags), "{letter} {modifiers:?}");
    }
}

#[test]
fn the_search_text_keeps_the_case_that_was_typed() {
    let mut h = Harness::new();
    h.press(KeyCode::Enter);
    press(&mut h, '/', FREE);
    for (letter, modifiers) in [('Q', FREE), ('r', HELD), ('H', HELD), ('w', FREE)] {
        press(&mut h, letter, modifiers);
    }
    assert!(h.text().contains("QrHw"));
    assert_eq!(h.app.screen(), Screen::GameSelect);
}
