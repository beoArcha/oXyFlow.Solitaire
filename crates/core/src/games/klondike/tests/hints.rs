use super::*;

const WASTE: PileRef = PileRef::Waste;

fn assert_hint(game: &Klondike, expected: Option<Move>) {
    assert_eq!(game.hint(HintKnowledge::DEFAULT), expected);
    if let Some(mv) = expected {
        assert!(game.legal_moves().contains(&mv), "{mv:?} is not legal");
    }
}

#[test]
fn a_foundation_move_comes_first() {
    let mut game = table();
    game.stock = cards("9S");
    game.waste = cards("6D");
    game.foundations[0] = cards("AS");
    game.columns[0] = column("9C", "2S");
    game.columns[1] = column("", "3H");
    game.columns[2] = column("", "7S");
    assert_hint(&game, Some(transfer(tab(0), found(0), 1)));
}

#[test]
fn a_waste_card_may_go_to_a_foundation() {
    let mut game = table();
    game.waste = cards("AD");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("", "6D");
    assert_hint(&game, Some(transfer(WASTE, found(0), 1)));
}

#[test]
fn a_run_that_flips_a_card_beats_the_waste() {
    let mut game = table();
    game.stock = cards("9S");
    game.waste = cards("6D");
    game.columns[0] = column("9C", "6H");
    game.columns[1] = column("", "7S");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 1)));
}

#[test]
fn a_whole_run_moves_as_one() {
    let mut game = table();
    game.columns[0] = column("9C", "7H 6S");
    game.columns[1] = column("", "8S");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 2)));
}

#[test]
fn a_move_that_empties_a_column_beats_the_waste() {
    let mut game = table();
    game.waste = cards("6D");
    game.columns[0] = column("", "6H");
    game.columns[1] = column("", "7S");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 1)));
}

#[test]
fn the_waste_to_the_tableau_beats_the_stock() {
    let mut game = table();
    game.stock = cards("9S");
    game.waste = cards("6D");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("", "KH");
    assert_hint(&game, Some(transfer(WASTE, tab(0), 1)));
}

#[test]
fn turning_a_card_over_beats_a_waste_play() {
    let mut game = table();
    game.stock = cards("9S");
    game.waste = cards("6D");
    game.columns[0] = column("", "7S");
    game.columns[1] = column("9C", "KH");
    assert_hint(&game, Some(transfer(tab(1), tab(2), 1)));
}

#[test]
fn a_waste_king_may_open_an_empty_column() {
    let mut game = table();
    game.waste = cards("KD");
    assert_hint(&game, Some(transfer(WASTE, tab(0), 1)));
}

#[test]
fn a_king_that_reveals_a_card_beats_the_stock() {
    let mut game = table();
    game.stock = cards("9S");
    game.columns[0] = column("9C", "KH QS");
    assert_hint(&game, Some(transfer(tab(0), tab(1), 2)));
}

#[test]
fn the_stock_is_the_last_resort_and_recycling_counts() {
    let mut game = table();
    game.stock = cards("9S");
    assert_hint(&game, Some(Move::Stock));
    game.stock.clear();
    game.waste = cards("9S");
    assert_hint(&game, Some(Move::Stock));
}

#[test]
fn no_hint_without_moves() {
    assert_hint(&table(), None);
}

#[test]
fn never_suggests_a_move_out_of_a_foundation() {
    let mut game = table();
    game.foundations[0] = cards("AS 2S");
    game.columns[0] = column("", "3H");
    assert!(game.legal_moves().contains(&transfer(found(0), tab(0), 1)));
    assert_hint(&game, None);
    game.stock = cards("9S");
    assert_hint(&game, Some(Move::Stock));
}

#[test]
fn never_suggests_a_king_from_the_bottom_of_a_column_to_an_empty_column() {
    let mut game = table();
    game.columns[0] = column("", "KH");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 1)));
    assert_hint(&game, None);
    game.columns[0] = column("", "KH QS");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 2)));
    assert_hint(&game, None);
}

#[test]
fn never_suggests_moving_part_of_a_run() {
    let mut game = table();
    game.columns[0] = column("9C", "7H 6S");
    game.columns[1] = column("", "7D");
    assert!(game.legal_moves().contains(&transfer(tab(0), tab(1), 1)));
    assert_hint(&game, None);
}

