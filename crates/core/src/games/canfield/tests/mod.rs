use super::{COLUMNS, Canfield, FOUNDATIONS, RESERVE_CARDS};
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{Game, GameOptions, HintKnowledge, SINGLE_DECK_SIZE, Variant, deal, deal_with};
use crate::games::parts::{BaseFoundations, Reserve, Talon};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::session::Session;

fn card(id: u16, suit: Suit, rank: Rank) -> Card {
    Card {
        id: CardId(id),
        suit,
        rank,
    }
}

fn pile_cards(game: &dyn Game, target: PileRef) -> Vec<Card> {
    game.piles()
        .into_iter()
        .find(|snapshot| snapshot.pile == target)
        .map(|snapshot| snapshot.cards.into_iter().map(|tc| tc.card).collect())
        .unwrap_or_default()
}

#[test]
fn deal_places_reserve_base_foundation_columns_and_stock() {
    let game = Canfield::deal_with(42, GameOptions::DEFAULT);
    assert_eq!(pile_cards(&game, PileRef::Cell(0)).len(), RESERVE_CARDS);
    assert_eq!(pile_cards(&game, PileRef::Foundation(0)).len(), 1);
    for i in 1..FOUNDATIONS {
        assert!(pile_cards(&game, PileRef::Foundation(i as u8)).is_empty());
    }
    for i in 0..COLUMNS {
        assert_eq!(pile_cards(&game, PileRef::Tableau(i as u8)).len(), 1);
    }
    assert_eq!(pile_cards(&game, PileRef::Stock).len(), 34);
    assert!(pile_cards(&game, PileRef::Waste).is_empty());

    let total: usize = game.piles().iter().map(|p| p.cards.len()).sum();
    assert_eq!(total, usize::from(SINGLE_DECK_SIZE));
    assert_eq!(game.piles(), deal(Variant::Canfield, 42).piles());
    assert_ne!(game.piles(), deal(Variant::Canfield, 43).piles());
}

#[test]
fn base_rank_foundations_wrap_king_to_ace_and_never_give_cards_back() {
    let base_card = card(0, Suit::Hearts, Rank::Jack);
    let mut game = Canfield::from_parts(
        GameOptions::DEFAULT,
        Talon::new(Vec::new(), 3, None),
        Reserve::new(vec![card(1, Suit::Spades, Rank::Jack)]),
        BaseFoundations::with_first(base_card),
        [
            vec![card(2, Suit::Hearts, Rank::Queen)],
            vec![card(3, Suit::Hearts, Rank::King)],
            vec![card(4, Suit::Hearts, Rank::Ace)],
            vec![card(5, Suit::Clubs, Rank::Ace)],
        ],
    );

    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(3),
            to: PileRef::Foundation(1),
            count: 1,
        }),
        Err(MoveError::TargetRejects)
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Cell(0),
            to: PileRef::Foundation(1),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Foundation(0),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(1),
            to: PileRef::Foundation(0),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(2),
            to: PileRef::Foundation(0),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(pile_cards(&game, PileRef::Foundation(0)).len(), 4);
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Foundation(0),
            to: PileRef::Tableau(0),
            count: 1,
        }),
        Err(MoveError::Unsupported)
    );
}

#[test]
fn columns_wrap_king_on_ace_and_respect_whole_vs_partial_option() {
    let make = |partial: bool| {
        Canfield::from_parts(
            GameOptions {
                canfield_partial_move: partial,
                ..GameOptions::DEFAULT
            },
            Talon::new(Vec::new(), 3, None),
            Reserve::new(Vec::new()),
            BaseFoundations::with_first(card(0, Suit::Clubs, Rank::Five)),
            [
                vec![
                    card(1, Suit::Hearts, Rank::Two),
                    card(2, Suit::Spades, Rank::Ace),
                    card(3, Suit::Diamonds, Rank::King),
                ],
                vec![card(4, Suit::Clubs, Rank::Ace)],
                vec![card(5, Suit::Spades, Rank::Three)],
                vec![],
            ],
        )
    };

    let mut whole_only = make(false);
    assert_eq!(
        whole_only.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Tableau(1),
            count: 1,
        }),
        Err(MoveError::InvalidSequence)
    );
    assert_eq!(
        whole_only.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Tableau(2),
            count: 3,
        }),
        Ok(())
    );
    assert_eq!(pile_cards(&whole_only, PileRef::Tableau(2)).len(), 4);

    let mut partial = make(true);
    assert_eq!(
        partial.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Tableau(1),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(
        pile_cards(&partial, PileRef::Tableau(1)),
        vec![
            card(4, Suit::Clubs, Rank::Ace),
            card(3, Suit::Diamonds, Rank::King),
        ]
    );
    assert_eq!(
        partial.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Tableau(3),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(
        pile_cards(&partial, PileRef::Tableau(3)),
        vec![card(2, Suit::Spades, Rank::Ace)]
    );
}

#[test]
fn emptied_column_refills_immediately_from_reserve_then_allows_waste_or_column() {
    let reserve_top = card(10, Suit::Clubs, Rank::Nine);
    let waste_card = card(11, Suit::Clubs, Rank::Queen);
    let mut talon = Talon::new(vec![waste_card], 1, None);
    assert_eq!(talon.draw_or_recycle(), Ok(()));

    let mut game = Canfield::from_parts(
        GameOptions::DEFAULT,
        talon,
        Reserve::new(vec![reserve_top]),
        BaseFoundations::with_first(card(0, Suit::Spades, Rank::Five)),
        [
            vec![card(1, Suit::Spades, Rank::Six)],
            vec![card(2, Suit::Hearts, Rank::Ten)],
            vec![card(3, Suit::Clubs, Rank::Eight)],
            vec![card(4, Suit::Diamonds, Rank::Four)],
        ],
    );

    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Foundation(0),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(pile_cards(&game, PileRef::Tableau(0)), vec![reserve_top]);
    assert!(pile_cards(&game, PileRef::Cell(0)).is_empty());

    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Tableau(1),
            count: 1,
        }),
        Ok(())
    );
    assert!(pile_cards(&game, PileRef::Tableau(0)).is_empty());

    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Waste,
            to: PileRef::Tableau(0),
            count: 1,
        }),
        Ok(())
    );
    assert_eq!(pile_cards(&game, PileRef::Tableau(0)), vec![waste_card]);
}

