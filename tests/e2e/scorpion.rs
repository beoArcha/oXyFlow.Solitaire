//! The Scorpion family: groups in any order, the three cards of the stock, the empty column, the
//! reserve of Three Blind Mice and the win, by keys and by mouse.

use oxysol_core::PileRef;

use crate::support::board::{assert_hidden, assert_shown, cards_in, folder, open_deal, returning};
use crate::support::deals::groups::{
    BLIND_MICE_EMPTY_COLUMN, BLIND_MICE_RESERVE, BLIND_MICE_SECOND_RESERVE, SCORPION_BURIED_CARD,
    SCORPION_EMPTY_COLUMN, WASP_EMPTY_COLUMN,
};
use crate::support::deals::wins::SCORPION_WIN;
use crate::support::play::{
    Hand, NOWHERE, assert_refuses, assert_stock_shows, assert_takes, cards_face_up, corners,
    times_shown, win,
};

/// The moves of `SCORPION_WIN` before the one that completes the first run.
const MOVES_BEFORE_THE_FIRST_RUN: usize = 40;

#[test]
fn j_scr_01_the_stock_deals_its_three_cards_once() {
    for deal in [&SCORPION_BURIED_CARD, &WASP_EMPTY_COLUMN] {
        for hand in Hand::BOTH {
            let folder = folder();
            let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
            assert_eq!(times_shown(&mut h, "▒ x3 ▒"), 4);
            assert_eq!(cards_face_up(&mut h), 49 - 4 * 3);
            assert_stock_shows(&mut h, 3);
            assert_shown(&mut h, "Deals left: 1");
            hand.play(&mut h, deal, "S");
            assert_shown(&mut h, "Deals left: 0");
            let columns = [0, 1, 2, 3, 4, 5, 6].map(|index| cards_in(&h, PileRef::Tableau(index)));
            assert_eq!(columns, [8, 8, 8, 7, 7, 7, 7]);
            hand.refused(&mut h, deal, "S", "× Illegal move: the stock is empty.");
        }
    }
}

#[test]
fn j_scr_01_a_card_moves_with_all_that_lies_on_it() {
    assert_takes(
        &SCORPION_BURIED_CARD,
        &[("T4-T7x4", "Tableau 7: ace of diamonds")],
    );
}

#[test]
fn j_scr_01_only_a_king_leads_a_group_onto_an_empty_column() {
    assert_takes(
        &SCORPION_EMPTY_COLUMN,
        &[("T2-T7x2", "Tableau 7: jack of spades")],
    );
    assert_refuses(
        &SCORPION_EMPTY_COLUMN,
        &[("T6-T7", NOWHERE), ("T1-T7x3", NOWHERE)],
    );
}

#[test]
fn j_scr_01_a_whole_run_leaves_and_the_fourth_one_wins() {
    for hand in Hand::BOTH {
        let first = folder();
        let deal = &SCORPION_WIN;
        let setup = returning(|_| {});
        let mut h = open_deal(first.path(), deal, setup, MOVES_BEFORE_THE_FIRST_RUN);
        let foundations = |h: &mut _| {
            let top = corners(h)[0].clone();
            top[top.len() - 4..]
                .iter()
                .filter(|label| label.starts_with('A'))
                .count()
        };
        assert_eq!(foundations(&mut h), 0);
        hand.play(&mut h, deal, "T1-T2x6");
        assert_eq!(foundations(&mut h), 1);

        let second = folder();
        let mut h = win(&second, deal, hand);
        assert_eq!(foundations(&mut h), 4);
        for foundation in 0..4 {
            assert_eq!(cards_in(&h, PileRef::Foundation(foundation)), 13);
        }
    }
}

#[test]
fn j_scr_02_wasp_fills_an_empty_column_with_any_card_or_group() {
    assert_takes(
        &WASP_EMPTY_COLUMN,
        &[
            ("T6-T7", "Tableau 7: five of spades"),
            ("T1-T7x3", "Tableau 7: five of diamonds"),
        ],
    );
}

#[test]
fn j_scr_03_three_blind_mice_has_a_reserve_and_no_stock() {
    let folder = folder();
    let deal = &BLIND_MICE_RESERVE;
    let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
    assert_eq!(corners(&mut h)[0], ["8♦", "9♥", "", "", "", ""]);
    assert_eq!(times_shown(&mut h, "▒ x3 ▒"), 3);
    assert_eq!(cards_face_up(&mut h), 52 - 3 * 3);
    assert_hidden(&mut h, "Deals left");
    let reason = "× Illegal move: not possible in this game.";
    Hand::Keys.refused(&mut h, deal, "S", reason);
}

#[test]
fn j_scr_03_both_reserve_cards_play_and_only_a_king_fills_a_column() {
    assert_takes(
        &BLIND_MICE_RESERVE,
        &[("R1-T6", "Tableau 6: eight of diamonds")],
    );
    assert_takes(
        &BLIND_MICE_SECOND_RESERVE,
        &[("R2-T2", "Tableau 2: ten of clubs")],
    );
    assert_takes(
        &BLIND_MICE_EMPTY_COLUMN,
        &[("T9-T5", "Tableau 5: king of ")],
    );
    assert_refuses(&BLIND_MICE_EMPTY_COLUMN, &[("T10-T5", NOWHERE)]);
}
