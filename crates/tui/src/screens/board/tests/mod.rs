//! Controller tests: key sequences on fixed seeds, driven through `App` on a `TestBackend`.

mod assist;
mod aura;
mod aura_look;
mod belle_lucie;
mod bottom_bar_aes;
mod cache;
mod canfield;
mod carried_targets;
mod commands;
mod compressed;
mod counters;
mod do_row_states;
mod export;
mod face_down;
mod finish;
mod focus;
mod focus_resize_pause;
mod footer;
mod frame;
mod golf_tripeaks;
mod guidance;
mod guide_new_game;
mod guide_window;
mod guide_winnable;
mod header;
mod hint_flow;
mod layout;
mod locale_fit;
mod low_vision;
mod monte_carlo;
mod mouse;
mod move_messages;
mod moves;
mod moves_panel;
mod navigation;
mod nestor;
mod new_game_button;
mod no_win;
mod now_row;
mod persist;
#[cfg(feature = "dev")]
mod play;
mod pyramid;
mod pyramid_rows;
mod quick;
mod quick_look;
mod quick_off;
mod recycle;
mod refusals;
mod restarts;
mod row_keys;
mod run_wrap;
mod solver_work;
mod three_blind_mice;
mod tripeaks;
mod waste_key;
mod waste_quick;
mod waste_quick_hints;
mod win_level;
mod window_views;
mod winnable;
mod winnable_stale;
mod wrong_drop;
mod yukon_hints;
mod zoom;

use oxysol_core::{HintKnowledge, Move, PileRef, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::BoardScreen;
use super::cursor::{Cursor, max_depth};
use crate::audio::SoundCue;
use crate::effect::Effect;
use crate::layout::BoardGeometry;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, TRUE_COLOR};

pub(super) fn start(variant: Variant, seed: u64) -> Harness {
    let mut h = Harness::new();
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: true,
    });
    h.lines();
    h
}

pub(super) fn start_no_undo(variant: Variant, seed: u64) -> Harness {
    let mut h = Harness::new();
    h.app.apply(Effect::Start {
        variant,
        seed: Some(seed),
        undo_allowed: false,
    });
    h.lines();
    h
}

pub(super) fn resumed(variant: Variant, seed: u64, moves: &[Move]) -> Harness {
    let mut session = Session::new(variant, seed);
    for mv in moves {
        assert_eq!(session.apply(*mv), Ok(()));
    }
    let storage = MemoryStorage {
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 0,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(1, variant, seed)],
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Resume);
    h.lines();
    h
}

/// The positions after the game's own hints, not the session's: a fixture that must reach a stuck
/// or a won position, which the session's filtered hint does not promise.
pub(super) fn hint_moves(variant: Variant, seed: u64) -> Vec<Move> {
    let mut session = Session::new(variant, seed);
    let mut moves = Vec::new();
    while let Some(mv) = session.game().hint(HintKnowledge::DEFAULT) {
        if session.apply(mv).is_err() {
            break;
        }
        moves.push(mv);
        if moves.len() > 1_000 {
            break;
        }
    }
    moves
}

pub(super) fn board(h: &Harness) -> &BoardScreen {
    h.app.board()
}

/// The piles as the screen was drawn last; draw first when the game changed since.
pub(super) fn placed(h: &Harness) -> BoardGeometry {
    match board(h).placed() {
        Some(geometry) => geometry.clone(),
        None => unreachable!("every test starts a game"),
    }
}

pub(super) fn session(h: &Harness) -> &Session {
    match h.app.board().session() {
        Some(session) => session,
        None => unreachable!("every test starts a game"),
    }
}

pub(super) fn legal(h: &Harness) -> Vec<Move> {
    session(h).legal_moves().to_vec()
}

pub(super) fn put_cursor(h: &mut Harness, pile: PileRef) {
    h.app.board_mut().cursor = Cursor { pile, depth: 1 };
}

pub(super) fn cursor(h: &Harness) -> (PileRef, usize) {
    let cursor = board(h).cursor;
    (cursor.pile, cursor.depth)
}

pub(super) fn cues(h: &Harness) -> Vec<SoundCue> {
    h.audio.borrow().cues.clone()
}

pub(super) fn status(h: &Harness) -> Option<&'static str> {
    board(h).status_key()
}

pub(super) fn moves_made(h: &Harness) -> usize {
    session(h).record().cursor
}

pub(super) fn pile_len(h: &Harness, pile: PileRef) -> usize {
    session(h)
        .game()
        .piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(0, |snapshot| snapshot.cards.len())
}

pub(super) fn run_len(h: &Harness, pile: PileRef) -> usize {
    session(h)
        .game()
        .piles()
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(1, max_depth)
}

pub(super) fn first_transfer(h: &Harness) -> Option<(PileRef, PileRef, u8)> {
    legal(h).into_iter().find_map(|mv| match mv {
        Move::Transfer { from, to, count } => Some((from, to, count)),
        _ => None,
    })
}

/// Picks `from` and drops on `to` with the keyboard, the way a player does.
pub(super) fn drag(h: &mut Harness, from: PileRef, to: PileRef) {
    put_cursor(h, from);
    h.press(KeyCode::Enter);
    put_cursor(h, to);
    h.press(KeyCode::Enter);
}
