use super::*;
use crate::game::deal_with;
use crate::moves::MoveError::{CountOutOfRange, TargetRejects};

#[test]
fn bakers_game_builds_down_in_same_suit_and_refuses_other_suits() {
    let mut game = table_with(FreeCellRules::BakersGame, FreeCellCells::Four);
    game.columns[0] = cards("7S");
    game.columns[1] = cards("8S");
    game.columns[2] = cards("8H");
    game.columns[3] = cards("8C");
    game.columns[4] = cards("9S");
    assert_rejected(&game, transfer(tab(0), tab(2), 1), TargetRejects);
    assert_rejected(&game, transfer(tab(0), tab(3), 1), TargetRejects);
    assert_rejected(&game, transfer(tab(0), tab(4), 1), TargetRejects);
    assert_accepted(&mut game, transfer(tab(0), tab(1), 1));
    assert_eq!(cards_of(&game, tab(1)), cards("8S 7S"));
}

#[test]
fn bakers_game_moves_same_suit_runs_and_refuses_alternating_runs() {
    let mut same_suit = table_with(FreeCellRules::BakersGame, FreeCellCells::Four);
    same_suit.columns[0] = cards("9C 7S 6S 5S");
    same_suit.columns[1] = cards("8S");
    assert_accepted(&mut same_suit, transfer(tab(0), tab(1), 3));
    assert_eq!(cards_of(&same_suit, tab(1)), cards("8S 7S 6S 5S"));

    let mut alternating = table_with(FreeCellRules::BakersGame, FreeCellCells::Four);
    alternating.columns[0] = cards("9C 7H 6S 5D");
    alternating.columns[1] = cards("8S");
    assert_rejected(
        &alternating,
        transfer(tab(0), tab(1), 3),
        CountOutOfRange { count: 3 },
    );
}

#[test]
fn bakers_game_empty_column_accepts_any_card_or_same_suit_run() {
    let mut game = table_with(FreeCellRules::BakersGame, FreeCellCells::Four);
    game.columns[0] = cards("KH QH");
    game.columns[1] = cards("3D");
    assert_accepted(&mut game, transfer(tab(0), tab(2), 2));
    assert_eq!(cards_of(&game, tab(2)), cards("KH QH"));
    assert_accepted(&mut game, transfer(tab(1), tab(3), 1));
    assert_eq!(cards_of(&game, tab(3)), cards("3D"));
}

#[test]
fn bakers_game_hint_keeps_cards_on_a_same_suit_link_and_moves_unlinked_cards() {
    let mut linked = table_with(FreeCellRules::BakersGame, FreeCellCells::Four);
    linked.columns[0] = cards("KS QS");
    assert_eq!(linked.hint(HintKnowledge::DEFAULT), None);

    let mut unlinked = table_with(FreeCellRules::BakersGame, FreeCellCells::Four);
    unlinked.columns[0] = cards("KS QH");
    assert_eq!(
        unlinked.hint(HintKnowledge::DEFAULT),
        Some(transfer(tab(0), tab(1), 1))
    );
}

#[test]
fn same_seed_gives_identical_deal_for_classic_and_bakers_game() {
    for seed in [0, 7, 42, 999] {
        let classic = deal_with(
            Variant::FreeCell(FreeCellRules::Classic),
            seed,
            GameOptions::DEFAULT,
        )
        .piles();
        let bakers = deal_with(
            Variant::FreeCell(FreeCellRules::BakersGame),
            seed,
            GameOptions::DEFAULT,
        )
        .piles();
        assert_eq!(classic, bakers, "seed {seed}");
    }
}
