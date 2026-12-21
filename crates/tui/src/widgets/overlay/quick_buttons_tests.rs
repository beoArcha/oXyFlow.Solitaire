//! The action buttons of the quick options dialog: they are always drawn, they do what their
//! board keys do, and the winnable answers stand in the dialog while the check runs.

use std::time::Instant;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::quick_buttons::{BUTTON_START, QuickButton};
use super::{QuickOptions, geometry, handle, handle_mouse};
use crate::action::{BoardCommand, BoardInput};
use crate::app::Modal;
use crate::audio::SoundCue;
use crate::i18n::{Locale, set_locale, t};
use crate::input::{Input, action_for_key};
use crate::layout::InterfaceSize;
use crate::screens::Effect;
use crate::screens::board::BoardScreen;
use crate::settings::Settings;
use crate::solver::{DealCheck, Lane, Proof};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 5;

fn game(
    locale: Locale,
    variant: Variant,
    caps: crate::caps::TerminalCaps,
    size: (u16, u16),
    step: InterfaceSize,
) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            interface_size: step,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, size.0, size.1);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(SEED),
        undo_allowed: true,
    });
    set_locale(locale);
    h.lines();
    h
}

fn dialog_focus(h: &Harness) -> Option<usize> {
    match h.app.modal() {
        Some(Modal::Quick(state)) => Some(state.focus),
        _ => None,
    }
}

fn is_open(h: &Harness) -> bool {
    matches!(h.app.modal(), Some(Modal::Quick(_)))
}

fn open(h: &mut Harness) {
    h.type_char('o');
    assert!(is_open(h), "{}", h.text());
}

fn labels() -> Vec<String> {
    QuickButton::ALL
        .iter()
        .map(|button| button.label())
        .collect()
}

fn assert_buttons_in_a_row(h: &mut Harness) {
    let found: Vec<(u16, u16)> = labels()
        .iter()
        .map(|label| {
            h.find(label)
                .unwrap_or_else(|| panic!("{label:?} is not drawn:\n{}", h.text()))
        })
        .collect();
    if found.iter().all(|(_, y)| *y == found[0].1) {
        assert!(
            found.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "{found:?}"
        );
        return;
    }
    let (top, bottom) = found.split_at(3);
    assert!(top.iter().all(|(_, y)| *y == top[0].1), "{found:?}");
    assert!(bottom.iter().all(|(_, y)| *y == bottom[0].1), "{found:?}");
    assert_eq!(bottom[0].1, top[0].1 + 1, "{found:?}");
    assert!(top.windows(2).all(|p| p[0].0 < p[1].0), "{found:?}");
    assert!(bottom.windows(2).all(|p| p[0].0 < p[1].0), "{found:?}");
}

#[test]
fn the_four_buttons_are_drawn_in_order_for_every_variant_at_100_by_30() {
    set_locale(Locale::EnUs);
    for variant in Variant::ALL {
        let mut h = game(
            Locale::EnUs,
            variant,
            TRUE_COLOR,
            (100, 30),
            InterfaceSize::M,
        );
        open(&mut h);
        assert_buttons_in_a_row(&mut h);
    }
}

#[test]
fn every_locale_size_and_glyph_set_fits_the_button_row_at_100_by_30() {
    for locale in Locale::offered() {
        for step in InterfaceSize::ALL {
            for caps in [TRUE_COLOR, PLAIN] {
                let mut h = game(locale, KLONDIKE, caps, (100, 30), step);
                open(&mut h);
                assert_buttons_in_a_row(&mut h);
            }
        }
    }
    set_locale(Locale::EnUs);
}

fn quick_modal() -> Modal {
    Modal::Quick(QuickOptions::new(&Settings::default(), true))
}

