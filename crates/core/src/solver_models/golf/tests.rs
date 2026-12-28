use super::*;
use crate::game::{GameOptions, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::search::{Model, Outcome, Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, pile, same_moves, walk_with};
use crate::table_shape::golf::{COLUMN_CARDS, COLUMNS};
use std::collections::HashSet;

fn option_cases() -> [(bool, bool); 4] {
    [(false, false), (true, false), (false, true), (true, true)]
}

fn options_with(golf_wrap: bool, golf_king_stops: bool) -> GameOptions {
    GameOptions {
        golf_wrap,
        golf_king_stops,
        ..GameOptions::DEFAULT
    }
}

fn position_with(piles: &[PileSnapshot], options: GameOptions) -> Position {
    Position::from_piles_with(piles, options).unwrap()
}

fn tab(index: u8) -> PileRef {
    PileRef::Tableau(index)
}

/// A table with the given columns (bottom to top), stock (top last) and waste top.
fn table(columns: &[&str], stock: &str, waste: &str) -> Vec<PileSnapshot> {
    let mut piles = vec![
        pile(PileRef::Stock, stock, ""),
        pile(PileRef::Waste, "", waste),
    ];
    for (index, cards) in columns.iter().enumerate() {
        piles.push(pile(tab(u8::try_from(index).unwrap()), "", cards));
    }
    piles
}

fn search(piles: &[PileSnapshot]) -> Outcome {
    let position = Position::from_piles(piles).unwrap();
    run(Strategy::DepthFirst, &position, 100_000, NO_HOOKS).outcome
}

fn search_with(piles: &[PileSnapshot], options: GameOptions) -> Outcome {
    let position = position_with(piles, options);
    run(Strategy::DepthFirst, &position, 100_000, NO_HOOKS).outcome
}

#[test]
fn direct_steps_are_the_engine_moves() {
    for (golf_wrap, golf_king_stops) in option_cases() {
        let options = options_with(golf_wrap, golf_king_stops);
        walk_with(Variant::Golf, options, |game, seed, history| {
            let position = Position::from_piles_with(&game.piles(), options).unwrap();
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .collect();
            same_moves(
                model,
                game.legal_moves(),
                &format!("{options:?} seed {seed} after {}", history.len()),
            );
        });
    }
}

#[test]
fn a_column_that_goes_down_with_the_waste_is_won() {
    let piles = table(&["3C 4H 5S"], "", "6D");
    assert!(matches!(search(&piles), Outcome::Won(moves) if moves.len() == 3));
}

#[test]
fn a_king_does_not_take_an_ace() {
    let piles = table(&["KS"], "", "AD");
    assert!(matches!(search(&piles), Outcome::Exhausted(_)));
}

#[test]
fn the_stock_brings_the_card_that_starts_the_play() {
    let piles = table(&["7S"], "", "KD");
    assert!(matches!(search(&piles), Outcome::Exhausted(_)));
    let piles = table(&["7S"], "6C", "KD");
    assert!(matches!(search(&piles), Outcome::Won(moves) if moves.len() == 2));
}

#[test]
fn a_card_with_no_neighbour_left_is_unwinnable() {
    let piles = table(&["9S", "3H"], "", "4D");
    assert!(matches!(search(&piles), Outcome::Exhausted(_)));
}

#[test]
fn wrap_makes_king_and_ace_neighbours() {
    let wrap = options_with(true, false);
    let piles = table(&["AS"], "", "KD");
    assert!(matches!(
        search_with(&piles, wrap),
        Outcome::Won(moves) if moves.len() == 1
    ));
    let piles = table(&["KS"], "", "AD");
    assert!(matches!(
        search_with(&piles, wrap),
        Outcome::Won(moves) if moves.len() == 1
    ));
    let piles = table(&["AS", "KH"], "", "2D");
    assert!(!position_with(&piles, wrap).is_dead());
    assert!(matches!(
        search_with(&piles, wrap),
        Outcome::Won(moves) if moves.len() == 2
    ));
    assert!(position_with(&piles, GameOptions::DEFAULT).is_dead());
}

#[test]
fn king_stops_blocks_plays_onto_a_king_only() {
    let stops = options_with(false, true);
    let piles = table(&["QS"], "", "KD");
    assert!(matches!(search(&piles), Outcome::Won(moves) if moves.len() == 1));
    assert!(matches!(search_with(&piles, stops), Outcome::Exhausted(_)));
    let piles = table(&["KS"], "", "QD");
    assert!(matches!(
        search_with(&piles, stops),
        Outcome::Won(moves) if moves.len() == 1
    ));
    let piles = table(&["QS"], "2C", "KD");
    let position = position_with(&piles, stops);
    let mut steps = StepBuf::new();
    position.direct(&mut steps);
    assert_eq!(steps.to_vec(), vec![Step::Draw]);
}

#[test]
fn king_stops_takes_precedence_over_the_wrap() {
    let both = options_with(true, true);
    let piles = table(&["AS"], "", "KD");
    assert!(matches!(search_with(&piles, both), Outcome::Exhausted(_)));
    let piles = table(&["KS"], "", "AD");
    assert!(matches!(
        search_with(&piles, both),
        Outcome::Won(moves) if moves.len() == 1
    ));
}

#[test]
fn king_stops_dead_test_keeps_a_queen_then_king_chain_alive() {
    let stops = options_with(false, true);
    let piles = table(&["KS QS"], "", "JD");
    let position = position_with(&piles, stops);
    assert!(!position.is_dead());
    assert!(matches!(
        search_with(&piles, stops),
        Outcome::Won(moves) if moves.len() == 2
    ));
}

#[test]
fn king_stops_dead_test_does_not_let_a_king_bridge_two_groups() {
    let both = options_with(true, true);
    let piles = table(&["AS", "QS", "KS"], "", "JD");
    let position = position_with(&piles, both);
    assert!(position.is_dead());
    assert!(matches!(search_with(&piles, both), Outcome::Exhausted(_)));
    let wrap = options_with(true, false);
    assert!(!position_with(&piles, wrap).is_dead());
    assert!(matches!(
        search_with(&piles, wrap),
        Outcome::Won(moves) if moves.len() == 3
    ));
}

#[test]
fn covers_every_golf_option_combination() {
    for (golf_wrap, golf_king_stops) in option_cases() {
        assert!(covers(options_with(golf_wrap, golf_king_stops)));
    }
}

#[test]
fn option_solutions_replay_on_deal_with() {
    use crate::solver::{SolveBudget, Verdict, default_budget, replays_to_win_with, solve_with};
    let cases: [(&str, GameOptions, &[u64]); 3] = [
        ("wrap", options_with(true, false), &[0, 1, 2]),
        ("king stops", options_with(false, true), &[1, 2, 6]),
        ("both", options_with(true, true), &[1, 2, 3]),
    ];
    let budget = SolveBudget::nodes(default_budget(Variant::Golf).unwrap());
    for (name, options, seeds) in cases {
        for &seed in seeds {
            let Verdict::Winnable { moves } = solve_with(Variant::Golf, seed, options, budget)
            else {
                panic!("Golf {name} seed {seed} should be winnable");
            };
            assert!(
                replays_to_win_with(Variant::Golf, seed, options, &moves),
                "Golf {name} seed {seed}"
            );
        }
    }
}

#[test]
fn plays_come_before_the_stock_turn() {
    let piles = table(&["5S", "9H"], "2C", "6D");
    let position = Position::from_piles(&piles).unwrap();
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    assert_eq!(steps.to_vec(), vec![Step::Play(0), Step::Draw]);
}

#[test]
fn the_play_that_opens_the_most_next_plays_comes_first() {
    let piles = table(&["5D", "3S 7H", "8C"], "", "6S");
    let position = Position::from_piles(&piles).unwrap();
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    assert_eq!(steps.to_vec(), vec![Step::Play(1), Step::Play(0)]);
}

#[test]
fn there_is_no_automatic_move() {
    let piles = table(&["5S"], "", "6D");
    let mut position = Position::from_piles(&piles).unwrap();
    let mut moves = Vec::new();
    position.settle(&mut moves);
    assert!(moves.is_empty());
}

fn repeated_cards(card: &str, count: usize) -> String {
    std::iter::repeat_n(card, count)
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn key_widths_fit_in_u32_and_cover_every_field() {
    assert_eq!(std::mem::size_of::<Step>(), 2);
    assert_eq!(
        std::mem::size_of::<<Position as crate::solver_models::search::Model>::Key>(),
        4
    );
    const {
        assert!(position::KEY_BITS <= u32::BITS);
        assert!(COLUMN_CARDS < (1 << position::HEIGHT_BITS));
        assert!(position::STOCK_CAPACITY < (1 << position::STOCK_BITS));
        assert!((position::NO_WASTE as u32) < (1 << position::WASTE_BITS));
    }
}

#[test]
fn equal_positions_have_equal_keys_and_different_positions_differ() {
    let full_col = repeated_cards("2C", COLUMN_CARDS);
    let full_col_alt = repeated_cards("3D", COLUMN_CARDS);
    let full_stock = repeated_cards("4H", position::STOCK_CAPACITY);
    let full_stock_alt = repeated_cards("5S", position::STOCK_CAPACITY);

    let full_a =
        Position::from_piles(&table(&[full_col.as_str(); COLUMNS], &full_stock, "KH")).unwrap();
    let full_b = Position::from_piles(&table(
        &[full_col_alt.as_str(); COLUMNS],
        &full_stock_alt,
        "KS",
    ))
    .unwrap();
    assert_eq!(full_a.key(), full_b.key());

    let max_waste_base = [full_col.as_str(); COLUMNS];
    let base_key = Position::from_piles(&table(&max_waste_base, &full_stock, ""))
        .unwrap()
        .key();
    let mut keys = HashSet::from([base_key]);

    for column in 0..COLUMNS {
        for shorter in [repeated_cards("2C", COLUMN_CARDS - 1), String::new()] {
            let mut cols = max_waste_base;
            cols[column] = &shorter;
            let key = Position::from_piles(&table(&cols, &full_stock, ""))
                .unwrap()
                .key();
            assert!(keys.insert(key), "column {column} collided");
        }
    }

    for stock_len in [position::STOCK_CAPACITY - 1, 0] {
        let stock = repeated_cards("4H", stock_len);
        let key = Position::from_piles(&table(&max_waste_base, &stock, ""))
            .unwrap()
            .key();
        assert!(keys.insert(key), "stock_len {stock_len} collided");
    }

    for rank in [
        "AC", "2C", "3C", "4C", "5C", "6C", "7C", "8C", "9C", "10C", "JC", "QC", "KC",
    ] {
        let key = Position::from_piles(&table(&max_waste_base, &full_stock, rank))
            .unwrap()
            .key();
        assert!(keys.insert(key), "waste {rank} collided");
    }

    assert_eq!(keys.len(), 1 + COLUMNS * 2 + 2 + 13);

    let overfull_col = repeated_cards("2C", COLUMN_CARDS + 1);
    let mut over_cols = max_waste_base;
    over_cols[0] = &overfull_col;
    assert!(Position::from_piles(&table(&over_cols, &full_stock, "")).is_none());

    let overfull_stock = repeated_cards("4H", position::STOCK_CAPACITY + 1);
    assert!(Position::from_piles(&table(&max_waste_base, &overfull_stock, "")).is_none());
}

#[test]
fn dead_test_handles_boundary_cases() {
    let is_dead = |cols: &[&str], stock: &str, waste: &str| {
        Position::from_piles(&table(cols, stock, waste))
            .unwrap()
            .is_dead()
    };

    assert!(!is_dead(&[], "", "6D"));
    assert!(!is_dead(&[], "2C", ""));

    assert!(!is_dead(&["4C 5H"], "", "6D"));
    assert!(is_dead(&["5H 4C"], "", "6D"));
    assert!(!is_dead(&["4C 5H 6S"], "", "5D"));
    assert!(is_dead(&["5H"], "", "5D"));
    assert!(is_dead(&["4C", "6S"], "", "5D"));
    assert!(is_dead(&["4C 5H"], "", "9D"));
    assert!(is_dead(&["AS", "KH"], "", "2D"));

    assert!(!is_dead(&["5H 4C"], "9C", "6D"));
    assert!(!is_dead(&["4C 5H"], "9C", "9D"));
    assert!(is_dead(&["AS", "KH"], "9C", "2D"));
    assert!(!is_dead(&["AS", "KH"], "QC", "2D"));
    assert!(is_dead(&["AS", "KH"], "9C", "6D"));
    assert!(is_dead(&["AS", "5H", "KH"], "9C", "2D"));

    assert!(is_dead(&["4C"], "", ""));
    assert!(!is_dead(&["4C"], "5C", ""));

    let stops = options_with(false, true);
    assert!(position_with(&table(&["KS", "KH"], "QC", "JD"), stops).is_dead());
    assert!(!position_with(&table(&["KS", "KH"], "QC QD", "JD"), stops).is_dead());
}

#[test]
fn dead_root_position_exhausts_at_once() {
    let piles = table(&["AS", "KH"], "", "2D");
    let position = Position::from_piles(&piles).unwrap();
    assert!(position.is_dead());
    let searched = run(Strategy::DepthFirst, &position, 100_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 1);
}
