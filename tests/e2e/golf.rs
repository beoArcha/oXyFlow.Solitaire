//! Golf: the deal, the stock that is turned once, the two options about the king and the win, by
//! keys and by mouse.

use oxysol_core::{GameOptions, PileRef};
use oxysol_tui::Modal;
use oxysol_tui::crossterm::event::KeyCode;

use crate::support::board::{
    assert_header, assert_hidden, assert_now, cards_in, focus_pile, folder, open_deal, returning,
};
use crate::support::deals::Deal;
use crate::support::deals::positions::{GOLF_NO_MOVES, GOLF_QUEEN_ON_KING, GOLF_WRAP};
use crate::support::deals::wins::GOLF_WIN;
use crate::support::play::{
    Hand, NOWHERE, assert_refuses, assert_stock_shows, cards_face_up, corners, win,
};

const COLUMNS: [u8; 7] = [0, 1, 2, 3, 4, 5, 6];

#[test]
fn j_glf_01_the_stock_is_turned_card_by_card_and_once() {
    let deal = &GOLF_NO_MOVES;
    for hand in Hand::BOTH {
        let dealt = folder();
        let mut h = open_deal(dealt.path(), deal, returning(|_| {}), 0);
        let rows: Vec<usize> = corners(&mut h)[1..].iter().map(Vec::len).collect();
        assert_eq!(rows, [7; 5]);
        assert_eq!(cards_face_up(&mut h), 36);
        assert_stock_shows(&mut h, 16);
        hand.play(&mut h, deal, "S");
        assert_stock_shows(&mut h, 15);
        assert_eq!(cards_in(&h, PileRef::Waste), 2);

        let last_card = folder();
        let mut h = open_deal(last_card.path(), deal, returning(|_| {}), 15);
        assert_stock_shows(&mut h, 1);
        hand.play(&mut h, deal, "S");
        assert_eq!(h.modal(), Some(&Modal::no_moves(true)));
        h.press(KeyCode::Esc);
        assert!(h.modal().is_none());
        hand.refused(&mut h, deal, "S", "× Illegal move: the stock is empty.");
        assert_eq!(cards_in(&h, PileRef::Waste), 17);
    }
}

fn assert_plays_to_waste(deal: &Deal, code: &str, waste_now: &str) {
    for hand in Hand::BOTH {
        let dealt = folder();
        let mut h = open_deal(dealt.path(), deal, returning(|_| {}), usize::MAX);
        hand.play(&mut h, deal, code);
        assert_ne!(focus_pile(&mut h), Some(PileRef::Waste));
        h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(PileRef::Waste));
        assert_now(&mut h, &format!("Now: {waste_now}"));
    }
}

#[test]
fn j_glf_01_the_wrap_lets_an_ace_onto_a_king() {
    let badge = "King–Ace adjacent";
    let plain = Deal {
        options: GameOptions::DEFAULT,
        ..GOLF_WRAP
    };
    assert_plays_to_waste(&GOLF_WRAP, "T4-W", "Waste: ace of diamonds");
    assert_refuses(&GOLF_WRAP, &[("T1-W", NOWHERE)]);
    assert_refuses(&plain, &[("T4-W", NOWHERE)]);
    let folders = [folder(), folder()];
    let mut h = open_deal(folders[0].path(), &GOLF_WRAP, returning(|_| {}), 0);
    assert_header(&mut h, badge);
    let mut h = open_deal(folders[1].path(), &plain, returning(|_| {}), 0);
    assert_hidden(&mut h, badge);
}

#[test]
fn j_glf_01_a_queen_goes_onto_a_king_unless_the_king_stops() {
    let badge = "Nothing on a King";
    let stops = Deal {
        options: GameOptions {
            golf_king_stops: true,
            ..GameOptions::DEFAULT
        },
        ..GOLF_QUEEN_ON_KING
    };
    assert_plays_to_waste(&GOLF_QUEEN_ON_KING, "T2-W", "Waste: queen of");
    assert_refuses(&stops, &[("T2-W", NOWHERE)]);
    let folders = [folder(), folder()];
    let mut h = open_deal(folders[0].path(), &stops, returning(|_| {}), 0);
    assert_header(&mut h, badge);
    let mut h = open_deal(folders[1].path(), &GOLF_QUEEN_ON_KING, returning(|_| {}), 0);
    assert_hidden(&mut h, badge);
}

#[test]
fn j_glf_01_the_last_column_card_wins_with_cards_left_in_the_stock() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &GOLF_WIN, hand);
        assert_eq!(COLUMNS.map(|c| cards_in(&h, PileRef::Tableau(c))), [0; 7]);
        assert_stock_shows(&mut h, 5);
    }
}