#[test]
fn player_knowledge_does_not_leak_a_face_down_card() {
    let mut first = table();
    first.stock = cards("9S");
    first.waste = cards("6D");
    first.columns[0] = column("4C", "7S");
    first.columns[1] = column("", "8H");
    let mut second = first.clone();
    second.columns[0] = column("3H", "7S");
    assert_eq!(
        first.hint(HintKnowledge::DEFAULT),
        second.hint(HintKnowledge::DEFAULT)
    );
}

#[test]
fn player_knowledge_does_not_leak_a_stock_card() {
    let mut first = table();
    first.stock = cards("2D 3D");
    first.waste = cards("6H");
    first.columns[0] = column("", "7S");
    first.columns[1] = column("", "8C");
    let mut second = first.clone();
    second.stock = cards("KD QS");
    assert_eq!(
        first.hint(HintKnowledge::DEFAULT),
        second.hint(HintKnowledge::DEFAULT)
    );
}

#[test]
fn known_stock_that_brings_nothing_is_not_a_candidate() {
    let mut game = table();
    game.recycles = 1;
    game.stock = cards("2C");
    game.waste = cards("3D");
    assert!(game.suggestions().is_empty());
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    assert_eq!(game.hint(HintKnowledge::DEFAULT), None);
}

#[test]
fn known_stock_with_a_foundation_card_stays_a_candidate_and_last() {
    let mut game = table();
    game.recycles = 1;
    game.stock = cards("2C");
    game.waste = cards("5D");
    game.foundations[0] = cards("AC");
    game.columns[0] = column("", "6S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn known_stock_fitting_a_covered_face_up_card_stays_a_candidate() {
    let mut game = table();
    game.recycles = 1;
    game.stock = cards("7H");
    game.columns[0] = column("", "8C 7D 6S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn unknown_stock_stays_a_candidate_and_last() {
    let mut game = table();
    game.stock = cards("2C");
    game.waste = cards("5D");
    game.columns[0] = column("", "6S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn draw_three_omits_a_known_stock_that_brings_nothing() {
    let mut game = Klondike::empty(DrawCount::Three);
    game.recycles = 1;
    game.stock = cards("2C 3D 4H");
    game.waste = cards("5S");
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
}

#[test]
fn three_passes_omits_a_known_stock_that_brings_nothing() {
    let options = crate::game::GameOptions {
        klondike_passes: crate::game::StockPasses::Three,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.recycles = 1;
    game.stock = cards("2C");
    game.waste = cards("3D");
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
    game.stock = cards("AC");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn one_pass_keeps_the_stock_while_it_can_be_drawn() {
    let options = crate::game::GameOptions {
        klondike_passes: crate::game::StockPasses::One,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.stock = cards("2C");
    game.waste = cards("3D");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn any_empty_keeps_a_known_stock_when_an_empty_column_is_open() {
    let options = crate::game::GameOptions {
        klondike_any_empty: true,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.recycles = 1;
    game.stock = cards("2C");
    game.columns[0] = column("", "7S");
    let candidates = game.hint_candidates(HintKnowledge::DEFAULT);
    assert!(candidates.contains(&Move::Stock), "{candidates:?}");
    assert_eq!(candidates.last(), Some(&Move::Stock));
}

#[test]
fn any_empty_omits_a_known_stock_when_no_column_has_only_face_up_cards() {
    let options = crate::game::GameOptions {
        klondike_any_empty: true,
        ..crate::game::GameOptions::DEFAULT
    };
    let mut game = Klondike::empty_with(DrawCount::One, options);
    game.recycles = 1;
    game.stock = cards("2C");
    game.waste = cards("3D");
    for slot in &mut game.columns {
        *slot = column("4H", "7S");
    }
    assert!(game.hint_candidates(HintKnowledge::DEFAULT).is_empty());
}

#[test]
fn full_knowledge_keeps_the_stock_last_after_look_ahead() {
    let mut game = table();
    game.stock = cards("AD");
    game.waste = cards("KD");
    assert_eq!(
        game.hint(HintKnowledge::Player { stock_memory: 3 }),
        Some(transfer(WASTE, tab(0), 1))
    );
    let candidates = game.hint_candidates(HintKnowledge::Full);
    assert_eq!(candidates.last(), Some(&Move::Stock));
    assert_eq!(
        game.hint(HintKnowledge::Full),
        Some(transfer(WASTE, tab(0), 1))
    );
}
