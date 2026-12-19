use super::*;
use crate::game::ScorpionRules;

#[test]
fn moving_a_whole_column_starting_with_a_king_to_an_empty_column_is_never_hinted() {
    for rules in FAMILY {
        let mut lone_king = table(rules);
        lone_king.columns[0] = column("", "KH");
        assert!(
            lone_king
                .legal_moves()
                .contains(&transfer(tab(0), tab(1), 1))
        );
        assert_eq!(lone_king.hint(HintKnowledge::DEFAULT), None, "{rules:?}");

        let mut king_group = table(rules);
        king_group.columns[0] = column("", "KH 4D");
        assert!(
            king_group
                .legal_moves()
                .contains(&transfer(tab(0), tab(1), 2))
        );
        assert_ne!(
            king_group.hint(HintKnowledge::DEFAULT),
            Some(transfer(tab(0), tab(1), 2)),
            "{rules:?}"
        );
    }
    let mut classic = table(ScorpionRules::Classic);
    classic.columns[0] = column("", "KH 4D");
    assert_eq!(classic.hint(HintKnowledge::DEFAULT), None);
}

#[test]
fn look_ahead_does_not_offer_a_whole_column_swap_for_the_stock_deal() {
    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("", "9S");
    game.columns[1] = column("", "9H");
    game.columns[5] = column("", "KH QH");
    game.stock = cards("10H 3C 8S");
    assert!(game.legal_moves().contains(&transfer(tab(5), tab(2), 2)));
    assert!(
        !game
            .hint_candidates(HintKnowledge::DEFAULT)
            .contains(&transfer(tab(5), tab(2), 2))
    );
}

#[test]
fn a_king_exposing_a_face_down_card_is_hinted_onto_an_empty_column() {
    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("3C", "KH 4D");
    assert_eq!(
        game.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(0), tab(1), 2))
    );
}

#[test]
fn the_stock_deal_is_last_even_when_look_ahead_prefers_it() {
    let mut game = table(ScorpionRules::Wasp);
    game.columns[0] = column("", "6H");
    game.columns[1] = column("", "7C 5C");
    game.stock = cards("5H");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn following_the_hints_never_repeats_a_position() {
    for rules in FAMILY {
        for seed in 0..30 {
            let mut game = Scorpion::deal(rules, seed);
            let mut seen = vec![game.piles()];
            while let Some(hint) = game.hint(HintKnowledge::DEFAULT) {
                assert_eq!(game.apply(hint), Ok(()), "{rules:?} seed {seed}: {hint:?}");
                let piles = game.piles();
                assert!(!seen.contains(&piles), "{rules:?} seed {seed}: repeated");
                seen.push(piles);
            }
        }
    }
}
