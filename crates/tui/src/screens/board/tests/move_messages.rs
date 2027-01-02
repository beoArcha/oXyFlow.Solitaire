//! Tests for detailed move, quick-move, undo and redo status messages on the board.

use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, Move, PyramidRules, Session, Variant,
};
use ratatui::crossterm::event::KeyCode;

use super::{board, hint_moves, put_cursor, resumed, session, start, status};
use crate::announce::{card_name, pile_name};
use crate::screens::board::status as board_status;
use crate::test_support::{Harness, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const PYRAMID: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const MONTE_CARLO: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);

fn event_text(h: &Harness) -> String {
    board(h)
        .event(h.now)
        .map(|event| event.text)
        .unwrap_or_default()
}

fn find_move_matching<F: Fn(Move) -> bool>(variant: Variant, pred: F) -> (u64, Vec<Move>, Move) {
    for seed in 0..40 {
        let mut s = Session::new(variant, seed);
        let mut played = Vec::new();
        for _ in 0..30 {
            if let Some(&mv) = s.legal_moves().iter().find(|&&m| pred(m)) {
                return (seed, played, mv);
            }
            let Some(hint) = s.hint() else {
                break;
            };
            if s.apply(hint).is_err() {
                break;
            }
            played.push(hint);
        }
    }
    panic!("no matching move found for {variant:?}");
}

#[test]
fn every_game_move_undo_and_redo_name_card_and_piles() {
    for variant in Variant::DEFINED {
        let (seed, prefix, mv) =
            find_move_matching(variant, |m| !matches!(m, Move::Stock | Move::Redeal));
        let mut h = resumed(variant, seed, &prefix);
        let piles_before = session(&h).game().piles();
        assert_eq!(h.app.board_mut().apply_test_move(mv), Ok(()));
        let moved_text = event_text(&h);
        match mv {
            Move::Transfer { from, to, count } => {
                let top = piles_before
                    .iter()
                    .find(|p| p.pile == from)
                    .and_then(|p| {
                        p.cards
                            .get(p.cards.len().saturating_sub(usize::from(count)))
                    })
                    .expect("source card exists");
                assert!(
                    moved_text.contains(&card_name(top.card)),
                    "{variant:?}: {moved_text}"
                );
                assert!(
                    moved_text.contains(&pile_name(variant, from)),
                    "{variant:?}: {moved_text}"
                );
                assert!(
                    moved_text.contains(&pile_name(variant, to)),
                    "{variant:?}: {moved_text}"
                );
                h.type_char('u');
                let undone_text = event_text(&h);
                assert!(
                    undone_text.contains(&card_name(top.card)),
                    "{variant:?}: {undone_text}"
                );
                let rev = format!("{} -> {}", pile_name(variant, to), pile_name(variant, from));
                assert!(undone_text.contains(&rev), "{variant:?}: {undone_text}");
                h.type_char('r');
                let redone_text = event_text(&h);
                let fwd = format!("{} -> {}", pile_name(variant, from), pile_name(variant, to));
                assert!(redone_text.contains(&fwd), "{variant:?}: {redone_text}");
            }
            Move::Extract { from, index, to } => {
                let card = piles_before
                    .iter()
                    .find(|p| p.pile == from)
                    .and_then(|p| p.cards.get(usize::from(index)))
                    .expect("extracted card exists")
                    .card;
                assert!(
                    moved_text.contains(&card_name(card)),
                    "{variant:?}: {moved_text}"
                );
                let fwd = format!("{} -> {}", pile_name(variant, from), pile_name(variant, to));
                assert!(moved_text.contains(&fwd), "{variant:?}: {moved_text}");
                h.type_char('u');
                let undone_text = event_text(&h);
                let rev = format!("{} -> {}", pile_name(variant, to), pile_name(variant, from));
                assert!(
                    undone_text.contains(&card_name(card)),
                    "{variant:?}: {undone_text}"
                );
                assert!(undone_text.contains(&rev), "{variant:?}: {undone_text}");
                h.type_char('r');
                assert!(event_text(&h).contains(&fwd), "{variant:?}");
            }
            Move::Remove { first, second } => {
                let card = piles_before
                    .iter()
                    .find(|p| p.pile == first)
                    .and_then(|p| p.cards.last())
                    .expect("removed card exists")
                    .card;
                assert!(
                    moved_text.contains(&card_name(card)),
                    "{variant:?}: {moved_text}"
                );
                assert!(
                    moved_text.contains(&pile_name(variant, first)),
                    "{variant:?}: {moved_text}"
                );
                if let Some(other) = second {
                    assert!(
                        moved_text.contains(&pile_name(variant, other)),
                        "{variant:?}: {moved_text}"
                    );
                }
                h.type_char('u');
                let undone_text = event_text(&h);
                assert!(
                    undone_text.contains(&card_name(card)),
                    "{variant:?}: {undone_text}"
                );
                h.type_char('r');
                assert!(event_text(&h).contains(&card_name(card)), "{variant:?}");
            }
            Move::Stock | Move::Redeal => unreachable!("filtered out"),
        }
    }
}

