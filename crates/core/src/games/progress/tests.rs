use super::*;
use crate::card::{Card, CardId, Rank, Suit};
use crate::deal;
use crate::game::{HintKnowledge, Variant};

fn table_card(rank: Rank, suit: Suit, face_up: bool) -> TableCard {
    TableCard {
        card: Card {
            id: CardId(0),
            suit,
            rank,
        },
        face_up,
    }
}

fn pile(pile: PileRef, cards: Vec<TableCard>) -> PileSnapshot {
    PileSnapshot { pile, cards }
}

#[test]
fn default_knowledge_is_the_players_with_three_stock_cards() {
    assert_eq!(HintKnowledge::default(), HintKnowledge::DEFAULT);
    assert_eq!(
        HintKnowledge::DEFAULT,
        HintKnowledge::Player { stock_memory: 3 }
    );
}

#[test]
fn a_card_home_outweighs_everything_and_a_hidden_card_costs() {
    let home = [pile(
        PileRef::Foundation(0),
        vec![table_card(Rank::Ace, Suit::Spades, true)],
    )];
    let hidden = [pile(
        PileRef::Tableau(0),
        vec![table_card(Rank::Two, Suit::Spades, false)],
    )];
    assert_eq!(score(&home), HOME);
    assert_eq!(score(&hidden), -HIDDEN);
    assert_eq!(
        score(&[pile(PileRef::Tableau(0), Vec::new())]),
        EMPTY_COLUMN
    );
}

#[test]
fn a_link_counts_more_in_suit() {
    let linked = |suit| {
        pile(
            PileRef::Tableau(0),
            vec![
                table_card(Rank::Three, Suit::Spades, true),
                table_card(Rank::Two, suit, true),
            ],
        )
    };
    assert_eq!(score(&[linked(Suit::Hearts)]), LINKED);
    assert_eq!(score(&[linked(Suit::Spades)]), LINKED + SAME_SUIT);
}

#[test]
fn the_stock_and_face_down_cards_are_unseen() {
    let piles = [
        pile(
            PileRef::Stock,
            vec![table_card(Rank::Four, Suit::Clubs, false); 3],
        ),
        pile(
            PileRef::Tableau(0),
            vec![
                table_card(Rank::Five, Suit::Clubs, false),
                table_card(Rank::Six, Suit::Clubs, true),
            ],
        ),
    ];
    assert_eq!(unseen(&piles), 4);
}

#[test]
fn the_same_table_up_to_column_order_ignores_the_column_order() {
    let card = |id, suit, rank| TableCard {
        card: Card {
            id: CardId(id),
            suit,
            rank,
        },
        face_up: true,
    };
    let first = [
        pile(PileRef::Tableau(0), vec![card(1, Suit::Spades, Rank::King)]),
        pile(
            PileRef::Tableau(1),
            vec![card(2, Suit::Hearts, Rank::Queen)],
        ),
        pile(PileRef::Stock, vec![card(3, Suit::Clubs, Rank::Two)]),
    ];
    let swapped = [
        pile(
            PileRef::Tableau(0),
            vec![card(2, Suit::Hearts, Rank::Queen)],
        ),
        pile(PileRef::Tableau(1), vec![card(1, Suit::Spades, Rank::King)]),
        pile(PileRef::Stock, vec![card(3, Suit::Clubs, Rank::Two)]),
    ];
    let other_stock = [
        pile(PileRef::Tableau(0), vec![card(1, Suit::Spades, Rank::King)]),
        pile(
            PileRef::Tableau(1),
            vec![card(2, Suit::Hearts, Rank::Queen)],
        ),
        pile(PileRef::Stock, vec![card(4, Suit::Clubs, Rank::Three)]),
    ];
    assert!(same_table_up_to_columns(&first, &swapped));
    assert!(!same_table_up_to_columns(&first, &other_stock));
}

#[test]
fn rules_knowledge_ranks_every_hint_like_the_players_knowledge() {
    for variant in Variant::ALL {
        for seed in 0..5 {
            let game = deal(variant, seed);
            assert_eq!(
                game.hint_candidates(HintKnowledge::Rules),
                game.hint_candidates(HintKnowledge::DEFAULT),
                "{variant:?} {seed}"
            );
        }
    }
}

#[test]
fn every_hint_is_a_legal_move_in_every_variant() {
    for variant in Variant::ALL {
        for seed in 0..5 {
            let mut game = deal(variant, seed);
            for _ in 0..40 {
                let Some(mv) = game.hint(HintKnowledge::DEFAULT) else {
                    break;
                };
                assert!(
                    game.legal_moves().contains(&mv),
                    "{variant:?} {seed} {mv:?}"
                );
                assert_eq!(game.apply(mv), Ok(()), "{variant:?} {seed} {mv:?}");
            }
        }
    }
}

#[test]
fn every_candidate_is_legal_and_unique_and_the_first_is_the_hint() {
    for variant in Variant::ALL {
        for seed in 0..5 {
            let mut game = deal(variant, seed);
            for _ in 0..40 {
                let legal = game.legal_moves();
                let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
                for (index, mv) in candidates.iter().enumerate() {
                    assert!(
                        legal.contains(mv),
                        "{variant:?} {seed}: {mv:?} is not legal"
                    );
                    assert!(
                        !candidates[..index].contains(mv),
                        "{variant:?} {seed}: {mv:?} appears twice"
                    );
                }
                assert_eq!(
                    candidates.first().copied(),
                    game.hint(HintKnowledge::DEFAULT),
                    "{variant:?} {seed}"
                );
                let Some(mv) = game.hint(HintKnowledge::DEFAULT) else {
                    break;
                };
                assert_eq!(game.apply(mv), Ok(()), "{variant:?} {seed} {mv:?}");
            }
        }
    }
}

#[test]
fn a_fork_takes_a_move_on_its_own() {
    for variant in Variant::ALL {
        let original = deal(variant, 3);
        let mut copy = original.fork();
        assert_eq!(copy.piles(), original.piles(), "{variant:?}");
        let Some(mv) = original.legal_moves().into_iter().next() else {
            continue;
        };
        assert_eq!(copy.apply(mv), Ok(()), "{variant:?} {mv:?}");
        assert_ne!(copy.piles(), original.piles(), "{variant:?} {mv:?}");
    }
}
