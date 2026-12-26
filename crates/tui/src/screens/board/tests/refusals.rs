//! The reason of every refusal in Possible moves: the engine's own error for each kind of move, the
//! labels Pyramid's guide and `Do:` row give its pick, the status on Enter that names the same
//! reason, and the one `Turn stock` row of the stock.

use oxysol_core::{
    DrawCount, FreeCellRules, Move, MoveError, PileRef, PyramidRules, Variant, YukonRules,
};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::board_entries::Reason;
use crate::i18n::t;
use crate::screens::board::cursor::Cursor;
use crate::screens::board::moves_reasons::reason_key;
use crate::widgets::moves::MoveEntry;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const PYRAMID: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const SEED: u64 = 5;

fn at(h: &mut Harness, pile: PileRef, depth: usize) {
    h.app.board_mut().cursor = Cursor { pile, depth };
}

fn entry(h: &Harness, action: impl Into<BoardInput>) -> Option<MoveEntry> {
    let action = action.into();
    board(h)
        .move_entries()
        .into_iter()
        .find(|entry| entry.action == action)
}

fn select_reason(h: &Harness) -> Option<String> {
    entry(h, Nav::Select).and_then(|entry| entry.reason)
}

#[test]
fn every_move_error_has_a_reason_text() {
    let pile = PileRef::Waste;
    let expected = [
        (MoveError::Unsupported, "Not possible now"),
        (MoveError::NoSuchPile(pile), "Not possible now"),
        (MoveError::EmptySource(pile), "No cards here"),
        (MoveError::FaceDown, "The card is face down"),
        (MoveError::InvalidSequence, "Not a movable run"),
        (MoveError::TargetRejects, "This pile does not accept it"),
        (MoveError::StockEmpty, "Nothing to turn over"),
        (MoveError::EmptyColumnBlocksDeal, "Fill empty columns first"),
        (MoveError::PassesExhausted, "No passes left"),
        (
            MoveError::CountOutOfRange { count: 3 },
            "Too many cards to move",
        ),
        (MoveError::NotEnoughSpace, "Not enough free space"),
        (MoveError::NotAPair, "They do not add up to 13"),
        (MoveError::Blocked, "The card is covered"),
    ];
    let _h = start(KLONDIKE, SEED);
    for (error, text) in expected {
        let reason = Reason::of_error(&error);
        assert_eq!(t(reason_key(reason)), text, "{error:?}");
    }
}

#[test]
fn a_card_with_no_target_is_not_an_empty_pile() {
    let mut h = start(KLONDIKE, SEED);
    at(&mut h, PileRef::Tableau(0), 1);
    assert_eq!(
        select_reason(&h).as_deref(),
        Some("No target for this card")
    );
    at(&mut h, PileRef::Waste, 1);
    assert_eq!(select_reason(&h).as_deref(), Some("No cards here"));
    at(&mut h, PileRef::Tableau(1), 2);
    assert_eq!(select_reason(&h).as_deref(), Some("The card is face down"));
}

#[test]
fn pyramid_names_its_own_labels_and_its_own_refusals() {
    let mut h = start(PYRAMID, SEED);
    let select = entry(&h, Nav::Select).expect("Pyramid lists a pick");
    assert_eq!(select.label, "Pick");
    at(&mut h, PileRef::Pyramid { row: 0, index: 0 }, 1);
    assert_eq!(select_reason(&h).as_deref(), Some("The card is covered"));
    at(&mut h, PileRef::Pyramid { row: 6, index: 0 }, 1);
    assert_eq!(select_reason(&h).as_deref(), Some("No free card makes 13"));
}

#[test]
fn pyramid_says_no_passes_left_after_the_last_pass() {
    let mut h = start(PYRAMID, SEED);
    while legal(&h).contains(&Move::Stock) {
        h.type_char('s');
    }
    h.type_char('s');
    assert_eq!(status(&h), Some("board.error.passes_exhausted"));
    assert!(
        h.text().contains("Illegal move: no passes left."),
        "{}",
        h.text()
    );
    at(&mut h, PileRef::Stock, 1);
    assert_eq!(
        entry(&h, BoardCommand::Stock)
            .and_then(|entry| entry.reason)
            .as_deref(),
        Some("No passes left")
    );
}

#[test]
fn a_blocked_single_pass_stock_says_the_stock_is_empty() {
    for variant in [
        Variant::Golf,
        Variant::TriPeaks,
        Variant::Yukon(YukonRules::Australian),
    ] {
        let mut h = start(variant, SEED);
        while legal(&h).contains(&Move::Stock) {
            h.type_char('s');
        }
        h.type_char('s');
        assert_eq!(status(&h), Some("board.error.stock_empty"), "{variant:?}");
        assert!(
            h.text().contains("Illegal move: the stock is empty."),
            "{variant:?}: {}",
            h.text()
        );
        at(&mut h, PileRef::Stock, 1);
        assert_eq!(
            entry(&h, BoardCommand::Stock)
                .and_then(|entry| entry.reason)
                .as_deref(),
            Some("Nothing to turn over"),
            "{variant:?}"
        );
    }
}

