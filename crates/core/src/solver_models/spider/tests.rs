use super::*;
use crate::game::{GameOptions, SuitCount, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::{SolveBudget, Verdict, solve_from_piles};
use crate::solver_models::search::{Outcome, PrunedOutcome, Strategy, run, run_pruned};
use crate::solver_models::tests::{NO_HOOKS, pile, run_of, same_moves, walk_with};
use crate::test_support::normalized;

const SUITS: [SuitCount; 3] = [SuitCount::One, SuitCount::Two, SuitCount::Four];

fn check_direct_steps(options: GameOptions) {
    for suits in SUITS {
        walk_with(Variant::Spider(suits), options, |game, seed, history| {
            let position = Position::from_piles_with(&game.piles(), options).unwrap();
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let lens = position.columns.lens();
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            same_moves(
                model,
                engine,
                &format!(
                    "{suits:?} deal_empty={} seed {seed} after {}",
                    options.spider_deal_empty,
                    history.len()
                ),
            );
        });
    }
}

#[test]
fn direct_steps_are_the_engine_moves() {
    check_direct_steps(GameOptions::DEFAULT);
}

#[test]
fn direct_steps_are_the_engine_moves_with_deal_empty() {
    check_direct_steps(GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    });
}

fn seven_runs_home(extra: Vec<PileSnapshot>) -> Vec<PileSnapshot> {
    let mut piles: Vec<PileSnapshot> = (0..7)
        .map(|i| pile(PileRef::Foundation(i), "", &run_of('S', 1)))
        .collect();
    piles.extend(extra);
    piles
}

#[test]
fn the_last_run_without_its_ace_is_a_dead_end() {
    let piles = seven_runs_home(vec![
        pile(PileRef::Tableau(0), "", "KS"),
        pile(PileRef::Tableau(1), "", "KS QS"),
        pile(PileRef::Tableau(2), "", "JS 10S"),
        pile(PileRef::Tableau(3), "", "9S"),
    ]);
    let position = Position::from_piles(&piles).unwrap();
    let searched = run(Strategy::DepthFirst, &position, 10_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
}

#[test]
fn the_last_run_with_its_ace_is_won_and_collected() {
    let piles = seven_runs_home(vec![
        pile(PileRef::Tableau(0), "", "KS QS JS 10S"),
        pile(PileRef::Tableau(1), "", "9S 8S 7S"),
        pile(PileRef::Tableau(2), "", "6S 5S 4S 3S 2S"),
        pile(PileRef::Tableau(3), "", "AS"),
    ]);
    let position = Position::from_piles(&piles).unwrap();
    assert_eq!(position.removed, 7);
    let searched = run(Strategy::DepthFirst, &position, 10_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Won(_)));
}

#[test]
fn a_complete_run_is_collected_and_uncovers_a_face_down_card() {
    let long = "KS QS JS 10S 9S 8S 7S 6S 5S 4S 3S 2S";
    let piles = vec![
        pile(PileRef::Tableau(0), "4H", long),
        pile(PileRef::Tableau(1), "", "AS"),
    ];
    let mut position = Position::from_piles(&piles).unwrap();
    position.move_run(1, 0, 1);
    assert_eq!(position.removed, 1);
    assert_eq!(
        (position.columns.len(0), position.columns.hidden(0)),
        (1, 0)
    );
    assert_eq!(position.columns.len(1), 0);
}

#[test]
fn only_the_same_suit_tail_moves_together() {
    let piles = vec![pile(PileRef::Tableau(0), "", "9H 8S 7S 6H 5H")];
    let position = Position::from_piles(&piles).unwrap();
    assert_eq!(position.run_len(0), 2);
}

#[test]
fn multi_suit_search_never_reports_exhausted() {
    let piles = seven_runs_home(vec![
        pile(PileRef::Tableau(0), "", "KS"),
        pile(PileRef::Tableau(1), "", "KS QS"),
        pile(PileRef::Tableau(2), "", "JS 10S"),
        pile(PileRef::Tableau(3), "", "9S"),
    ]);
    let position = Position::from_piles(&piles).unwrap();
    let searched = run_pruned(&position, 10_000, NO_HOOKS, super::search_multi);
    assert!(matches!(searched.outcome, Outcome::OutOfBudget));
}

#[test]
fn multi_suit_search_wins_known_deals_and_tiny_budget_gives_unknown() {
    use crate::solver::{replays_to_win, solve, solve_report};
    for (suits, seed) in [(SuitCount::Two, 286), (SuitCount::Four, 45)] {
        let variant = Variant::Spider(suits);
        let report = solve_report(variant, seed, SolveBudget::default_for(variant));
        let Verdict::Winnable { moves } = report.verdict else {
            panic!("{variant:?} seed {seed} should be winnable");
        };
        assert!(replays_to_win(variant, seed, &moves));
        assert_eq!(
            solve(variant, seed, SolveBudget::nodes(20)),
            Verdict::Unknown
        );
    }
}

