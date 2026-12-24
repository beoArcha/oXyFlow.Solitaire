//! A mouse way for every action of the board on the smallest screen: the buttons that the `Do:` row
//! never drops, and the rows of the Possible moves window that one of them opens.

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;

use super::footer::{each_locale, sized};
use crate::Modal;
use crate::action::{Action, BoardCommand, BoardInput, Nav};
use crate::board_entries::{BOARD_ENTRIES, Listed};
use crate::i18n::{Locale, t, tf};
use crate::input::{Input, primary_key, primary_key_event};
use crate::layout::InterfaceSize;
use crate::screens::Effect;
use crate::test_support::Harness;

const SMALLEST: (u16, u16) = (100, 30);
const WIDE: (u16, u16) = (130, 40);

/// The buttons that every running game shows in its `Do:` row.
const ALWAYS_SHOWN: [(Action, &str); 4] = [
    (Action::Nav(Nav::Help), "board.action.help"),
    (Action::Board(BoardCommand::Options), "board.action.options"),
    (Action::Board(BoardCommand::Pause), "board.action.pause"),
    (Action::Board(BoardCommand::Moves), "board.action.moves"),
];

/// Actions with another place for the mouse: a click on a pile or on the first card of the run, the
/// card size in Settings, the seed in the header, and a button of the quick options.
const ELSEWHERE: [BoardInput; 5] = [
    BoardInput::Nav(Nav::Up),
    BoardInput::Command(BoardCommand::RunMore),
    BoardInput::Command(BoardCommand::ZoomIn),
    BoardInput::Command(BoardCommand::CopySeed),
    BoardInput::Command(BoardCommand::BestMove),
];

fn game(locale: Locale, variant: Variant, size: (u16, u16)) -> Harness {
    let mut h = sized(locale, Vec::new(), size);
    h.app.apply(Effect::Start {
        variant,
        seed: Some(0),
        undo_allowed: true,
    });
    h
}

fn do_text(action: Action, key: &str) -> String {
    tf(key, &[("key", &primary_key(action).unwrap_or_default())])
}

fn click_text(h: &mut Harness, text: &str, context: &str) {
    let Some((column, row)) = h.find(text) else {
        panic!("{context}: {text:?} is not drawn in\n{}", h.text());
    };
    h.click(column + 1, row);
}

fn modal_of_key(mut h: Harness, action: Action) -> Option<Modal> {
    let Some(key) = primary_key_event(action) else {
        panic!("{action:?} has no key");
    };
    h.send(Input::Key(key));
    h.app.modal().cloned()
}

#[test]
fn every_action_of_the_board_has_a_place_for_the_mouse() {
    for entry in BOARD_ENTRIES {
        let action = entry.action;
        let shown = ALWAYS_SHOWN
            .iter()
            .any(|(always, _)| *always == Action::from(action));
        assert!(
            entry.listed != Listed::Nowhere || shown || ELSEWHERE.contains(&action),
            "{action:?} has no place for the mouse"
        );
    }
}

#[test]
fn the_do_row_always_shows_its_fixed_buttons_in_every_game_and_language() {
    each_locale(|locale| {
        for variant in Variant::ALL {
            for size in [SMALLEST, WIDE] {
                let mut h = game(locale, variant, size);
                let text = h.text();
                for (action, key) in ALWAYS_SHOWN {
                    let button = do_text(action, key);
                    assert!(
                        text.contains(&button),
                        "{locale:?} {variant:?} {size:?}: {button:?} is missing"
                    );
                }
            }
        }
    });
}

#[test]
fn a_click_reaches_every_window_of_the_moves_window_from_a_small_board() {
    let rows = [
        (Action::Nav(Nav::Help), "help.action.help"),
        (Action::Nav(Nav::Rules), "help.action.rules"),
        (
            Action::Board(BoardCommand::Guide),
            "board.guide.window_title",
        ),
        (Action::Board(BoardCommand::Options), "help.action.options"),
    ];
    let moves = Action::Board(BoardCommand::Moves);
    each_locale(|locale| {
        for (action, label) in rows {
            let variant = Variant::Klondike(DrawCount::One);
            let context = format!("{locale:?} {action:?}");
            let mut h = game(locale, variant, SMALLEST);
            click_text(&mut h, &do_text(moves, "board.action.moves"), &context);
            assert!(matches!(h.app.modal(), Some(Modal::Moves(_))), "{context}");
            click_text(&mut h, &format!("\u{2022} {}", t(label)), &context);
            let by_key = modal_of_key(game(locale, variant, SMALLEST), action);
            assert!(by_key.is_some(), "{context}");
            assert_eq!(h.app.modal().cloned(), by_key, "{context}");
            h.press(KeyCode::Esc);
            assert!(h.app.modal().is_none(), "{context}: back on the board");
        }
    });
}

#[test]
fn every_row_of_the_moves_window_is_drawn_in_every_game_and_at_every_interface_size() {
    for size in InterfaceSize::ALL {
        for variant in Variant::ALL {
            let mut h = game(Locale::EnUs, variant, SMALLEST);
            let mut settings = h.app.settings().clone();
            settings.interface_size = size;
            h.app.apply(Effect::Apply(settings));
            h.lines();
            let entries = h.app.board().window_entries();
            h.type_char('v');
            let text = h.text();
            for entry in entries {
                assert!(
                    text.contains(&entry.label),
                    "{size:?} {variant:?}: {entry:?}\n{text}"
                );
            }
        }
    }
}