fn click_at(column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn the_key_enter_and_a_click_on_each_button_return_the_board_effect() {
    set_locale(Locale::EnUs);
    let area = ratatui::layout::Rect::new(0, 0, 100, 30);
    let board = BoardScreen::new();
    let now = Instant::now();
    for (button, command, code, modifiers) in [
        (
            QuickButton::NewGame,
            BoardCommand::NewGame,
            KeyCode::Char('n'),
            KeyModifiers::NONE,
        ),
        (
            QuickButton::Restart,
            BoardCommand::Restart,
            KeyCode::Char('R'),
            KeyModifiers::SHIFT,
        ),
        (
            QuickButton::Winnable,
            BoardCommand::Winnable,
            KeyCode::Char('w'),
            KeyModifiers::NONE,
        ),
    ] {
        let expected = Effect::Board(BoardInput::Command(command));

        let mut by_key = quick_modal();
        let key = KeyEvent::new(code, modifiers);
        assert_eq!(
            handle(&mut by_key, &key, action_for_key(&key)),
            Some(expected.clone()),
            "{button:?} by its key"
        );

        let mut by_enter = quick_modal();
        if let Modal::Quick(state) = &mut by_enter {
            state.focus = button.index();
        }
        let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(
            handle(&mut by_enter, &enter, action_for_key(&enter)),
            Some(expected.clone()),
            "{button:?} by Enter"
        );

        let mut by_click = quick_modal();
        let rect = geometry(area, &by_click, &board, now).buttons[button.index() - BUTTON_START];
        assert_eq!(
            handle_mouse(&mut by_click, area, &board, now, &click_at(rect.x, rect.y)),
            Some(expected),
            "{button:?} by a click"
        );
        assert_eq!(
            dialog_focus_of(&by_click),
            Some(button.index()),
            "{button:?} is focused by the click"
        );
    }
}

fn dialog_focus_of(modal: &Modal) -> Option<usize> {
    match modal {
        Modal::Quick(state) => Some(state.focus),
        _ => None,
    }
}

#[test]
fn new_game_and_restart_from_the_dialog_open_the_board_confirmations() {
    set_locale(Locale::EnUs);
    for (key, expected) in [
        (
            'n',
            Modal::confirm(
                "board.confirm.new_game",
                Effect::Start {
                    variant: KLONDIKE,
                    seed: None,
                    undo_allowed: true,
                },
            ),
        ),
        (
            'R',
            Modal::confirm("board.confirm.restart", Effect::Restart),
        ),
    ] {
        let mut by_key = game(
            Locale::EnUs,
            KLONDIKE,
            TRUE_COLOR,
            (100, 30),
            InterfaceSize::M,
        );
        by_key.type_char(key);

        let mut by_dialog = game(
            Locale::EnUs,
            KLONDIKE,
            TRUE_COLOR,
            (100, 30),
            InterfaceSize::M,
        );
        open(&mut by_dialog);
        by_dialog.type_char(key);
        assert_eq!(
            by_dialog.app.modal().cloned(),
            by_key.app.modal().cloned(),
            "{key}"
        );
        assert_eq!(by_dialog.app.modal().cloned(), Some(expected), "{key}");
    }
}

fn solver_game(caps: crate::caps::TerminalCaps) -> Harness {
    let mut h = game(Locale::EnUs, KLONDIKE, caps, (100, 30), InterfaceSize::M);
    {
        let mut solver = h.solver.borrow_mut();
        solver.verdicts.insert(SEED, Proof::Winnable);
        solver.position_proof = Some(Proof::Unwinnable);
        solver.held = true;
    }
    h.type_char('s');
    h
}

#[test]
fn w_keeps_the_dialog_open_and_the_answers_appear_in_both_glyph_sets() {
    for (caps, deal, here) in [
        (
            TRUE_COLOR,
            "This deal: √ winnable",
            "From here: × not winnable",
        ),
        (PLAIN, "This deal: + winnable", "From here: x not winnable"),
    ] {
        set_locale(Locale::EnUs);
        let mut h = solver_game(caps);
        h.solver.borrow_mut().held = true;
        open(&mut h);
        h.type_char('w');
        assert!(is_open(&h), "{}", h.text());
        let waiting = h.text();
        assert!(waiting.contains("checking..."), "{waiting}");
        assert!(!waiting.contains(deal), "{waiting}");
        h.solver.borrow_mut().release(2);
        h.send(Input::Tick);
        assert!(is_open(&h), "{}", h.text());
        let answered = h.text();
        assert!(answered.contains(deal), "{answered}");
        assert!(answered.contains(here), "{answered}");
    }
}

#[test]
fn closing_the_dialog_does_not_cancel_the_running_check() {
    set_locale(Locale::EnUs);
    let mut h = solver_game(TRUE_COLOR);
    h.solver.borrow_mut().held = true;
    open(&mut h);
    h.type_char('w');
    h.press(KeyCode::Esc);
    assert!(!is_open(&h), "{}", h.text());
    assert!(
        !h.solver.borrow().cancelled.contains(&Lane::Position),
        "closing cancels nothing"
    );
    h.solver.borrow_mut().release(2);
    h.send(Input::Tick);
    assert_eq!(h.app.board().here(), DealCheck::Known(Proof::Unwinnable));
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
}

#[test]
fn scorpion_shows_no_check_and_the_winnable_button_is_refused() {
    set_locale(Locale::EnUs);
    let mut h = game(
        Locale::EnUs,
        Variant::Scorpion(oxysol_core::ScorpionRules::Classic),
        TRUE_COLOR,
        (100, 30),
        InterfaceSize::M,
    );
    open(&mut h);
    assert!(
        h.text()
            .contains(&t("board.status.winnable_off").into_owned()),
        "{}",
        h.text()
    );
    h.audio.borrow_mut().cues.clear();
    h.press(KeyCode::Up);
    h.press(KeyCode::Left);
    h.press(KeyCode::Left);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Winnable.index()));
    h.press(KeyCode::Enter);
    assert!(is_open(&h), "{}", h.text());
    assert!(h.solver.borrow().submitted.is_empty());
    assert_eq!(
        h.app.board().status_key(),
        Some("board.status.winnable_off")
    );
    assert!(
        h.audio.borrow().cues.contains(&SoundCue::Illegal),
        "{:?}",
        h.audio.borrow().cues
    );
}

#[test]
fn arrows_tab_and_sideways_walk_the_buttons_and_stop_at_the_ends() {
    set_locale(Locale::EnUs);
    let mut h = game(
        Locale::EnUs,
        KLONDIKE,
        TRUE_COLOR,
        (100, 30),
        InterfaceSize::M,
    );
    open(&mut h);
    h.press(KeyCode::Up);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Close.index()));
    h.press(KeyCode::Down);
    assert_eq!(dialog_focus(&h), Some(0));
    h.press(KeyCode::BackTab);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Close.index()));
    h.press(KeyCode::Tab);
    assert_eq!(dialog_focus(&h), Some(0));
    h.press(KeyCode::Up);
    h.press(KeyCode::Left);
    h.press(KeyCode::Left);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Winnable.index()));
    h.press(KeyCode::Left);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Restart.index()));
    h.press(KeyCode::Left);
    assert_eq!(dialog_focus(&h), Some(QuickButton::NewGame.index()));
    h.press(KeyCode::Left);
    assert_eq!(dialog_focus(&h), Some(QuickButton::NewGame.index()));
    h.press(KeyCode::Right);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Restart.index()));
    h.press(KeyCode::Right);
    h.press(KeyCode::Right);
    h.press(KeyCode::Right);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Close.index()));
    h.press(KeyCode::Right);
    assert_eq!(dialog_focus(&h), Some(QuickButton::Close.index()));
}
