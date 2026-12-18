use super::*;
use crate::game::{GameOptions, Variant, deal_with};

fn with_bottom(waste: &str, code: &str) -> TriPeaks {
    let mut game = empty_game(waste, "");
    put(&mut game, 3, 0, code, true);
    game
}

fn no_wrap(waste: &str, code: &str) -> TriPeaks {
    let mut game = with_bottom(waste, code);
    game.wrap = false;
    game
}

#[test]
fn with_the_default_a_king_goes_on_an_ace_and_an_ace_on_a_king() {
    let mut game = with_bottom("AS", "KH");
    assert_accepted(&mut game, play(3, 0));

    let mut game = with_bottom("KS", "AH");
    assert_accepted(&mut game, play(3, 0));
}

#[test]
fn with_the_option_a_king_and_an_ace_are_not_neighbours() {
    let game = no_wrap("AS", "KH");
    assert_rejected(&game, play(3, 0), MoveError::TargetRejects);

    let game = no_wrap("KS", "AH");
    assert_rejected(&game, play(3, 0), MoveError::TargetRejects);
}

#[test]
fn with_the_option_queen_on_king_and_two_on_ace_still_play() {
    let mut game = no_wrap("KS", "QH");
    assert_accepted(&mut game, play(3, 0));
    assert_eq!(cards_of(&game, PileRef::Waste), cards("KS QH"));

    let mut game = no_wrap("AS", "2H");
    assert_accepted(&mut game, play(3, 0));
    assert_eq!(cards_of(&game, PileRef::Waste), cards("AS 2H"));
}

#[test]
fn with_the_option_the_hint_never_offers_the_wrap() {
    let game = no_wrap("AS", "KH");
    assert_ne!(game.hint(HintKnowledge::DEFAULT), Some(play(3, 0)));

    let mut game = no_wrap("AS", "KH");
    put(&mut game, 3, 1, "2C", true);
    game.stock = cards("9C");
    assert_eq!(game.hint(HintKnowledge::DEFAULT), Some(play(3, 1)));
}

#[test]
fn the_option_changes_only_the_rules_not_the_deal() {
    let default_rules = deal_with(Variant::TriPeaks, 99, GameOptions::DEFAULT);
    let no_wrap_rules = deal_with(
        Variant::TriPeaks,
        99,
        GameOptions {
            tripeaks_no_wrap: true,
            ..GameOptions::DEFAULT
        },
    );
    assert_eq!(default_rules.piles(), no_wrap_rules.piles());
}
