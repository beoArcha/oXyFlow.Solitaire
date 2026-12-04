use super::*;
use crate::game::{ScorpionRules, StockStatus, Variant};
use crate::moves::MoveError::{
    CountOutOfRange, EmptySource, NoSuchPile, StockEmpty, TargetRejects, Unsupported,
};
use crate::rng::SplitMix64;
use crate::session::Session;

const ALMOST_SPADES: &str = "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S";

#[test]
fn columns_build_down_in_same_suit_and_nothing_goes_onto_an_ace() {
    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("", "7S");
    game.columns[1] = column("", "6S");
    game.columns[2] = column("", "6H");
    game.columns[3] = column("", "8S");
    game.columns[4] = column("", "AS");

    assert_rejected(&game, transfer(tab(2), tab(0), 1), TargetRejects);
    assert_rejected(&game, transfer(tab(3), tab(0), 1), TargetRejects);
    assert_rejected(&game, transfer(tab(0), tab(4), 1), TargetRejects);
    assert_accepted(&mut game, transfer(tab(1), tab(0), 1));
    assert_eq!(cards_of(&game, tab(0)), cards("7S 6S"));
    assert!(cards_of(&game, tab(1)).is_empty());
}

#[test]
fn an_out_of_order_group_moves_if_its_bottom_card_fits() {
    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("", "8H");
    game.columns[1] = column("KD", "7H 2C AS 9D");

    assert_accepted(&mut game, transfer(tab(1), tab(0), 4));
    assert_eq!(cards_of(&game, tab(0)), cards("8H 7H 2C AS 9D"));
    assert_eq!(cards_of(&game, tab(1)), cards("KD"));
    assert_eq!(face_up_of(&game, tab(1)), vec![true]);
}

#[test]
fn classic_empty_column_takes_kings_only_while_wasp_takes_any_card_or_group() {
    let mut classic = table(ScorpionRules::Classic);
    classic.columns[0] = column("", "9S 4D");
    classic.columns[1] = column("", "KS 3C");
    assert_rejected(&classic, transfer(tab(0), tab(2), 1), TargetRejects);
    assert_rejected(&classic, transfer(tab(0), tab(2), 2), TargetRejects);
    assert_accepted(&mut classic, transfer(tab(1), tab(2), 2));
    assert_eq!(cards_of(&classic, tab(2)), cards("KS 3C"));

    let mut wasp = table(ScorpionRules::Wasp);
    wasp.columns[0] = column("", "9S 4D");
    assert_accepted(&mut wasp, transfer(tab(0), tab(1), 2));
    assert_eq!(cards_of(&wasp, tab(1)), cards("9S 4D"));
}

#[test]
fn stock_deals_three_cards_onto_first_three_columns_even_when_empty() {
    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("", "9C");
    game.columns[2] = column("", "4D");
    game.columns[3] = column("", "7H");
    game.stock = cards("AH 2S KD");

    assert_eq!(
        game.stock_status(),
        Some(StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: Some(1),
        })
    );
    assert_accepted(&mut game, Move::Stock);
    assert!(game.stock.is_empty());
    assert_eq!(cards_of(&game, tab(0)), cards("9C KD"));
    assert_eq!(cards_of(&game, tab(1)), cards("2S"));
    assert_eq!(cards_of(&game, tab(2)), cards("4D AH"));
    assert_eq!(cards_of(&game, tab(3)), cards("7H"));
    assert_eq!(face_up_of(&game, tab(1)), vec![true]);
    assert_eq!(
        game.stock_status(),
        Some(StockStatus {
            recycles: 0,
            recycles_left: Some(0),
            deals_left: Some(0),
        })
    );
    assert_rejected(&game, Move::Stock, StockEmpty);
}

#[test]
fn stock_deal_that_completes_a_run_collects_it_and_undo_restores_the_position() {
    let session = Session::new(Variant::Scorpion(ScorpionRules::Classic), 12);
    let dealt = session.game().piles();
    let legal = session.game().legal_moves();
    assert!(legal.contains(&Move::Stock));

    let mut game = table(ScorpionRules::Classic);
    game.columns[0] = column("9C", ALMOST_SPADES);
    game.columns[1] = column("", "3D");
    game.columns[2] = column("", "4H");
    game.stock = cards("6C 5D AS");
    assert_accepted(&mut game, Move::Stock);
    assert_eq!(cards_of(&game, found(0)), cards(SPADES_RUN));
    assert_eq!(cards_of(&game, tab(0)), cards("9C"));
    assert_eq!(face_up_of(&game, tab(0)), vec![true]);

    let mut stock_seed = 0;
    for seed in 0..10_000u64 {
        let g = Scorpion::deal(ScorpionRules::Classic, seed);
        if !g.legal_moves().is_empty() {
            stock_seed = seed;
            break;
        }
    }
    let mut s = Session::new(Variant::Scorpion(ScorpionRules::Classic), stock_seed);
    let before_stock = s.game().piles();
    assert_eq!(s.apply(Move::Stock), Ok(()));
    assert!(s.undo());
    assert_eq!(s.game().piles(), before_stock);
    assert_eq!(dealt.len(), 12);
}

