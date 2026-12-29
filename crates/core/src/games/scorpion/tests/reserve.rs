//! Three Blind Mice: the deal without a stock and the reserve, whose cards leave and never enter.

use super::*;
use crate::game::{GameOptions, Variant, deal};
use crate::moves::MoveError::{EmptySource, NoSuchPile, TargetRejects, Unsupported};
use crate::session::Session;
use crate::test_support::{
    assert_deck_dealt_once, assert_pile_order, assert_same_seed_same_deal, pile_len,
};

const MICE: ScorpionRules = ScorpionRules::ThreeBlindMice;
const SPADES_TO_TWO: &str = "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S";

fn with_reserve(first: &str, second: &str) -> Scorpion {
    let mut game = table(MICE);
    game.reserves = vec![cards(first), cards(second)];
    game
}

fn almost_complete_run() -> Scorpion {
    let mut game = with_reserve("5D", "AS");
    game.columns[0] = column("9C", SPADES_TO_TWO);
    game
}

#[test]
fn the_deal_is_ten_columns_of_five_and_two_face_up_reserve_cards() {
    let piles = Scorpion::deal(MICE, 1).piles();
    let order: Vec<PileRef> = (0..2)
        .map(cell)
        .chain((0..4).map(found))
        .chain((0..10).map(tab))
        .collect();
    assert_pile_order(&piles, &order);
    assert_deck_dealt_once(&piles, 52);
    for snapshot in &piles {
        let down = snapshot.cards.iter().filter(|c| !c.face_up).count();
        let (len, hidden) = match snapshot.pile {
            PileRef::Cell(_) => (1, 0),
            PileRef::Tableau(0..=6) => (5, 0),
            PileRef::Tableau(_) => (5, 3),
            _ => (0, 0),
        };
        assert_eq!(pile_len(&piles, snapshot.pile), len, "{:?}", snapshot.pile);
        assert_eq!(down, hidden, "{:?}", snapshot.pile);
        assert!(snapshot.cards.iter().skip(hidden).all(|c| c.face_up));
    }
}

#[test]
fn the_same_seed_gives_the_same_deal() {
    assert_same_seed_same_deal(42, |seed| deal(Variant::Scorpion(MICE), seed).piles());
}

#[test]
fn there_is_no_stock_to_deal_from() {
    let game = Scorpion::deal(MICE, 1);
    assert_eq!(game.stock_status(), None);
    assert_rejected(&game, Move::Stock, Unsupported);
    let from_stock = transfer(PileRef::Stock, tab(0), 1);
    assert_rejected(&game, from_stock, NoSuchPile(PileRef::Stock));
}

#[test]
fn a_reserve_card_goes_onto_a_column_it_fits_and_only_there() {
    let mut game = with_reserve("6S", "KH");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("", "7C");
    assert_rejected(&game, transfer(cell(0), tab(1), 1), TargetRejects);
    assert_rejected(&game, transfer(cell(0), tab(2), 1), TargetRejects);
    assert_rejected(&game, transfer(cell(0), found(0), 1), TargetRejects);
    assert_accepted(&mut game, transfer(cell(0), tab(0), 1));
    assert_eq!(cards_of(&game, tab(0)), cards("7S 6S"));
    assert!(cards_of(&game, cell(0)).is_empty());
    assert_rejected(&game, transfer(cell(0), tab(0), 1), EmptySource(cell(0)));
    assert_accepted(&mut game, transfer(cell(1), tab(2), 1));
    assert_eq!(cards_of(&game, tab(2)), cards("KH"));
}

#[test]
fn a_reserve_place_refuses_every_card_also_when_it_is_empty() {
    let mut game = with_reserve("7S", "");
    game.columns[0] = column("", "KD 6S");
    for target in [cell(0), cell(1)] {
        assert_rejected(&game, transfer(tab(0), target, 1), TargetRejects);
        assert_rejected(&game, transfer(tab(0), target, 2), TargetRejects);
        assert_rejected(&game, transfer(cell(0), target, 1), TargetRejects);
    }
    let missing = cell(2);
    assert_rejected(&game, transfer(tab(0), missing, 1), NoSuchPile(missing));
}

#[test]
fn an_empty_column_takes_only_a_king_or_a_group_from_a_king() {
    let mut game = table(MICE);
    game.columns[0] = column("", "9S 4D");
    game.columns[1] = column("", "2H KS 3C");
    assert_rejected(&game, transfer(tab(0), tab(2), 2), TargetRejects);
    assert_rejected(&game, transfer(tab(1), tab(2), 1), TargetRejects);
    assert_accepted(&mut game, transfer(tab(1), tab(2), 2));
    assert_eq!(cards_of(&game, tab(2)), cards("KS 3C"));
}

#[test]
fn undo_of_a_reserve_card_that_completed_a_run_puts_it_back_in_its_place() {
    fn scripted(_: Variant, _: u64, _: GameOptions) -> Box<dyn Game> {
        Box::new(almost_complete_run())
    }
    let variant = Variant::Scorpion(MICE);
    let mut session = Session::with_dealer(variant, 1, GameOptions::DEFAULT, scripted);
    let before = session.game().piles();
    assert_eq!(session.apply(transfer(cell(1), tab(0), 1)), Ok(()));
    let after = session.game().piles();
    assert_eq!(pile_len(&after, found(0)), 13);
    assert_eq!(pile_len(&after, cell(1)), 0);
    assert_eq!(pile_len(&after, tab(0)), 1);
    assert!(session.undo().unwrap());
    assert_eq!(session.game().piles(), before);
}

#[test]
fn the_hint_plays_a_reserve_card_that_fits_or_completes_a_run() {
    assert_eq!(
        almost_complete_run().hint(HintKnowledge::DEFAULT),
        Some(transfer(cell(1), tab(0), 1))
    );
    let mut fits = with_reserve("3H", "6S");
    fits.columns[0] = column("", "2C 7S");
    assert_eq!(
        fits.hint(HintKnowledge::DEFAULT),
        Some(transfer(cell(1), tab(0), 1))
    );
    let mut king = with_reserve("3H", "KS");
    king.columns[0] = column("", "2C 7D");
    let played = king.hint(HintKnowledge::DEFAULT);
    assert!(
        matches!(played, Some(Move::Transfer { from, count: 1, .. }) if from == cell(1)),
        "{played:?}"
    );
}

#[test]
fn a_reserve_card_prevents_the_forced_finish() {
    let mut game = table(MICE);
    for (foundation, run) in game
        .foundations
        .iter_mut()
        .zip([HEARTS_RUN, CLUBS_RUN, DIAMONDS_RUN])
    {
        *foundation = cards(run);
    }
    game.columns[0] = column("", "KS QS JS 10S 9S 8S 7S");
    game.columns[1] = column("", "6S 5S 4S 3S 2S AS");
    assert!(game.forced_finish().is_some());
    game.reserves[1] = cards("2C");
    assert_eq!(game.forced_finish(), None);
}