#[test]
fn the_stock_is_one_row_and_never_two() {
    let mut h = start(KLONDIKE, SEED);
    at(&mut h, PileRef::Stock, 1);
    let labels: Vec<String> = board(&h)
        .move_entries()
        .into_iter()
        .map(|entry| entry.label)
        .collect();
    assert_eq!(
        labels.iter().filter(|label| *label == "Turn stock").count(),
        1,
        "{labels:?}"
    );
    assert!(!labels.iter().any(|label| label == "Pick up"), "{labels:?}");
    h.press(KeyCode::Enter);
    assert_eq!(pile_len(&h, PileRef::Waste), 1);
}

#[test]
fn freecell_names_the_run_that_has_no_room() {
    const MOVES: [Move; 12] = [
        Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Cell(0),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Cell(1),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(7),
            to: PileRef::Tableau(0),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(3),
            to: PileRef::Tableau(7),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(3),
            to: PileRef::Tableau(5),
            count: 2,
        },
        Move::Transfer {
            from: PileRef::Tableau(7),
            to: PileRef::Tableau(3),
            count: 2,
        },
        Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Cell(2),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Foundation(0),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(1),
            to: PileRef::Foundation(0),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(6),
            to: PileRef::Tableau(1),
            count: 1,
        },
        Move::Transfer {
            from: PileRef::Tableau(7),
            to: PileRef::Tableau(6),
            count: 2,
        },
        Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Cell(3),
            count: 1,
        },
    ];
    let mut h = resumed(FREECELL, 1, &MOVES);
    at(&mut h, PileRef::Tableau(3), 2);
    assert_eq!(select_reason(&h).as_deref(), Some("Not enough free space"));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.not_enough_space"));
    at(&mut h, PileRef::Tableau(0), 2);
    assert_eq!(
        select_reason(&h).as_deref(),
        Some("No target for this card")
    );
    at(&mut h, PileRef::Tableau(0), 3);
    assert_eq!(select_reason(&h).as_deref(), Some("Not a movable run"));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.invalid_sequence"));
}

#[test]
fn a_group_no_column_takes_is_not_too_many_cards() {
    let onto = |from, to| Move::Transfer {
        from: PileRef::Tableau(from),
        to: PileRef::Tableau(to),
        count: 1,
    };
    let russian = Variant::Yukon(YukonRules::Russian);
    for (variant, seed, moves, column, depth) in [
        (russian, 0, vec![], 1, 5),
        (KLONDIKE, 1, vec![onto(0, 6)], 6, 2),
        (Variant::Canfield, 0, vec![onto(0, 1)], 1, 2),
    ] {
        let mut h = resumed(variant, seed, &moves);
        at(&mut h, PileRef::Tableau(column), depth);
        let reason = select_reason(&h);
        assert_eq!(
            reason.as_deref(),
            Some("No target for this card"),
            "{variant:?}"
        );
        h.press(KeyCode::Enter);
        assert_eq!(status(&h), Some("board.status.no_targets"), "{variant:?}");
    }
}

#[test]
fn a_group_of_golf_is_too_many_cards_for_the_waste() {
    let mut h = start(Variant::Golf, 0);
    at(&mut h, PileRef::Tableau(0), 2);
    assert_eq!(select_reason(&h).as_deref(), Some("Too many cards to move"));
    h.press(KeyCode::Enter);
    assert_eq!(status(&h), Some("board.error.count_out_of_range"));
}

fn do_texts(h: &Harness) -> Vec<String> {
    board(h)
        .guidance()
        .expect("board has guidance")
        .possible
        .into_iter()
        .map(|part| part.text)
        .collect()
}

#[test]
fn pyramid_do_row_picks_and_removes_instead_of_picking_up_and_dropping() {
    let (mut h, first) = (1..100)
        .find_map(|seed| {
            let h = start(PYRAMID, seed);
            let first = legal(&h).into_iter().find_map(|mv| {
                if let Move::Remove {
                    first: first @ PileRef::Pyramid { .. },
                    second: Some(_),
                } = mv
                {
                    Some(first)
                } else {
                    None
                }
            })?;
            Some((h, first))
        })
        .expect("some deal opens with a pair in the pyramid");
    at(&mut h, first, 1);
    let browsing = do_texts(&h);
    assert!(
        browsing.iter().any(|text| text.ends_with(": pick")),
        "{browsing:?}"
    );
    assert!(
        !browsing.iter().any(|text| text.ends_with("pick up")),
        "{browsing:?}"
    );
    h.press(KeyCode::Enter);
    let carrying = do_texts(&h);
    assert!(
        carrying.iter().any(|text| text.ends_with(": remove")),
        "{carrying:?}"
    );
    assert!(
        !carrying.iter().any(|text| text.ends_with(": drop")),
        "{carrying:?}"
    );
}