#[test]
fn position_with_stock_and_under_ten_tableau_cards_is_dead() {
    let piles = vec![
        pile(PileRef::Stock, "AS 2S 3S 4S 5S 6S 7S 8S 9S 10S", ""),
        pile(PileRef::Tableau(0), "", "KS"),
        pile(PileRef::Tableau(1), "", "QS"),
    ];
    let position = Position::from_piles(&piles).unwrap();
    assert!(position.is_dead());
    let searched = run_pruned(&position, 10_000, NO_HOOKS, super::search_multi);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 1);
    let direct = super::search_multi(&position, &[], 1, NO_HOOKS);
    assert!(matches!(direct.outcome, PrunedOutcome::OutOfBudget));
}

#[test]
fn position_with_stock_and_under_ten_tableau_cards_is_winnable_with_deal_empty() {
    let piles = seven_runs_home(vec![
        pile(PileRef::Stock, "AS 2S 3S 4S 5S 6S 7S 8S 9S 10S", ""),
        pile(PileRef::Tableau(0), "", "KS QS JS"),
    ]);
    let options = GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    };
    let position = Position::from_piles_with(&piles, options).unwrap();
    assert!(!position.is_dead());
    assert!(position.can_deal());
    let single = run(Strategy::DepthFirst, &position, 10_000, NO_HOOKS);
    assert!(matches!(single.outcome, Outcome::Won(_)));
    let multi = run_pruned(&position, 10_000, NO_HOOKS, super::search_multi);
    assert!(matches!(multi.outcome, Outcome::Won(_)));
    for suits in SUITS {
        let via_piles = solve_from_piles(
            Variant::Spider(suits),
            options,
            &piles,
            None,
            SolveBudget::nodes(10_000),
        );
        assert!(matches!(via_piles, Verdict::Winnable { .. }), "{suits:?}");
    }
}

/// A stock that ends in the middle of a row deals onto the first three columns only.
fn with_three_stock_cards(columns: &[(u8, &str)]) -> Position {
    let mut piles = vec![pile(PileRef::Stock, "AS 2S 3S", "")];
    let on_table = columns.iter();
    piles.extend(on_table.map(|&(column, cards)| pile(PileRef::Tableau(column), "", cards)));
    Position::from_piles(&piles).unwrap()
}

#[test]
fn only_columns_that_get_a_stock_card_keep_their_place_in_the_key() {
    let key = |columns: &[(u8, &str)]| with_three_stock_cards(columns).key();
    assert_ne!(key(&[(0, "KS"), (2, "9S")]), key(&[(2, "KS"), (0, "9S")]));
    assert_ne!(key(&[(2, "KS"), (3, "9S")]), key(&[(3, "KS"), (2, "9S")]));
    assert_eq!(key(&[(3, "KS"), (9, "9S")]), key(&[(9, "KS"), (3, "9S")]));
    let quick = |columns: &[(u8, &str)]| with_three_stock_cards(columns).with_columns_alike();
    assert_eq!(
        quick(&[(0, "KS"), (2, "9S")]).key(),
        quick(&[(2, "KS"), (0, "9S")]).key()
    );
}

#[test]
fn every_empty_column_that_gets_a_stock_card_is_a_target_and_one_of_the_others() {
    let position = with_three_stock_cards(&[(1, "KS"), (4, "9S 5S")]);
    let repeated = |position: &Position| -> Vec<usize> {
        let empty = (0..COLUMNS).filter(|&column| position.columns.is_empty(column));
        empty
            .filter(|&column| position.repeats_an_empty_column(column))
            .collect()
    };
    assert_eq!(repeated(&position), [5, 6, 7, 8, 9]);
    assert_eq!(
        repeated(&position.with_columns_alike()),
        [2, 3, 5, 6, 7, 8, 9]
    );
}

#[test]
fn a_whole_column_only_swaps_places_beyond_the_columns_that_get_a_stock_card() {
    let position = with_three_stock_cards(&[(1, "KS"), (4, "9S")]);
    assert!(position.swaps_alike_columns(4, 3, 1));
    assert!(!position.swaps_alike_columns(4, 2, 1));
    assert!(!position.swaps_alike_columns(1, 3, 1));
    assert!(position.with_columns_alike().swaps_alike_columns(1, 2, 1));
}
