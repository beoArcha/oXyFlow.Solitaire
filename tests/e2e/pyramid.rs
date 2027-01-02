//! Pyramid: the pairs of thirteen, the passes through the stock and what wins under the relaxed
//! and the classic rules, by keys and by mouse.

use oxysol_core::{Move, PileRef};
use oxysol_tui::crossterm::event::KeyCode;

use crate::support::board::{
    assert_header, assert_hidden, assert_now, cards_in, click_pile, focus_pile, folder, moves,
    open_deal, returning,
};
use crate::support::deals::positions::{
    PYRAMID_CLASSIC_CARDS_LEFT, PYRAMID_CLASSIC_START, PYRAMID_CLASSIC_STOCK_OUT,
    PYRAMID_RELAXED_START, PYRAMID_RELAXED_STOCK_OUT,
};
use crate::support::deals::wins::{PYRAMID_CLASSIC_WIN, PYRAMID_RELAXED_WIN};
use crate::support::play::{Hand, assert_refuses, assert_stock_shows, cards_face_up, win};

/// The turns that empty the stock, and the one that turns the waste back.
const TURNS_OF_A_PASS: usize = 25;

/// The pile of the removed cards shows the last of them.
const TOP_REMOVED: usize = 1;

/// The last card of the pyramid.
const PEAK: PileRef = PileRef::Pyramid { row: 0, index: 0 };

#[test]
fn j_pyr_01_free_cards_leave_in_pairs_of_thirteen_and_a_king_alone() {
    for deal in [&PYRAMID_RELAXED_START, &PYRAMID_CLASSIC_START] {
        assert_refuses(
            deal,
            &[
                ("P7.6-P7.7", "× Illegal move: they do not add up to 13."),
                ("P6.1-P7.1", "× Illegal move: the card is covered."),
            ],
        );
        for hand in Hand::BOTH {
            for (code, removed, expected) in [
                (
                    "P7.2-P7.6",
                    2,
                    "√ Removed: nine of hearts (R7.2) and four of hearts (R7.6)",
                ),
                ("P7.3-", 1, "√ Removed: king of spades (Row 7, card 3)"),
            ] {
                let folder = folder();
                let setup = returning(|_| {});
                let mut h = open_deal(folder.path(), deal, setup, 0);
                let before = cards_face_up(&mut h);
                hand.play(&mut h, deal, code);
                assert_now(&mut h, expected);
                assert_eq!(cards_face_up(&mut h), before - removed + TOP_REMOVED);
                assert!(h.app.board().marks().selected.is_none());
            }
        }
    }
}

#[test]
fn j_pyr_01_a_free_card_without_a_partner_says_no_free_card_makes_thirteen() {
    for deal in [&PYRAMID_RELAXED_START, &PYRAMID_CLASSIC_START] {
        for hand in Hand::BOTH {
            let folder = folder();
            let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
            let legal = h
                .app
                .board()
                .session()
                .expect("a game runs")
                .legal_moves()
                .to_vec();
            let lonely = (0..7)
                .map(|index| PileRef::Pyramid { row: 6, index })
                .find(|pile| {
                    !legal.iter().any(|mv| {
                        matches!(mv, Move::Remove { first, second }
                            if first == pile || *second == Some(*pile))
                    })
                })
                .expect("the deal has a free card without a partner");
            match hand {
                Hand::Keys => {
                    h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(lonely));
                    h.press(KeyCode::Enter);
                }
                Hand::Mouse => click_pile(&mut h, lonely),
            }
            assert_now(&mut h, "× No free card makes 13 with this one.");
            assert_eq!(moves(&h), 0);
        }
    }
}

#[test]
fn j_pyr_01_the_stock_is_gone_through_three_times_or_once() {
    for (deal, passes) in [
        (
            &PYRAMID_RELAXED_STOCK_OUT,
            &["Pass 1 of 3", "Pass 2 of 3", "Last pass (3 of 3)"][..],
        ),
        (&PYRAMID_CLASSIC_STOCK_OUT, &["Last pass (1 of 1)"]),
    ] {
        for hand in Hand::BOTH {
            for (number, pass) in passes.iter().enumerate() {
                let folder = folder();
                let last_turn = (number + 1) * TURNS_OF_A_PASS - 2;
                let mut h = open_deal(folder.path(), deal, returning(|_| {}), last_turn);
                assert_header(&mut h, pass);
                assert_stock_shows(&mut h, 1);
                hand.turn_stock(&mut h);
                assert_eq!(cards_in(&h, PileRef::Stock), 0);
                if let Some(next) = passes.get(number + 1) {
                    hand.turn_stock(&mut h);
                    assert_eq!(cards_in(&h, PileRef::Waste), 0);
                    assert_header(&mut h, next);
                    assert_stock_shows(&mut h, 24);
                } else {
                    assert_header(&mut h, "No passes left");
                    hand.refused(&mut h, deal, "S", "× Illegal move: no passes left.");
                }
            }
        }
    }
}

#[test]
fn j_pyr_02_the_relaxed_rules_win_with_cards_left() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &PYRAMID_RELAXED_WIN, hand);
        assert_eq!(cards_in(&h, PEAK), 0);
        assert_stock_shows(&mut h, 8);
    }
}

#[test]
fn j_pyr_02_the_classic_rules_want_every_card() {
    let deal = &PYRAMID_CLASSIC_CARDS_LEFT;
    let codes: Vec<&str> = deal.line.split_whitespace().collect();
    let (last, earlier) = codes.split_last().expect("the deal has moves");
    for hand in Hand::BOTH {
        let folder = folder();
        let setup = returning(|_| {});
        let mut h = open_deal(folder.path(), deal, setup, earlier.len());
        hand.play(&mut h, deal, last);
        assert_eq!((cards_in(&h, PEAK), moves(&h)), (0, codes.len()));
        assert!(h.modal().is_none());
        assert_hidden(&mut h, "Game won");
        assert_stock_shows(&mut h, 8);
    }
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &PYRAMID_CLASSIC_WIN, hand);
        assert_eq!(cards_face_up(&mut h), TOP_REMOVED);
        assert_eq!(cards_in(&h, PileRef::Stock), 0);
    }
}
