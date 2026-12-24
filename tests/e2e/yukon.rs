//! The Yukon family: groups in any order, the suits of each game, the stock of Australian Patience
//! and the win, by keys and by mouse.

use oxysol_core::PileRef;

use crate::support::board::{assert_now, cards_in, folder, open_deal, returning};
use crate::support::deals::groups::{
    ALASKA_SUITS, AUSTRALIAN_ACE, AUSTRALIAN_STOCK_OUT, AUSTRALIAN_WASTE, MOOSEHIDE_SUITS,
    RUSSIAN_SUITS, YUKON_BURIED_CARD, YUKON_EMPTY_COLUMN,
};
use crate::support::deals::wins::YUKON_WIN;
use crate::support::play::{
    Hand, NOWHERE, REJECTED, assert_refuses, assert_stock_shows, assert_takes, cards_face_up,
    corners, win,
};

#[test]
fn j_yuk_01_a_buried_card_moves_with_all_that_lies_on_it() {
    let deal = &YUKON_BURIED_CARD;
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
        let columns = [PileRef::Tableau(1), PileRef::Tableau(6)];
        let before = columns.map(|column| cards_in(&h, column));
        hand.play(&mut h, deal, "T2-T7x5");
        assert_now(&mut h, "Now: Tableau 7: six of spades");
        let after = columns.map(|column| cards_in(&h, column));
        assert_eq!(after, [before[0] - 5, before[1] + 5]);
    }
    assert_refuses(deal, &[("T1-T6", NOWHERE), ("T3-T6", NOWHERE)]);
}

#[test]
fn j_yuk_01_only_a_king_leads_a_group_onto_an_empty_column() {
    assert_takes(
        &YUKON_EMPTY_COLUMN,
        &[("T6-T1x2", "Tableau 1: ace of spades")],
    );
    assert_refuses(&YUKON_EMPTY_COLUMN, &[("T7-T1", NOWHERE)]);
}

#[test]
fn j_yuk_01_the_last_card_wins() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &YUKON_WIN, hand);
        let mut kings = corners(&mut h)[0].clone();
        kings.sort_unstable();
        assert_eq!(kings, ["K♠", "K♣", "K♥", "K♦"]);
        for foundation in 0..4 {
            assert_eq!(cards_in(&h, PileRef::Foundation(foundation)), 13);
        }
    }
}

#[test]
fn j_yuk_02_russian_solitaire_builds_down_in_suit() {
    assert_takes(&RUSSIAN_SUITS, &[("T1-T6", "Tableau 6: eight of spades")]);
    assert_refuses(&RUSSIAN_SUITS, &[("T2-T7x5", NOWHERE)]);
}

#[test]
fn j_yuk_03_alaska_builds_up_and_down_in_suit() {
    assert_takes(
        &ALASKA_SUITS,
        &[
            ("T1-T6", "Tableau 6: eight of spades"),
            ("T2-T3x5", "Tableau 3: six of spades"),
        ],
    );
    assert_refuses(&ALASKA_SUITS, &[("T2-T7x5", REJECTED)]);
}

#[test]
fn j_yuk_04_moosehide_builds_on_every_suit_but_its_own() {
    assert_takes(
        &MOOSEHIDE_SUITS,
        &[
            ("T2-T7x5", "Tableau 7: six of spades"),
            ("T3-T6", "Tableau 6: eight of clubs"),
        ],
    );
    assert_refuses(&MOOSEHIDE_SUITS, &[("T1-T6", NOWHERE)]);
}

#[test]
fn j_yuk_05_australian_patience_turns_its_stock_card_by_card_and_once() {
    for hand in Hand::BOTH {
        let folder = folder();
        let deal = &AUSTRALIAN_STOCK_OUT;
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
        assert_eq!(cards_face_up(&mut h), 28);
        let columns: Vec<usize> = corners(&mut h)[1..].iter().map(Vec::len).collect();
        assert_eq!(columns, [7; 4]);
        for left in (0..24).rev() {
            assert_stock_shows(&mut h, left + 1);
            hand.play(&mut h, deal, "S");
            assert_eq!(cards_in(&h, PileRef::Stock), left);
        }
        hand.refused(&mut h, deal, "S", "× Illegal move: the stock is empty.");
        assert_eq!(cards_in(&h, PileRef::Waste), 24);
    }
}

#[test]
fn j_yuk_05_the_waste_goes_onto_its_suit_or_a_foundation() {
    assert_takes(&AUSTRALIAN_WASTE, &[("W-T7", "Tableau 7: seven of spades")]);
    assert_refuses(&AUSTRALIAN_WASTE, &[("W-T1", REJECTED)]);
    for hand in Hand::BOTH {
        let folder = folder();
        let deal = &AUSTRALIAN_ACE;
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), usize::MAX);
        assert_eq!(corners(&mut h)[0][1..3], ["A♥", ""]);
        hand.play(&mut h, deal, "W-F1");
        assert_eq!(corners(&mut h)[0][1..3], ["", "A♥"]);
    }
}
