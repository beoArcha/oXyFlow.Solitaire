//! La Belle Lucie: the fans, the two redeals and the merci, by keys and by mouse.

use oxysol_core::{GameOptions, PileRef, PileSnapshot};

use crate::support::board::{
    assert_hidden, assert_now, assert_shown, cards_in, folder, open_deal, returning,
};
use crate::support::deals::Deal;
use crate::support::deals::positions::{
    BELLE_LUCIE_AFTER_MERCI, BELLE_LUCIE_BEFORE_MERCI, BELLE_LUCIE_EMPTY_FAN, BELLE_LUCIE_MERCI,
};
use crate::support::harness::{Harness, MINIMUM_SIZE, Setup, WIDE_SIZE};
use crate::support::play::{
    Hand, REJECTED, assert_refuses, assert_takes, cards_face_up, times_shown,
};

const NO_MERCI: &str = "× Illegal move: merci is unavailable.";
const NO_REDEALS: &str = "× Illegal move: no redeals left.";

/// The badge in the redeal slot while the merci is free.
const BADGE: &str = "─Merci─";

fn piles(h: &Harness) -> Vec<PileSnapshot> {
    let session = h.app.board().session().expect("a game runs");
    session.game().piles()
}

#[test]
fn j_lbl_01_all_cards_lie_face_up_in_eighteen_fans() {
    for size in [MINIMUM_SIZE, WIDE_SIZE] {
        let folder = folder();
        let setup = Setup {
            size,
            ..returning(|_| {})
        };
        let mut h = open_deal(folder.path(), &BELLE_LUCIE_EMPTY_FAN, setup, 0);
        let fans: Vec<usize> = (0..18).map(|i| cards_in(&h, PileRef::Tableau(i))).collect();
        assert_eq!(fans[..17], [3; 17]);
        assert_eq!(fans[17], 1);
        assert_eq!(cards_face_up(&mut h), 52);
        assert_shown(&mut h, "↑ 2");
        assert_shown(&mut h, "Redeals: 2");
    }
}

#[test]
fn j_lbl_01_a_card_goes_onto_the_next_one_of_its_suit_and_never_onto_an_empty_fan() {
    let deal = &BELLE_LUCIE_EMPTY_FAN;
    assert_takes(deal, &[("T4-T1", "Tableau 1: three of clubs")]);
    assert_refuses(deal, &[("T4-T2", REJECTED), ("T4-T18", REJECTED)]);
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), 0);
        hand.play(&mut h, deal, "T18-T14");
        assert_eq!(cards_in(&h, PileRef::Tableau(17)), 0);
        assert_eq!(cards_face_up(&mut h), 52);
    }
}

#[test]
fn j_lbl_01_the_fans_are_dealt_again_twice_and_undo_brings_them_back() {
    let deal = &Deal {
        options: GameOptions::DEFAULT,
        line: "",
        ..BELLE_LUCIE_MERCI
    };
    for size in [MINIMUM_SIZE, WIDE_SIZE] {
        let mut dealt = Vec::new();
        for hand in Hand::BOTH {
            let folder = folder();
            let setup = Setup {
                size,
                ..returning(|_| {})
            };
            let mut h = open_deal(folder.path(), deal, setup, 0);
            let start = piles(&h);
            hand.play(&mut h, deal, "D");
            assert_now(&mut h, "√ Fans redealt.");
            assert_shown(&mut h, "↑ 1");
            assert_shown(&mut h, "Redeals: 1");
            let first = piles(&h);
            h.type_char('u');
            assert_eq!(piles(&h), start);
            assert_shown(&mut h, "↑ 2");
            hand.play(&mut h, deal, "D");
            assert_eq!(piles(&h), first);
            hand.play(&mut h, deal, "D");
            let second = piles(&h);
            assert!(start != first && first != second && start != second);
            assert_shown(&mut h, "Redeals: 0");
            assert_hidden(&mut h, "Merci");
            hand.refused(&mut h, deal, "D", NO_REDEALS);
            assert_eq!(piles(&h), second);
            dealt.push([first, second]);
        }
        assert_eq!(dealt[0], dealt[1]);
    }
}

#[test]
fn j_lbl_01_the_merci_frees_one_buried_card_after_the_last_redeal() {
    for hand in Hand::BOTH {
        let folder = folder();
        let deal = &BELLE_LUCIE_BEFORE_MERCI;
        let mut h = open_deal(folder.path(), deal, returning(|_| {}), usize::MAX);
        assert_shown(&mut h, "Merci after redeals");
        assert_shown(&mut h, "Merci on");
        hand.refused(&mut h, deal, "T1.1-T2", NO_MERCI);
        assert_hidden(&mut h, BADGE);
        hand.play(&mut h, deal, "D");
        assert_shown(&mut h, "Merci free");
        assert_eq!(times_shown(&mut h, BADGE), 1);

        let fans = [PileRef::Tableau(0), PileRef::Tableau(1)];
        let before = fans.map(|fan| cards_in(&h, fan));
        hand.play(&mut h, deal, "T1.1-T2");
        let after = fans.map(|fan| cards_in(&h, fan));
        assert_eq!(after, [before[0] - 1, before[1] + 1]);
        assert_shown(&mut h, "Merci used");
        assert_hidden(&mut h, BADGE);
    }
    assert_refuses(
        &BELLE_LUCIE_AFTER_MERCI,
        &[("T1.1-T2", NO_MERCI), ("D", NO_REDEALS)],
    );
}

#[test]
fn j_lbl_01_without_the_option_a_buried_card_stays() {
    let deal = Deal {
        options: GameOptions::DEFAULT,
        ..BELLE_LUCIE_MERCI
    };
    assert_refuses(
        &deal,
        &[("T1.1-T2", "× Illegal move: not possible in this game.")],
    );
}