#[test]
fn reserve_refuses_all_incoming_cards() {
    let mut game = Canfield::deal_with(7, GameOptions::DEFAULT);
    assert_eq!(
        game.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Cell(0),
            count: 1,
        }),
        Err(MoveError::TargetRejects)
    );
    let mut empty_reserve = Canfield::from_parts(
        GameOptions::DEFAULT,
        Talon::new(Vec::new(), 3, None),
        Reserve::new(Vec::new()),
        BaseFoundations::with_first(card(0, Suit::Clubs, Rank::Two)),
        [
            vec![card(1, Suit::Hearts, Rank::Three)],
            vec![],
            vec![],
            vec![],
        ],
    );
    assert_eq!(
        empty_reserve.apply(Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Cell(0),
            count: 1,
        }),
        Err(MoveError::TargetRejects)
    );
}

#[test]
fn stock_draws_three_by_default_or_one_with_option_and_recycles_without_limit() {
    let mut draw_three = Canfield::deal_with(42, GameOptions::DEFAULT);
    assert_eq!(draw_three.apply(Move::Stock), Ok(()));
    assert_eq!(pile_cards(&draw_three, PileRef::Waste).len(), 3);
    assert_eq!(pile_cards(&draw_three, PileRef::Stock).len(), 31);

    for _ in 0..11 {
        assert_eq!(draw_three.apply(Move::Stock), Ok(()));
    }
    assert!(pile_cards(&draw_three, PileRef::Stock).is_empty());
    assert_eq!(pile_cards(&draw_three, PileRef::Waste).len(), 34);

    assert_eq!(draw_three.apply(Move::Stock), Ok(()));
    assert_eq!(pile_cards(&draw_three, PileRef::Stock).len(), 34);
    assert!(pile_cards(&draw_three, PileRef::Waste).is_empty());
    assert_eq!(draw_three.stock_status().map(|s| s.recycles), Some(1));
    assert_eq!(
        draw_three.stock_status().and_then(|s| s.recycles_left),
        None
    );

    let mut draw_one = Canfield::deal_with(
        42,
        GameOptions {
            canfield_draw_one: true,
            ..GameOptions::DEFAULT
        },
    );
    assert_eq!(draw_one.apply(Move::Stock), Ok(()));
    assert_eq!(pile_cards(&draw_one, PileRef::Waste).len(), 1);
    assert_eq!(pile_cards(&draw_one, PileRef::Stock).len(), 33);
}

#[test]
fn winning_closes_the_game_and_forced_finish_completes_open_endgame() {
    let mut foundations: BaseFoundations<4> = BaseFoundations::new(Rank::Ace);
    let mut id = 0u16;
    for (suit_idx, suit) in Suit::ALL.into_iter().enumerate() {
        let limit = if suit_idx == 0 { 11 } else { 13 };
        for rank in Rank::ALL.into_iter().take(limit) {
            foundations
                .pile_mut(suit_idx)
                .unwrap()
                .push(card(id, suit, rank));
            id += 1;
        }
    }
    let queen = card(id, Suit::Clubs, Rank::Queen);
    let king = card(id + 1, Suit::Clubs, Rank::King);
    let mut game = Canfield::from_parts(
        GameOptions::DEFAULT,
        Talon::new(Vec::new(), 3, None),
        Reserve::new(vec![king]),
        foundations,
        [vec![queen], vec![], vec![], vec![]],
    );

    assert!(!game.is_won());
    let finish = game.forced_finish().expect("open endgame finishes");
    assert_eq!(finish.len(), 2);
    for mv in finish {
        assert_eq!(game.apply(mv), Ok(()));
    }
    assert!(game.is_won());
    assert!(game.legal_moves().is_empty());
    assert_eq!(game.hint(HintKnowledge::DEFAULT), None);
    assert_eq!(game.forced_finish(), None);
    assert_eq!(game.apply(Move::Stock), Err(MoveError::Unsupported));
}

#[test]
fn session_round_trips_variant_and_both_options_through_json() {
    let options = GameOptions {
        canfield_draw_one: true,
        canfield_partial_move: true,
        ..GameOptions::DEFAULT
    };
    let mut session = Session::with_options(Variant::Canfield, 42, options);
    assert_eq!(session.apply(Move::Stock), Ok(()));
    assert_eq!(session.game().piles(), {
        let mut direct = deal_with(Variant::Canfield, 42, options);
        assert_eq!(direct.apply(Move::Stock), Ok(()));
        direct.piles()
    });

    let json = serde_json::to_string(&session.record()).expect("record serializes");
    assert!(json.contains(r#""canfield""#));
    assert!(json.contains(r#""canfield_draw_one":true"#));
    assert!(json.contains(r#""canfield_partial_move":true"#));

    let restored = Session::restore(serde_json::from_str(&json).expect("record parses"))
        .expect("record restores");
    assert_eq!(restored.variant(), Variant::Canfield);
    assert_eq!(restored.options(), options);
    assert_eq!(restored.game().piles(), session.game().piles());
}
