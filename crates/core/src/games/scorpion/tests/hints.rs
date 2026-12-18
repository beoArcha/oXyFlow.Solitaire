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
fn a_king_exposing_a_face_down_card_is_hinted_onto_an_empty_column() {
    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("3C", "KH 4D");
    assert_eq!(
        game.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(0), tab(1), 2))
    );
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
