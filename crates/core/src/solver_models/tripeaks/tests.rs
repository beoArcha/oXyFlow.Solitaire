use super::*;
use crate::game::{Game, GameOptions, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::search::{Model, Outcome, Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, pile, same_moves, walk};
use crate::table_shape::tripeaks::POSITIONS;
use std::collections::HashSet;

fn make(game: &dyn Game) -> Option<Position> {
    Position::from_piles(&game.piles())
}

fn no_wrap_options() -> GameOptions {
    GameOptions {
        tripeaks_no_wrap: true,
        ..GameOptions::DEFAULT
    }
}

fn position_with(piles: &[PileSnapshot], options: GameOptions) -> Position {
    Position::from_piles_with(piles, options).unwrap()
}

fn peak_ref(row: u8, index: u8) -> PileRef {
    PileRef::Pyramid { row, index }
}

fn table(slots: &[((u8, u8), &str)], stock: &str, waste: &str) -> Vec<PileSnapshot> {
    let mut piles = vec![
        pile(PileRef::Stock, stock, ""),
        pile(PileRef::Waste, "", waste),
    ];
    for &(row, index) in &PLACES {
        let code = slots
            .iter()
            .find(|&&((r, i), _)| r == row && i == index)
            .map_or("", |&(_, code)| code);
        piles.push(pile(peak_ref(row, index), "", code));
    }
    piles
}

fn search(piles: &[PileSnapshot]) -> Outcome {
    search_with(piles, GameOptions::DEFAULT)
}

fn search_with(piles: &[PileSnapshot], options: GameOptions) -> Outcome {
    let position = position_with(piles, options);
    run(Strategy::DepthFirst, &position, 100_000, NO_HOOKS).outcome
}

#[test]
fn direct_steps_are_the_engine_moves() {
    walk(Variant::TriPeaks, |game, seed, history| {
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
fn a_king_and_an_ace_wrap_around() {
    let piles = table(&[((3, 0), "KS"), ((3, 1), "AH")], "", "AD");
    assert!(matches!(search(&piles), Outcome::Won(moves) if moves.len() == 2));
}

#[test]
fn without_wrap_a_king_and_an_ace_are_not_neighbours() {
    let options = no_wrap_options();
    let piles = table(&[((3, 0), "KS"), ((3, 1), "AH")], "", "AD");
    assert!(matches!(
        search_with(&piles, options),
        Outcome::Exhausted(_)
    ));

    let piles = table(&[((3, 0), "AH")], "", "KS");
    assert!(matches!(search(&piles), Outcome::Won(moves) if moves.len() == 1));
    assert!(matches!(
        search_with(&piles, options),
        Outcome::Exhausted(_)
    ));
}

#[test]
fn no_wrap_dead_test_counts_king_and_ace_as_separate_groups() {
    let piles = table(&[((3, 0), "KS"), ((3, 1), "AH")], "2C", "5D");
    assert!(position_with(&piles, no_wrap_options()).is_dead());
    assert!(!position_with(&piles, GameOptions::DEFAULT).is_dead());
    assert!(matches!(
        search_with(&piles, no_wrap_options()),
        Outcome::Exhausted(_)
    ));
}

#[test]
fn a_no_wrap_position_won_without_the_wrap_is_not_dead() {
    let piles = table(&[((3, 0), "KS"), ((3, 1), "AH")], "2C QS", "5D");
    let position = position_with(&piles, no_wrap_options());
    assert!(!position.is_dead());
    assert!(
        matches!(search_with(&piles, no_wrap_options()), Outcome::Won(moves) if moves.len() == 4)
    );
}

#[test]
fn covers_default_and_no_wrap_options() {
    assert!(covers(GameOptions::DEFAULT));
    assert!(covers(no_wrap_options()));
}

#[test]
fn no_wrap_solutions_replay_on_the_engine() {
    use crate::solver::{SolveBudget, Verdict, default_budget, replays_to_win_with, solve_with};
    let options = no_wrap_options();
    let budget = SolveBudget::nodes(default_budget(Variant::TriPeaks).unwrap());
    for seed in [2, 5, 9] {
        let Verdict::Winnable { moves } = solve_with(Variant::TriPeaks, seed, options, budget)
        else {
            panic!("TriPeaks seed {seed} should be winnable without the wrap");
        };
        assert!(
            replays_to_win_with(Variant::TriPeaks, seed, options, &moves),
            "seed {seed}"
        );
    }
}

#[test]
fn a_covered_card_cannot_be_played_until_both_children_leave() {
    let piles = table(&[((2, 0), "7H"), ((3, 0), "8C"), ((3, 1), "9D")], "", "6S");
    assert!(matches!(search(&piles), Outcome::Exhausted(_)));

    let piles = table(&[((2, 0), "6H"), ((3, 0), "7C"), ((3, 1), "5D")], "", "6S");
    assert!(matches!(search(&piles), Outcome::Exhausted(_)));
}

#[test]
fn a_dead_rank_group_position_is_exhausted_immediately() {
    let piles = table(&[((3, 0), "9S"), ((3, 1), "3H")], "", "4D");
    let pos = Position::from_piles(&piles).unwrap();
    assert!(pos.is_dead());
    assert!(matches!(search(&piles), Outcome::Exhausted(_)));

    let deficit = table(
        &[
            ((3, 0), "AS"),
            ((3, 1), "AH"),
            ((3, 2), "3S"),
            ((3, 3), "3H"),
        ],
        "2C 2D 4C",
        "2H",
    );
    let deficit_no_wrap = position_with(&deficit, no_wrap_options());
    assert!(!deficit_no_wrap.is_dead());
    let worse = table(
        &[
            ((3, 0), "AS"),
            ((3, 1), "AH"),
            ((3, 2), "3S"),
            ((3, 3), "3H"),
        ],
        "2C 4C",
        "2H",
    );
    assert!(position_with(&worse, no_wrap_options()).is_dead());
}

#[test]
fn dead_child_is_pruned_before_being_counted_and_steps_stays_pure() {
    let dead_piles = table(&[((3, 0), "9S"), ((3, 1), "3H")], "2C", "7D");
    let dead = Position::from_piles(&dead_piles).unwrap();
    assert!(Model::is_dead(&dead));
    let mut steps = StepBuf::new();
    Model::steps(&dead, &mut steps);
    assert_eq!(steps.to_vec(), vec![Step::Draw]);

    let live_piles = table(&[((3, 0), "4S"), ((3, 1), "5H")], "9C 8D", "9D");
    let live = Position::from_piles(&live_piles).unwrap();
    assert!(!Model::is_dead(&live));
    let searched = run(Strategy::DepthFirst, &live, 100, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 2);
}

#[test]
fn plays_come_before_the_stock_turn() {
    let piles = table(&[((3, 0), "5S"), ((3, 1), "9H")], "2C", "6D");
    let position = Position::from_piles(&piles).unwrap();
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    assert_eq!(steps.to_vec(), vec![Step::Play(18), Step::Draw]);
}

fn repeated_cards(card: &str, count: usize) -> String {
    std::iter::repeat_n(card, count)
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn key_widths_fit_in_u64_and_cover_every_field() {
    assert_eq!(std::mem::size_of::<Step>(), 2);
    assert_eq!(
        std::mem::size_of::<<Position as crate::solver_models::search::Model>::Key>(),
        8
    );
    const {
        assert!(position::KEY_BITS <= u64::BITS);
        assert!(position::MASK_BITS as usize == POSITIONS);
        assert!(position::STOCK_CAPACITY < (1 << position::STOCK_BITS));
        assert!((position::NO_WASTE as u32) < (1 << position::WASTE_BITS));
    }
}

#[test]
fn equal_positions_have_equal_keys_and_different_positions_differ() {
    let full_stock = repeated_cards("4H", position::STOCK_CAPACITY);
    let full_stock_alt = repeated_cards("5S", position::STOCK_CAPACITY);
    let slots_a: Vec<_> = PLACES.iter().map(|&slot| (slot, "AC")).collect();
    let slots_b: Vec<_> = PLACES.iter().map(|&slot| (slot, "AD")).collect();

    let full_a = Position::from_piles(&table(&slots_a, &full_stock, "KH")).unwrap();
    let full_b = Position::from_piles(&table(&slots_b, &full_stock_alt, "KS")).unwrap();
    assert_eq!(full_a.key(), full_b.key());

    let base_key = Position::from_piles(&table(&slots_a, &full_stock, ""))
        .unwrap()
        .key();
    let mut keys = HashSet::from([base_key]);

    for removed in 0..POSITIONS {
        let subset: Vec<_> = slots_a
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != removed)
            .map(|(_, &slot)| slot)
            .collect();
        let key = Position::from_piles(&table(&subset, &full_stock, ""))
            .unwrap()
            .key();
        assert!(keys.insert(key), "peak slot {removed} collided");
    }

    for stock_len in [position::STOCK_CAPACITY - 1, 0] {
        let stock = repeated_cards("4H", stock_len);
        let key = Position::from_piles(&table(&slots_a, &stock, ""))
            .unwrap()
            .key();
        assert!(keys.insert(key), "stock_len {stock_len} collided");
    }

    for rank in [
        "AC", "2C", "3C", "4C", "5C", "6C", "7C", "8C", "9C", "10C", "JC", "QC", "KC",
    ] {
        let key = Position::from_piles(&table(&slots_a, &full_stock, rank))
            .unwrap()
            .key();
        assert!(keys.insert(key), "waste {rank} collided");
    }

    assert_eq!(keys.len(), 1 + POSITIONS + 2 + 13);

    let overfull_stock = repeated_cards("4H", position::STOCK_CAPACITY + 1);
    assert!(Position::from_piles(&table(&slots_a, &overfull_stock, "")).is_none());
}
