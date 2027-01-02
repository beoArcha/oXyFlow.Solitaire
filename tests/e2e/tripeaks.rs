//! TriPeaks: the covered cards, the stock that is turned once, the wrap and the win, by keys and
//! by mouse.

use oxysol_core::{GameOptions, PileRef};
use oxysol_tui::crossterm::event::KeyCode;

use crate::support::board::{
    assert_header, assert_hidden, assert_now, assert_shown, cards_in, focus_pile, folder,
    open_deal, returning,
};
use crate::support::deals::Deal;
use crate::support::deals::positions::{TRIPEAKS_STOCK_OUT, TRIPEAKS_WRAP};
use crate::support::deals::wins::TRIPEAKS_WIN;
use crate::support::play::{
    Hand, NOWHERE, assert_refuses, assert_stock_shows, cards_face_up, times_shown, win,
};

/// The rows of the three peaks, from the top.
const ROWS: [u8; 4] = [3, 6, 9, 10];

/// How every face-down card of the peaks starts, however much of it the next row covers.
const FACE_DOWN_CORNER: &str = "┌·";

#[test]
fn j_tpk_01_a_covered_card_waits_until_both_cards_on_it_are_gone() {
    let deal = &TRIPEAKS_WIN;
    for hand in Hand::BOTH {
        let dealt = folder();
        let mut h = open_deal(dealt.path(), deal, returning(|_| {}), 0);
        assert_eq!(times_shown(&mut h, FACE_DOWN_CORNER), 3 + 6 + 9);
        assert_eq!(cards_face_up(&mut h), 10 + 1);
        assert_stock_shows(&mut h, 23);
        hand.refused(
            &mut h,
            deal,
            "P3.3-W",
            "× Illegal move: the card is face down.",
        );

        let half_uncovered = folder();
        let mut h = open_deal(half_uncovered.path(), deal, returning(|_| {}), 2);
        assert_hidden(&mut h, "6♣");
        hand.play(&mut h, deal, "P4.3-W");
        assert_shown(&mut h, "┌6♣");
        assert_eq!(times_shown(&mut h, FACE_DOWN_CORNER), 3 + 6 + 8);
    }
}

#[test]
fn j_tpk_01_an_ace_and_a_king_meet_unless_the_option_forbids_it() {
    let badge = "King–Ace not adjacent";
    let no_wrap = Deal {
        options: GameOptions {
            tripeaks_no_wrap: true,
            ..GameOptions::DEFAULT
        },
        ..TRIPEAKS_WRAP
    };
    for hand in Hand::BOTH {
        let dealt = folder();
        let mut h = open_deal(dealt.path(), &TRIPEAKS_WRAP, returning(|_| {}), usize::MAX);
        hand.play(&mut h, &TRIPEAKS_WRAP, "P4.2-W");
        assert_ne!(focus_pile(&mut h), Some(PileRef::Waste));
        h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(PileRef::Waste));
        assert_now(&mut h, "Now: Waste: ");
    }
    assert_refuses(&no_wrap, &[("P4.2-W", NOWHERE)]);
    let folders = [folder(), folder()];
    let mut h = open_deal(folders[0].path(), &no_wrap, returning(|_| {}), 0);
    assert_header(&mut h, badge);
    let mut h = open_deal(folders[1].path(), &TRIPEAKS_WRAP, returning(|_| {}), 0);
    assert_hidden(&mut h, badge);
}

#[test]
fn j_tpk_01_the_stock_is_turned_once() {
    let deal = &TRIPEAKS_STOCK_OUT;
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), 22);
        assert_stock_shows(&mut h, 1);
        hand.play(&mut h, deal, "S");
        assert_eq!(cards_in(&h, PileRef::Waste), 24);
        hand.refused(&mut h, deal, "S", "× Illegal move: the stock is empty.");
        hand.play(&mut h, deal, "P4.5-W");
    }
}

#[test]
fn j_tpk_01_the_last_peak_card_wins() {
    for hand in Hand::BOTH {
        let folder = folder();
        let h = win(&folder, &TRIPEAKS_WIN, hand);
        for (row, cards) in (0..).zip(ROWS) {
            for index in 0..cards {
                assert_eq!(cards_in(&h, PileRef::Pyramid { row, index }), 0);
            }
        }
    }
}
