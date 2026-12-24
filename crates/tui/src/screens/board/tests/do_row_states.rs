//! The fixed buttons of the `Do:` row in every state of the board on the smallest screen: they are
//! the only place of Pause, Possible moves and the key list for the mouse there.

use oxysol_core::{DrawCount, HintAnswer, Move, Variant};
use ratatui::crossterm::event::KeyCode;

use super::finish::{KLONDIKE_SEED, at_forced_win};
use super::*;
use crate::Modal;
use crate::action::{Action, BoardCommand, Nav};
use crate::i18n::{Locale, set_locale, tf};
use crate::input::primary_key;
use crate::settings::{GlyphMode, Settings};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
/// TriPeaks seed 0 has no legal move after its whole stock is turned.
const STUCK_SEED: u64 = 0;
const STUCK_TURNS: usize = 23;

const FIXED: [(Action, &str); 3] = [
    (Action::Board(BoardCommand::Pause), "board.action.pause"),
    (Action::Board(BoardCommand::Moves), "board.action.moves"),
    (Action::Nav(Nav::Help), "board.action.help"),
];
const MENU: (Action, &str) = (Action::Nav(Nav::Back), "board.action.menu");
const UNDO: (Action, &str) = (Action::Board(BoardCommand::Undo), "board.action.undo");
const FINISH: (Action, &str) = (Action::Board(BoardCommand::Finish), "board.action.finish");
const NEW_GAME: (Action, &str) = (
    Action::Board(BoardCommand::NewGame),
    "board.action.new_game",
);

/// Checks the drawn row of `h` in every language with both glyph sets: the fixed buttons and
/// `expected` are there. One harness serves them all, because a state survives new settings.
fn assert_row_keeps(mut h: Harness, state: &str, expected: &[(Action, &str)]) {
    h.resize(100, 30);
    for locale in Locale::offered() {
        for glyph_mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
            h.app.apply(Effect::Apply(Settings {
                locale,
                glyph_mode,
                ..h.app.settings().clone()
            }));
            let row = h.lines().last().cloned().unwrap_or_default();
            for (action, key) in FIXED.iter().chain(expected) {
                let text = tf(key, &[("key", &primary_key(*action).unwrap_or_default())]);
                assert!(
                    row.contains(&text),
                    "{state} {locale:?} {glyph_mode:?}: {text:?} is not in {row:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

fn after_a_move() -> Harness {
    let mut h = start(KLONDIKE, 5);
    let Some((from, to, _)) = first_transfer(&h) else {
        unreachable!("seed 5 has a transfer");
    };
    drag(&mut h, from, to);
    h
}

#[test]
fn browsing_keeps_the_fixed_buttons() {
    assert_row_keeps(after_a_move(), "browsing", &[MENU]);
}

#[test]
fn carrying_keeps_the_fixed_buttons() {
    let mut h = start(KLONDIKE, 5);
    let Some((from, _, _)) = first_transfer(&h) else {
        unreachable!("seed 5 has a transfer");
    };
    put_cursor(&mut h, from);
    h.press(KeyCode::Enter);
    assert!(board(&h).pick.is_some());
    let put_back = (Action::Nav(Nav::Back), "board.action.put_back");
    assert_row_keeps(h, "carrying", &[put_back]);
}

#[test]
fn a_stuck_board_keeps_the_fixed_buttons_with_and_without_the_dialog() {
    for no_moves_dialog in [true, false] {
        let mut h = resumed(Variant::TriPeaks, STUCK_SEED, &[Move::Stock; STUCK_TURNS]);
        h.app.apply(Effect::Apply(Settings {
            no_moves_dialog,
            ..h.app.settings().clone()
        }));
        if h.app.modal().is_some() {
            h.press(KeyCode::Esc);
        }
        assert!(legal(&h).is_empty() && h.app.modal().is_none());
        assert_row_keeps(h, "stuck", &[UNDO, NEW_GAME, MENU]);
    }
}

#[test]
fn a_board_without_a_win_keeps_the_fixed_buttons() {
    let mut h = after_a_move();
    let effect = h
        .app
        .board_mut()
        .apply_hint_answer(HintAnswer::NoWinPossible);
    h.app.apply(effect);
    h.press(KeyCode::Esc);
    assert!(board(&h).no_win && h.app.modal().is_none());
    assert_row_keeps(h, "no win", &[UNDO, NEW_GAME, MENU]);
}

#[test]
fn an_offered_finish_and_a_won_board_keep_the_fixed_buttons() {
    let (offered, _, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, false);
    assert_row_keeps(offered, "finish offered", &[FINISH, MENU]);

    let (mut won, _, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, false);
    won.type_char('f');
    assert!(board(&won).is_won());
    won.advance(15);
    while matches!(won.app.modal(), Some(Modal::Win(_))) {
        won.press(KeyCode::Esc);
    }
    assert_row_keeps(won, "won", &[NEW_GAME, MENU]);
}
