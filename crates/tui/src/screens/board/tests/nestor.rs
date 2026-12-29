//! Board tests for Nestor: columns with the reserve above them, pairs that need not touch by key,
//! mouse and drag, its own refusals, and win / no-moves endings.

use oxysol_core::{Move, PileRef, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::mouse::pile_cell;
use super::*;
use crate::Modal;
use crate::i18n::t;
use crate::settings::Settings;
use crate::test_support::{PLAIN, TRUE_COLOR};
use crate::widgets::overlay::TextDialog;

const NESTOR: Variant = Variant::Nestor;
/// Deals an eight with no open partner on the first column, and open fives on the second column,
/// the fifth column and in the first cell.
const SEED: u64 = 12345;
const LONELY: PileRef = PileRef::Tableau(0);
const FIVE: PileRef = PileRef::Tableau(1);
const FAR_FIVE: PileRef = PileRef::Tableau(4);
const RESERVE_FIVE: PileRef = PileRef::Cell(0);

fn sized(width: u16, height: u16, ascii: bool) -> Harness {
    let caps = if ascii { PLAIN } else { TRUE_COLOR };
    let storage = MemoryStorage {
        settings: Some(Settings {
            guide_panel: true,
            moves_panel: true,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, width, height);
    h.app.apply(Effect::Start {
        variant: NESTOR,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn click_pile(h: &mut Harness, pile: PileRef) {
    let (column, row) = pile_cell(h, pile).expect("pile is drawn");
    h.click(column, row);
}

/// Plays the first legal move until none is left; the moves and whether they won.
fn first_moves(seed: u64) -> (Vec<Move>, bool) {
    let mut session = Session::new(NESTOR, seed);
    let mut played = Vec::new();
    while let Some(&mv) = session.legal_moves().first() {
        session.apply(mv).expect("a legal move");
        played.push(mv);
    }
    (played, session.game().is_won())
}

/// A board one move before the end of the first deal that ends with `won`.
fn play_to_the_end(won: bool) -> Harness {
    let (seed, played) = (0..100)
        .map(|seed| (seed, first_moves(seed)))
        .find_map(|(seed, (played, end))| (end == won).then_some((seed, played)))
        .expect("a deal with this ending");
    let (last, before) = played.split_last().expect("at least one move");
    let mut h = resumed(NESTOR, seed, before);
    let effect = h.app.board_mut().play(*last);
    h.app.apply(effect);
    h
}

#[test]
fn the_reserve_lies_above_eight_columns_and_every_column_fits_the_smallest_window() {
    for (width, height) in [(100, 30), (160, 50), (200, 60)] {
        for ascii in [false, true] {
            let h = sized(width, height, ascii);
            let slot = |pile| placed(&h).pile(pile).expect("pile is placed").slot;
            for index in 0..4 {
                assert!(slot(PileRef::Cell(index)).bottom() <= slot(LONELY).y);
            }
            for index in 0..8 {
                let column = slot(PileRef::Tableau(index));
                assert!(column.right() <= width, "column {index} at {width}");
                assert!(column.bottom() <= height, "column {index} at {height}");
            }
            assert!(placed(&h).redeal.is_none(), "there are no gaps to close");
        }
    }
}

#[test]
fn the_keyboard_removes_a_pair_that_does_not_touch() {
    for ascii in [false, true] {
        let mut h = sized(100, 30, ascii);
        put_cursor(&mut h, FIVE);
        h.press(KeyCode::Enter);
        for target in [FAR_FIVE, RESERVE_FIVE] {
            assert!(board(&h).marks().targets.contains(&target));
        }
        assert!(h.text().contains(if ascii { "*" } else { "●" }));

        put_cursor(&mut h, FAR_FIVE);
        h.press(KeyCode::Enter);
        assert_eq!(pile_len(&h, FIVE), 5);
        assert_eq!(pile_len(&h, FAR_FIVE), 5);
        assert_eq!(pile_len(&h, PileRef::Foundation(0)), 2);
        assert_eq!(status(&h), Some("board.status.removed"));

        h.type_char('u');
        assert_eq!(pile_len(&h, FIVE), 6);
        assert_eq!(pile_len(&h, PileRef::Foundation(0)), 0);
    }
}

#[test]
fn the_mouse_pairs_a_column_with_the_reserve_by_clicks_and_by_drag() {
    let mut h = sized(100, 30, false);
    click_pile(&mut h, FIVE);
    click_pile(&mut h, RESERVE_FIVE);
    assert_eq!(pile_len(&h, FIVE), 5);
    assert_eq!(pile_len(&h, RESERVE_FIVE), 0);

    h.type_char('u');
    drag(&mut h, RESERVE_FIVE, FAR_FIVE);
    assert_eq!(pile_len(&h, RESERVE_FIVE), 0);
    assert_eq!(pile_len(&h, FAR_FIVE), 5);
}

#[test]
fn refusals_say_open_and_never_touching() {
    let mut h = sized(160, 50, false);
    put_cursor(&mut h, LONELY);
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.status.no_open_same_rank"));
    assert!(h.text().contains("No open card has the same rank."));
    assert!(!board(&h).carrying());

    put_cursor(&mut h, FIVE);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, LONELY);
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.not_same_rank"));
}

#[test]
fn the_panels_name_the_goal_and_offer_no_gaps_to_close() {
    let mut h = sized(160, 50, false);
    let text = h.text();
    for row in ["Remove pairs of the same ", "rank; they need not touch."] {
        assert!(text.contains(row), "{text}");
    }
    assert!(!text.to_lowercase().contains("close gaps"), "{text}");
    h.type_char('w');
    assert_eq!(status(&h), Some("board.status.winnable_off"));
    h.type_char('h');
    assert!(board(&h).shown_hint().is_some());
}

#[test]
fn a_dead_end_and_a_win_open_their_dialogs() {
    let stuck = play_to_the_end(false);
    assert!(matches!(
        stuck.app.modal(),
        Some(Modal::Text(TextDialog::NoMoves { .. }))
    ));
    let won = play_to_the_end(true);
    assert!(matches!(won.app.modal(), Some(Modal::Win(_))));
}

#[test]
fn reserve_row_marks_first_three_reserve_cards_blocked_and_refuses_them() {
    let options = oxysol_core::GameOptions {
        nestor_reserve_row: true,
        ..oxysol_core::GameOptions::DEFAULT
    };
    let storage = MemoryStorage {
        settings: Some(Settings {
            game_options: options,
            ..Settings::for_caps(&TRUE_COLOR)
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 160, 50);
    h.app.apply(Effect::Start {
        variant: NESTOR,
        seed: Some(SEED),
        undo_allowed: true,
    });
    let text = h.text();
    assert!(
        text.contains(&*t("board.header.option.nestor_reserve_row")),
        "header badge:\n{text}"
    );
    let blocked = board(&h).marks().blocked;
    assert_eq!(
        blocked,
        vec![PileRef::Cell(0), PileRef::Cell(1), PileRef::Cell(2)]
    );

    put_cursor(&mut h, RESERVE_FIVE);
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.reserve_row_only"));
    assert_eq!(
        t("board.error.reserve_row_only").into_owned(),
        "Only the last reserve card is free."
    );
    assert!(!board(&h).carrying());

    let pick_entry = board(&h)
        .move_entries()
        .into_iter()
        .find(|entry| entry.action == crate::action::BoardInput::Nav(crate::action::Nav::Select))
        .expect("select row in possible moves");
    assert!(!pick_entry.active);
    assert_eq!(
        pick_entry.reason.as_deref(),
        Some(t("board.moves.reason.reserve_row_only").as_ref())
    );
    assert_eq!(
        t("board.moves.reason.reserve_row_only").into_owned(),
        "Only the last reserve card is free"
    );

    put_cursor(&mut h, FIVE);
    h.press(KeyCode::Enter);
    put_cursor(&mut h, RESERVE_FIVE);
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.reserve_row_only"));
}
