use super::*;
use crate::game::{Game, Variant};
use crate::games::golf::{COLUMN_CARDS, COLUMNS};
use crate::pile::PileSnapshot;
use crate::solver::search::{Outcome, Strategy, run};
use crate::solver::tests::{NO_FINISH, check_steps, pile, same_moves, walk};
use std::collections::HashSet;

fn make(game: &dyn Game) -> Option<Position> {
    Position::from_piles(&game.piles())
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
    run(Strategy::DepthFirst, &position, 100_000, NO_FINISH).outcome
}

#[test]
fn direct_steps_are_the_engine_moves() {
    walk(Variant::Golf, |game, seed, history| {
        let position = make(game).unwrap();
        let mut steps = StepBuf::new();
        position.direct(&mut steps);
        let model = steps
            .iter()
            .filter_map(|step| position.engine_move(step))
            .collect();
        same_moves(
            model,
            game.legal_moves(),
            &format!("seed {seed} after {}", history.len()),
        );
    });
}

#[test]
fn steps_play_legally_and_reach_the_engine_position() {
    check_steps(Variant::Golf, make);
}

#[test]
fn the_model_reads_every_dealt_game() {
    for seed in 0..50 {
        let game = crate::game::deal(Variant::Golf, seed);
        assert!(make(game.as_ref()).is_some(), "seed {seed}");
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
    assert!(!is_dead(&["AS", "KH"], "9C", "2D"));
    assert!(is_dead(&["AS", "KH"], "9C", "6D"));
    assert!(is_dead(&["AS", "5H", "KH"], "9C", "2D"));

    assert!(is_dead(&["4C"], "", ""));
    assert!(!is_dead(&["4C"], "5C", ""));
}

#[test]
fn dead_root_position_exhausts_at_once() {
    let piles = table(&["AS", "KH"], "", "2D");
    let position = Position::from_piles(&piles).unwrap();
    assert!(position.is_dead());
    let searched = run(Strategy::DepthFirst, &position, 100_000, NO_FINISH);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 1);
}
