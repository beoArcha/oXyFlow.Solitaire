//! Spider: one, two and four suits, the row from the stock, the whole runs and the win, by keys
//! and by mouse.

use oxysol_core::{GameOptions, PileRef};

use crate::support::board::{assert_hidden, assert_shown, cards_in, folder, open_deal, returning};
use crate::support::deals::Deal;
use crate::support::deals::positions::{
    SPIDER_FOUR_DEAL_ON_EMPTY, SPIDER_ONE_DEAL_ON_EMPTY, SPIDER_TWO_DEAL_ON_EMPTY,
};
use crate::support::deals::wins::SPIDER_WIN;
use crate::support::harness::{Setup, WIDE_SIZE};
use crate::support::play::{Hand, assert_stock_shows, cards_face_up, corners, times_shown, win};

const COLUMNS: u8 = 10;

/// The moves of `SPIDER_WIN` before the one that completes the first run.
const MOVES_BEFORE_THE_FIRST_RUN: usize = 70;

const DEALS: [Deal; 3] = [
    SPIDER_ONE_DEAL_ON_EMPTY,
    SPIDER_TWO_DEAL_ON_EMPTY,
    SPIDER_FOUR_DEAL_ON_EMPTY,
];

fn without_option(deal: &Deal) -> Deal {
    Deal {
        options: GameOptions::DEFAULT,
        ..deal.clone()
    }
}

#[test]
fn j_spd_01_two_decks_lie_in_ten_columns_in_as_many_suits_as_the_name_says() {
    for (deal, name, absent) in [
        (&DEALS[0], "Spider, 1 suit |", &["♥", "♦", "♣"][..]),
        (&DEALS[1], "Spider, 2 suits |", &["♦", "♣"]),
        (&DEALS[2], "Spider, 4 suits |", &[]),
    ] {
        let folder = folder();
        let mut h = open_deal(folder.path(), &without_option(deal), returning(|_| {}), 0);
        assert_shown(&mut h, name);
        assert_shown(&mut h, "Deals left: 5");
        for suit in ["♠", "♥", "♦", "♣"] {
            assert_eq!(h.find(suit).is_none(), absent.contains(&suit), "{suit}");
        }
        assert_eq!(cards_face_up(&mut h), usize::from(COLUMNS));
        assert_eq!(times_shown(&mut h, "▒ x5"), 4);
        assert_eq!(times_shown(&mut h, "▒ x4"), 6);
        assert_stock_shows(&mut h, 50);
    }
}

#[test]
fn j_spd_01_an_empty_column_stops_the_row_unless_the_option_is_on() {
    for deal in DEALS {
        let without = without_option(&deal);
        for hand in Hand::BOTH {
            for (deal, dealt) in [(&without, false), (&deal, true)] {
                let folder = folder();
                let setup = Setup {
                    size: WIDE_SIZE,
                    ..returning(|_| {})
                };
                let mut h = open_deal(folder.path(), deal, setup, usize::MAX);
                let column = |h: &_, index| cards_in(h, PileRef::Tableau(index));
                let before: Vec<usize> = (0..COLUMNS).map(|index| column(&h, index)).collect();
                assert_eq!(before[4], 0);
                assert_shown(&mut h, "Deals left: 5");
                if dealt {
                    assert_shown(&mut h, "Deal with empty column");
                    hand.play(&mut h, deal, "S");
                    assert_shown(&mut h, "Deals left: 4");
                    assert_stock_shows(&mut h, 40);
                } else {
                    assert_hidden(&mut h, "Deal with empty column");
                    let reason = "× Illegal move: fill empty columns first.";
                    hand.refused(&mut h, deal, "S", reason);
                    assert_shown(&mut h, "Deals left: 5");
                    assert_stock_shows(&mut h, 50);
                }
                for (index, cards) in (0..COLUMNS).zip(before) {
                    assert_eq!(column(&h, index), cards + usize::from(dealt));
                }
            }
        }
    }
}

#[test]
fn j_spd_02_a_whole_run_leaves_for_a_foundation_by_itself() {
    for hand in Hand::BOTH {
        let folder = folder();
        let setup = returning(|_| {});
        let count = MOVES_BEFORE_THE_FIRST_RUN;
        let mut h = open_deal(folder.path(), &SPIDER_WIN, setup, count);
        assert_eq!(corners(&mut h)[0][1..], ["", "", "", "", "", "", "", ""]);
        hand.play(&mut h, &SPIDER_WIN, "T10-T3x5");
        assert_eq!(corners(&mut h)[0][1..], ["A♠", "", "", "", "", "", "", ""]);
        assert_eq!(cards_in(&h, PileRef::Foundation(0)), 13);
    }
}

#[test]
fn j_spd_02_the_eighth_run_wins() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &SPIDER_WIN, hand);
        assert_eq!(corners(&mut h)[0][1..], ["A♠"; 8]);
    }
}
