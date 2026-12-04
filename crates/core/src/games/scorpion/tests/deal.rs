use super::*;
use crate::game::{ScorpionRules, StockStatus, Variant, deal};
use crate::test_support::{
    assert_all_face_down, assert_deck_dealt_once, assert_pile_order, assert_same_seed_same_deal,
    pile_len,
};

#[test]
fn deal_places_49_cards_in_seven_columns_and_3_in_stock() {
    for rules in [ScorpionRules::Classic, ScorpionRules::Wasp] {
        let game = Scorpion::deal(rules, 1);
        let piles = game.piles();
        assert_pile_order(
            &piles,
            &[
                PileRef::Stock,
                found(0),
                found(1),
                found(2),
                found(3),
                tab(0),
                tab(1),
                tab(2),
                tab(3),
                tab(4),
                tab(5),
                tab(6),
            ],
        );
        assert_deck_dealt_once(&piles, 52);
        assert_eq!(pile_len(&piles, PileRef::Stock), 3);
        let stock = piles.iter().find(|p| p.pile == PileRef::Stock).unwrap();
        assert_all_face_down(&stock.cards);
        for col in 0..7u8 {
            let pile = piles.iter().find(|p| p.pile == tab(col)).unwrap();
            assert_eq!(pile.cards.len(), 7);
            let down = if col < 4 { 3 } else { 0 };
            let expected: Vec<bool> = (0..7).map(|i| i >= down).collect();
            let actual: Vec<bool> = pile.cards.iter().map(|c| c.face_up).collect();
            assert_eq!(actual, expected, "{rules:?} col {col}");
        }
        assert_eq!(
            game.stock_status(),
            Some(StockStatus {
                recycles: 0,
                recycles_left: Some(0),
                deals_left: Some(1),
            })
        );
    }
}

#[test]
fn same_seed_gives_same_deal_and_classic_matches_wasp_deal() {
    for rules in [ScorpionRules::Classic, ScorpionRules::Wasp] {
        assert_same_seed_same_deal(42, |seed| deal(Variant::Scorpion(rules), seed).piles());
    }
    assert_eq!(
        Scorpion::deal(ScorpionRules::Classic, 19).piles(),
        Scorpion::deal(ScorpionRules::Wasp, 19).piles()
    );
    assert_ne!(
        Scorpion::deal(ScorpionRules::Classic, 19).piles(),
        Scorpion::deal(ScorpionRules::Classic, 20).piles()
    );
}