#[test]
fn quick_move_names_card_and_destination() {
    let mut h = start(KLONDIKE, 5);
    let Some(Move::Transfer { from, to, count: 1 }) = session(&h)
        .legal_moves()
        .iter()
        .copied()
        .find(|m| matches!(m, Move::Transfer { count: 1, .. }))
    else {
        panic!("expected a single-card move on seed 5");
    };
    let card = session(&h)
        .game()
        .piles()
        .iter()
        .find(|p| p.pile == from)
        .and_then(|p| p.cards.last())
        .expect("card exists")
        .card;
    put_cursor(&mut h, from);
    h.type_char('a');
    assert_eq!(status(&h), Some(board_status::MOVED));
    let text = event_text(&h);
    assert!(text.contains(&card_name(card)), "{text}");
    assert!(text.contains(&pile_name(KLONDIKE, from)), "{text}");
    assert!(text.contains(&pile_name(KLONDIKE, to)), "{text}");
}

#[test]
fn multi_card_run_move_and_undo_include_count_and_reversed_piles() {
    let (seed, prefix, mv) = find_move_matching(
        FREECELL,
        |m| matches!(m, Move::Transfer { count, .. } if count >= 2),
    );
    let Move::Transfer { from, to, count } = mv else {
        unreachable!("filtered to transfer");
    };
    let mut h = resumed(FREECELL, seed, &prefix);
    assert_eq!(h.app.board_mut().apply_test_move(mv), Ok(()));
    let moved = event_text(&h);
    assert!(moved.contains(&format!("{count} cards from")), "{moved}");
    assert!(
        moved.contains(&format!(
            "{} -> {}",
            pile_name(FREECELL, from),
            pile_name(FREECELL, to)
        )),
        "{moved}"
    );
    h.type_char('u');
    let undone = event_text(&h);
    assert!(undone.contains(&format!("{count} cards from")), "{undone}");
    assert!(
        undone.contains(&format!(
            "{} -> {}",
            pile_name(FREECELL, to),
            pile_name(FREECELL, from)
        )),
        "{undone}"
    );
}

#[test]
fn stock_and_gap_closing_keep_concise_messages() {
    let mut k = start(KLONDIKE, 5);
    k.type_char('s');
    assert_eq!(status(&k), Some(board_status::DEALT));

    let (seed, prefix, _) = find_move_matching(MONTE_CARLO, |m| m == Move::Stock);
    let mut m = resumed(MONTE_CARLO, seed, &prefix);
    m.type_char('s');
    assert_eq!(status(&m), Some(board_status::GAPS_CLOSED));
}

#[test]
fn narrow_row_uses_short_pile_names_for_move_event() {
    let mut h = Harness::with(
        crate::storage::memory::MemoryStorage::default(),
        TRUE_COLOR,
        100,
        30,
    );
    h.app.apply(crate::effect::Effect::Start {
        variant: MONTE_CARLO,
        seed: Some(1),
        undo_allowed: true,
    });
    h.lines();
    h.type_char('h');
    h.type_char('a');
    let event = board(&h).event(h.now).expect("move event present");
    assert!(
        event.text.contains("Row 1, card 4") && event.text.contains("Row 1, card 5"),
        "{}",
        event.text
    );
    assert!(
        event
            .shorter
            .iter()
            .any(|s| s.contains("R1.4") && s.contains("R1.5")),
        "{:?}",
        event.shorter
    );
    let rendered_removed = h.text();
    assert!(
        rendered_removed.contains("Now: Row 1, card 3: four of diamonds"),
        "{rendered_removed}"
    );
    assert!(
        rendered_removed.contains("R1.4") && !rendered_removed.contains("Row 1, card 4"),
        "{rendered_removed}"
    );
    h.type_char('u');
    let undone_rendered = h.text();
    assert!(
        undone_rendered.contains("R1.4") && undone_rendered.contains("R1.5"),
        "{undone_rendered}"
    );
    assert!(
        !undone_rendered.contains("Row 1, card 4") && !undone_rendered.contains("Row 1, card 5"),
        "{undone_rendered}"
    );
    assert!(
        undone_rendered.contains("Now: Row 1, card 3: four of diamonds"),
        "{undone_rendered}"
    );
}

#[test]
fn dead_end_keeps_no_moves_dialog_without_move_message() {
    let moves = hint_moves(PYRAMID, 0);
    let Some((&last, earlier)) = moves.split_last() else {
        panic!("pyramid seed 0 has moves before the dead end");
    };
    let mut h = resumed(PYRAMID, 0, earlier);
    assert!(!session(&h).legal_moves().is_empty());
    let effect = h.app.board_mut().play(last);
    assert_eq!(
        effect,
        crate::effect::Effect::Open(crate::dialog::DialogRequest::NoMoves { can_undo: true })
    );
    h.app.apply(effect);
    assert_eq!(h.app.modal(), Some(&crate::Modal::no_moves(true)));
    h.press(KeyCode::Esc);
    assert_eq!(h.app.modal(), None);
    assert!(session(&h).legal_moves().is_empty());
    assert_eq!(status(&h), None);
    assert!(board(&h).event(h.now).is_none());
}