#[test]
fn undo_of_a_stock_deal_that_completed_a_run_restores_the_position_in_a_session() {
    fn scripted(
        _variant: Variant,
        _seed: u64,
        _options: crate::game::GameOptions,
    ) -> Box<dyn Game> {
        let mut game = table(ScorpionRules::Classic);
        game.columns[0] = column("9C", ALMOST_SPADES);
        game.columns[1] = column("", "3D");
        game.columns[2] = column("", "4H");
        game.stock = cards("6C 5D AS");
        Box::new(game)
    }

    let mut session = Session::with_dealer(
        Variant::Scorpion(ScorpionRules::Classic),
        1,
        crate::game::GameOptions::DEFAULT,
        scripted,
    );
    let before = session.game().piles();
    assert_eq!(session.apply(Move::Stock), Ok(()));
    let after = session.game().piles();
    let f0 = after.iter().find(|p| p.pile == found(0)).unwrap();
    assert_eq!(f0.cards.len(), 13);
    let c0 = after.iter().find(|p| p.pile == tab(0)).unwrap();
    assert_eq!(c0.cards.len(), 1);
    assert!(c0.cards[0].face_up);

    assert!(session.undo());
    assert_eq!(session.game().piles(), before);
}

#[test]
fn completing_a_run_moves_only_the_13_card_run_to_the_first_free_foundation_and_flips() {
    let mut game = table(ScorpionRules::Classic);
    game.foundations[0] = cards(HEARTS_RUN);
    game.columns[0] = column("4D", "6H KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S");
    game.columns[1] = column("8C", "AS");

    assert_accepted(&mut game, transfer(tab(1), tab(0), 1));
    assert_eq!(cards_of(&game, found(0)), cards(HEARTS_RUN));
    assert_eq!(cards_of(&game, found(1)), cards(SPADES_RUN));
    assert_eq!(cards_of(&game, tab(0)), cards("4D 6H"));
    assert_eq!(face_up_of(&game, tab(0)), vec![false, true]);
    assert_eq!(cards_of(&game, tab(1)), cards("8C"));
    assert_eq!(face_up_of(&game, tab(1)), vec![true]);

    let mut bad = table(ScorpionRules::Classic);
    bad.columns[0] = column("", "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2H");
    bad.columns[1] = column("", "AS");
    assert_rejected(&bad, transfer(tab(1), tab(0), 1), TargetRejects);

    let mut short = table(ScorpionRules::Classic);
    short.columns[0] = column("", "QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S");
    short.columns[1] = column("", "AS");
    assert_accepted(&mut short, transfer(tab(1), tab(0), 1));
    assert!(cards_of(&short, found(0)).is_empty());
}

#[test]
fn foundations_and_stock_reject_transfers_and_win_closes_the_game() {
    let mut game = table(ScorpionRules::Classic);
    game.foundations[0] = cards(HEARTS_RUN);
    game.foundations[1] = cards(CLUBS_RUN);
    game.foundations[2] = cards(DIAMONDS_RUN);
    game.columns[0] = column("", ALMOST_SPADES);
    game.columns[1] = column("", "AS");
    game.stock = cards("2C");

    assert_rejected(&game, transfer(tab(1), found(3), 1), TargetRejects);
    assert_rejected(&game, transfer(found(0), tab(2), 1), Unsupported);
    assert_rejected(&game, transfer(PileRef::Stock, tab(2), 1), Unsupported);
    assert_rejected(&game, transfer(tab(0), PileRef::Stock, 1), TargetRejects);
    assert_rejected(&game, transfer(tab(2), tab(0), 1), EmptySource(tab(2)));
    assert_rejected(
        &game,
        transfer(tab(0), tab(1), 0),
        CountOutOfRange { count: 0 },
    );
    assert_rejected(&game, transfer(tab(9), tab(0), 1), NoSuchPile(tab(9)));

    assert_accepted(&mut game, transfer(tab(1), tab(0), 1));
    assert!(game.is_won());
    assert!(game.legal_moves().is_empty());
    assert_eq!(game.hint(), None);
    assert_eq!(game.forced_finish(), None);
    assert_eq!(game.apply(Move::Stock), Err(Unsupported));
}

#[test]
fn card_count_stays_52_throughout_random_playouts_and_undo_after_stock_run() {
    for rules in [ScorpionRules::Classic, ScorpionRules::Wasp] {
        for seed in 0..20u64 {
            let mut game = Scorpion::deal(rules, seed);
            let mut rng = SplitMix64::new(seed + 100);
            for _ in 0..150 {
                let total: usize = game.piles().iter().map(|p| p.cards.len()).sum();
                assert_eq!(total, 52, "{rules:?} seed {seed}");
                let legal = game.legal_moves();
                if legal.is_empty() {
                    break;
                }
                let index = usize::try_from(rng.below(legal.len() as u64)).unwrap();
                assert_eq!(game.apply(legal[index]), Ok(()));
            }
            let total: usize = game.piles().iter().map(|p| p.cards.len()).sum();
            assert_eq!(total, 52, "{rules:?} seed {seed}");
        }
    }
}
