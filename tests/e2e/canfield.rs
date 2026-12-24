//! Canfield: the reserve that fills the columns, the stock, the foundations from the base rank and
//! both options, by keys and by mouse.

use oxysol_core::{GameOptions, PileRef};

use crate::support::board::{
    assert_header, assert_hidden, assert_now, assert_shown, cards_in, folder, open_deal, returning,
};
use crate::support::deals::Deal;
use crate::support::deals::positions::{
    CANFIELD_PARTIAL_MOVE, CANFIELD_RESERVE_OUT, CANFIELD_WHOLE_COLUMN,
};
use crate::support::deals::wins::CANFIELD_WIN;
use crate::support::play::{
    Hand, assert_refuses, assert_stock_shows, assert_takes, cards_face_up, corners, times_shown,
    win,
};

const RESERVE: PileRef = PileRef::Cell(0);

#[test]
fn j_cnf_01_the_stock_turns_three_cards_or_one_and_comes_round_again() {
    let draw_one = Deal {
        options: GameOptions {
            canfield_draw_one: true,
            ..GameOptions::DEFAULT
        },
        ..CANFIELD_WHOLE_COLUMN
    };
    for (deal, drawn) in [(&CANFIELD_WHOLE_COLUMN, 3), (&draw_one, 1)] {
        for hand in Hand::BOTH {
            let folder = folder();
            let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
            assert_stock_shows(&mut h, 34);
            hand.play(&mut h, deal, "S");
            assert_stock_shows(&mut h, 34 - drawn);
            assert_eq!(cards_in(&h, PileRef::Waste), drawn);
            assert_eq!(times_shown(&mut h, "Draw 1"), usize::from(drawn == 1));
        }
    }
    let turned = Deal {
        line: "S S S S S S S S S S S",
        ..CANFIELD_WHOLE_COLUMN
    };
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = open_deal(folder.path(), &turned, returning(|_| {}), usize::MAX);
        assert_stock_shows(&mut h, 1);
        assert_header(&mut h, "Stock recycles: 0");
        hand.play(&mut h, &turned, "S");
        assert_eq!(cards_in(&h, PileRef::Waste), 34);
        hand.play(&mut h, &turned, "S");
        assert_stock_shows(&mut h, 34);
        assert_header(&mut h, "Stock recycles: 1");
    }
}

#[test]
fn j_cnf_01_the_reserve_fills_an_empty_column_at_once() {
    let deal = &CANFIELD_WHOLE_COLUMN;
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
        assert_eq!(cards_face_up(&mut h), 1 + 1 + 4);
        assert_shown(&mut h, "─x13┘");
        assert_eq!(times_shown(&mut h, "│  8  │"), 3);
        assert_eq!(corners(&mut h)[0][2], "9♥");
        hand.play(&mut h, deal, "T1-T2");
        assert_now(&mut h, "Now: Tableau 2: queen of spades");
        assert_eq!(corners(&mut h)[1][0], "9♥");
        assert_shown(&mut h, "─x12┘");
        assert_eq!(cards_in(&h, RESERVE), 12);
    }
}

/// A move of `CANFIELD_RESERVE_OUT` that plays the reserve.
struct FromReserve {
    code: &'static str,
    /// The moves of the line before it.
    earlier: usize,
    /// The card that leaves and the one under it.
    cards: [&'static str; 2],
    /// Where the card goes, as the row under the board names it.
    target: &'static str,
}

#[test]
fn j_cnf_01_the_top_of_the_reserve_plays_and_uncovers_the_next_card() {
    let deal = &CANFIELD_RESERVE_OUT;
    for step in [
        FromReserve {
            code: "R1-F1",
            earlier: 2,
            cards: ["K♦", "9♣"],
            target: "Foundation 1: king of diamonds",
        },
        FromReserve {
            code: "R1-T3",
            earlier: 6,
            cards: ["4♥", "4♦"],
            target: "Tableau 3: four of hearts",
        },
    ] {
        for hand in Hand::BOTH {
            let folder = folder();
            let mut h = open_deal(folder.path(), deal, returning(|_| {}), step.earlier);
            let left = cards_in(&h, RESERVE);
            assert_eq!(corners(&mut h)[0][2], step.cards[0]);
            assert_shown(&mut h, &format!("─x{left}┘"));
            hand.play(&mut h, deal, step.code);
            assert_now(&mut h, &format!("Now: {}", step.target));
            assert_eq!(corners(&mut h)[0][2], step.cards[1]);
            assert_eq!(cards_in(&h, RESERVE), left - 1);
            assert_shown(&mut h, &format!("─x{}┘", left - 1));
        }
    }
}

#[test]
fn j_cnf_01_without_a_reserve_the_player_fills_an_empty_column() {
    assert_takes(
        &CANFIELD_RESERVE_OUT,
        &[
            ("W-T2", "Tableau 2: jack of hearts"),
            ("T1-T2x5", "Tableau 2: two of spades"),
        ],
    );
}

#[test]
fn j_cnf_01_a_part_of_a_column_moves_only_with_its_option() {
    let badge = "Part of a column";
    let whole = Deal {
        options: GameOptions::DEFAULT,
        ..CANFIELD_PARTIAL_MOVE
    };
    assert_takes(&CANFIELD_PARTIAL_MOVE, &[("T3-T4", "Tableau 4: ")]);
    assert_refuses(
        &whole,
        &[("T3-T4", "× Illegal move: not a movable sequence.")],
    );
    let folders = [folder(), folder()];
    let mut h = open_deal(
        folders[0].path(),
        &CANFIELD_PARTIAL_MOVE,
        returning(|_| {}),
        0,
    );
    assert_header(&mut h, badge);
    let mut h = open_deal(folders[1].path(), &whole, returning(|_| {}), 0);
    assert_hidden(&mut h, badge);
}

#[test]
fn j_cnf_01_the_foundations_go_round_from_the_base_rank_and_win() {
    for hand in Hand::BOTH {
        let dealt = folder();
        let mut h = open_deal(dealt.path(), &CANFIELD_WIN, returning(|_| {}), 0);
        assert_eq!(times_shown(&mut h, "│  7  │"), 3);

        let folder = folder();
        let mut h = win(&folder, &CANFIELD_WIN, hand);
        let mut last_cards = corners(&mut h)[0].split_off(3);
        last_cards.sort_unstable();
        assert_eq!(last_cards, ["6♠", "6♣", "6♥", "6♦"]);
        for foundation in 0..4 {
            assert_eq!(cards_in(&h, PileRef::Foundation(foundation)), 13);
        }
    }
}
