use super::*;
use crate::game::{Game, SuitCount, Variant};
use crate::pile::PileSnapshot;
use crate::solver::search::{Outcome, PrunedOutcome, Strategy, run, run_pruned};
use crate::solver::tests::{NO_FINISH, check_steps, pile, run_of, same_moves, walk};
use crate::test_support::normalized;

const SUITS: [SuitCount; 3] = [SuitCount::One, SuitCount::Two, SuitCount::Four];

fn make(game: &dyn Game) -> Option<Position> {
    Position::from_piles(&game.piles())
}

#[test]
fn direct_steps_are_the_engine_moves() {
    for suits in SUITS {
        walk(Variant::Spider(suits), |game, seed, history| {
            let position = make(game).unwrap();
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .map(|mv| normalized(mv, &position.len, None))
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .map(|mv| normalized(mv, &position.len, None))
                .collect();
            same_moves(
                model,
                engine,
                &format!("{suits:?} seed {seed} after {}", history.len()),
            );
        });
    }
}

#[test]
fn steps_play_legally_and_reach_the_engine_position() {
    for suits in SUITS {
        check_steps(Variant::Spider(suits), make);
    }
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
    let searched = run(Strategy::DepthFirst, &position, 10_000, NO_FINISH);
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
    let searched = run(Strategy::DepthFirst, &position, 10_000, NO_FINISH);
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
    assert_eq!((position.len[0], position.hidden[0]), (1, 0));
    assert_eq!(position.len[1], 0);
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
    let searched = run_pruned(&position, 10_000, NO_FINISH, super::search_multi);
    assert!(matches!(searched.outcome, Outcome::OutOfBudget));
}

#[test]
fn multi_suit_search_wins_known_deals_and_tiny_budget_gives_unknown() {
    use crate::solver::{SolveBudget, Verdict, replays_to_win, solve, solve_report};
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
    let searched = run_pruned(&position, 10_000, NO_FINISH, super::search_multi);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 1);
    for suits in [SuitCount::Two, SuitCount::Four] {
        let via_piles = crate::solver::position_search::search_from_piles(
            Variant::Spider(suits),
            &piles,
            None,
            crate::solver::SolveBudget::nodes(10_000),
            NO_FINISH,
        );
        assert!(matches!(via_piles.outcome, Outcome::Exhausted(_)));
        assert_eq!(via_piles.nodes, 1);
    }
    let direct = super::search_multi(&position, &[], 1, NO_FINISH);
    assert!(matches!(direct.outcome, PrunedOutcome::OutOfBudget));
}
