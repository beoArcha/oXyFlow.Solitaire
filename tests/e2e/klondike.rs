//! Klondike: one or three cards from the stock, the passes through it, the empty column and the
//! win, by keys and by mouse.

use oxysol_core::{GameOptions, PileRef, StockPasses};

use crate::support::board::{
    assert_hidden, assert_now, assert_shown, cards_in, folder, moves, open_deal, returning,
};
use crate::support::deals::Deal;
use crate::support::deals::positions::{
    KLONDIKE_ANY_ON_EMPTY, KLONDIKE_DRAW_THREE, KLONDIKE_EMPTY_COLUMN,
};
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::{Harness, STANDARD_SIZE, Setup};
use crate::support::play::{
    Hand, NOWHERE, assert_refuses, assert_stock_shows, assert_takes, corners, win,
};

/// The turns that empty the stock of 24 cards.
const TURNS_OF_ONE: usize = 24;
const TURNS_OF_THREE: usize = 8;

const NO_PASSES: &str = "× Illegal move: no passes left.";

/// `deal` as dealt, with a limit of `passes` through the stock.
fn with_passes(deal: Deal, passes: StockPasses) -> Deal {
    Deal {
        options: GameOptions {
            klondike_passes: passes,
            ..GameOptions::DEFAULT
        },
        ..deal
    }
}

/// Opens `deal` before its first move, with room for every fact about the game.
fn as_dealt(folder: &tempfile::TempDir, deal: &Deal) -> Harness {
    let setup = Setup {
        size: STANDARD_SIZE,
        ..returning(|_| {})
    };
    open_deal(folder.path(), deal, setup, 0)
}

fn turn(h: &mut Harness, hand: Hand, times: usize) {
    for _ in 0..times {
        hand.turn_stock(h);
        assert!(h.modal().is_none());
    }
}

#[test]
fn j_klo_01_draw_one_turns_one_card() {
    for hand in Hand::BOTH {
        let folder = folder();
        let setup = returning(|_| {});
        let mut h = open_deal(folder.path(), &KLONDIKE_EMPTY_COLUMN, setup, 0);
        assert_stock_shows(&mut h, 24);
        for turned in 1..=2 {
            hand.turn_stock(&mut h);
            assert_eq!(cards_in(&h, PileRef::Waste), turned);
            assert_stock_shows(&mut h, TURNS_OF_ONE - turned);
        }
    }
}

#[test]
fn j_klo_01_draw_three_fans_three_cards_and_the_last_one_is_played() {
    for hand in Hand::BOTH {
        let folder = folder();
        let setup = returning(|_| {});
        let mut h = open_deal(folder.path(), &KLONDIKE_DRAW_THREE, setup, 0);
        hand.turn_stock(&mut h);
        assert_stock_shows(&mut h, 21);
        assert_eq!(corners(&mut h)[0][1..4], ["K♣", "7♥", "Q♣"]);
        hand.play(&mut h, &KLONDIKE_DRAW_THREE, "W-T1");
        assert_now(&mut h, "Now: Tableau 1: queen of clubs");
        assert_eq!(corners(&mut h)[0][1..3], ["K♣", "7♥"]);
    }
}

#[test]
fn j_klo_01_the_passes_end_when_the_option_says_so() {
    let three = with_passes(KLONDIKE_DRAW_THREE, StockPasses::Three);
    let one = with_passes(KLONDIKE_EMPTY_COLUMN, StockPasses::One);
    let limits = [
        (
            three,
            "3 stock passes",
            TURNS_OF_THREE,
            &["Pass 1 of 3", "Pass 2 of 3", "Last pass (3 of 3)"][..],
        ),
        (one, "1 stock pass", TURNS_OF_ONE, &["Last pass (1 of 1)"]),
    ];
    for (deal, badge, turns, passes) in limits {
        for hand in Hand::BOTH {
            let folder = folder();
            let mut h = as_dealt(&folder, &deal);
            assert_shown(&mut h, badge);
            for (number, pass) in passes.iter().enumerate() {
                if number > 0 {
                    turn(&mut h, hand, 1);
                    assert_eq!(cards_in(&h, PileRef::Waste), 0);
                }
                assert_shown(&mut h, pass);
                assert_stock_shows(&mut h, 24);
                turn(&mut h, hand, turns);
                assert_eq!(cards_in(&h, PileRef::Stock), 0);
            }
            assert_shown(&mut h, "No passes left");
            let before = moves(&h);
            hand.turn_stock(&mut h);
            assert_now(&mut h, NO_PASSES);
            assert_eq!(moves(&h), before);
        }
    }
}

#[test]
fn j_klo_01_without_a_limit_the_stock_comes_back_every_time() {
    let folder = folder();
    let mut h = as_dealt(
        &folder,
        &with_passes(KLONDIKE_DRAW_THREE, StockPasses::Unlimited),
    );
    assert_hidden(&mut h, "stock pass");
    for recycles in 0..=3 {
        assert_shown(&mut h, &format!("Stock recycles: {recycles}"));
        turn(&mut h, Hand::Keys, TURNS_OF_THREE + 1);
        assert_stock_shows(&mut h, 24);
    }
}

#[test]
fn j_klo_01_only_a_king_goes_onto_an_empty_column() {
    assert_takes(
        &KLONDIKE_EMPTY_COLUMN,
        &[("T2-T1", "Tableau 1: king of hearts")],
    );
    assert_refuses(&KLONDIKE_EMPTY_COLUMN, &[("T7-T1", NOWHERE)]);
}

#[test]
fn j_klo_01_with_the_option_any_card_goes_onto_an_empty_column() {
    assert_takes(
        &KLONDIKE_ANY_ON_EMPTY,
        &[("T3-T1", "Tableau 1: five of spades")],
    );
    let without = Deal {
        options: GameOptions::DEFAULT,
        ..KLONDIKE_ANY_ON_EMPTY
    };
    assert_refuses(&without, &[("T3-T1", NOWHERE)]);
}

#[test]
fn j_klo_02_the_last_card_wins_with_four_full_foundations() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &KLONDIKE_WIN, hand);
        let mut kings = corners(&mut h)[0][2..].to_vec();
        kings.sort_unstable();
        assert_eq!(kings, ["K♠", "K♣", "K♥", "K♦"]);
        for foundation in 0..4 {
            assert_eq!(cards_in(&h, PileRef::Foundation(foundation)), 13);
        }
    }
}
