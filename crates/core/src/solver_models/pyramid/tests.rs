use super::*;
use crate::game::{Game, PyramidRules, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::search::{Outcome, Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, pile, same_moves, walk};

const RULES: [PyramidRules; 2] = [PyramidRules::Relaxed, PyramidRules::Classic];

fn make(rules: PyramidRules) -> impl Fn(&dyn Game) -> Option<Position> {
    move |game| {
        let recycles = game.stock_status().and_then(|status| status.recycles_left);
        Position::from_piles(rules, &game.piles(), recycles.unwrap_or(0))
    }
}

#[test]
fn direct_steps_are_the_engine_moves() {
    for rules in RULES {
        walk(Variant::Pyramid(rules), |game, seed, history| {
            let position = make(rules)(game).unwrap();
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .collect();
            same_moves(
                model,
                game.legal_moves(),
                &format!("{rules:?} seed {seed} after {}", history.len()),
            );
        });
    }
}

#[test]
fn cover_table_matches_the_pyramid_shape() {
    assert_eq!(position::COVERS[0], 0b110);
    assert!(position::COVERS[21..].iter().all(|&mask| mask == 0));
    assert_eq!(position::PLACES[27], (6, 6));
    assert_eq!(position::PLACES[3], (2, 0));
    assert_eq!(dead::BLOCKED[0], ((1u32 << position::POSITIONS) - 1) ^ 1);
    assert_eq!(dead::BLOCKED[1].count_ones(), 21);
    assert_eq!(
        dead::BLOCKED[21],
        (1 << 0) | (1 << 1) | (1 << 3) | (1 << 6) | (1 << 10) | (1 << 15)
    );
    for a in 0..position::POSITIONS {
        assert_eq!(dead::BLOCKED[a] & (1 << a), 0);
        for b in 0..position::POSITIONS {
            assert_eq!(
                dead::BLOCKED[a] & (1 << b) != 0,
                dead::BLOCKED[b] & (1 << a) != 0
            );
        }
    }
}

fn small_pyramid(extra: Vec<PileSnapshot>) -> Vec<PileSnapshot> {
    let slot = |row, index| PileRef::Pyramid { row, index };
    let mut piles = vec![
        pile(slot(0, 0), "", "6S"),
        pile(slot(1, 0), "", "7C"),
        pile(slot(1, 1), "", "KD"),
        pile(PileRef::Waste, "", "6H"),
    ];
    piles.extend(extra);
    piles
}

fn search(piles: &[PileSnapshot]) -> Outcome {
    let position = Position::from_piles(PyramidRules::Relaxed, piles, 2).unwrap();
    run(Strategy::DepthFirst, &position, 10_000, NO_HOOKS).outcome
}

#[test]
fn a_card_without_a_second_partner_is_unwinnable() {
    assert!(matches!(
        search(&small_pyramid(vec![])),
        Outcome::Exhausted(_)
    ));
}

#[test]
fn the_missing_partner_in_the_stock_makes_it_winnable() {
    let piles = small_pyramid(vec![pile(PileRef::Stock, "", "7D")]);
    assert!(matches!(search(&piles), Outcome::Won(_)));
}

#[test]
fn a_pyramid_card_nothing_can_pair_with_is_dead_in_every_driver() {
    let slot = PileRef::Pyramid { row: 0, index: 0 };
    let piles = vec![pile(slot, "", "5S"), pile(PileRef::Stock, "", "2H")];
    let position = Position::from_piles(PyramidRules::Relaxed, &piles, 2).unwrap();
    assert!(position.is_dead());
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    assert_eq!(steps.iter().collect::<Vec<_>>(), vec![Step::Draw]);
    for strategy in [Strategy::DepthFirst, Strategy::BestFirst] {
        let searched = run(strategy, &position, 10_000, NO_HOOKS);
        assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
        assert_eq!(searched.nodes, 1);
    }
}

#[test]
fn classic_with_an_unmatched_talon_card_is_exhausted_by_search() {
    let piles = vec![pile(PileRef::Stock, "", "5S")];
    let classic = Position::from_piles(PyramidRules::Classic, &piles, 0).unwrap();
    assert!(!classic.is_dead());
    let searched = run(Strategy::DepthFirst, &classic, 10_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
    assert_eq!(searched.nodes, 2);

    let relaxed = Position::from_piles(PyramidRules::Relaxed, &piles, 2).unwrap();
    assert!(relaxed.is_won());
    assert!(!relaxed.is_dead());
}

#[test]
fn a_card_whose_only_partners_are_blocked_by_it_is_dead() {
    let slot = |row, index| PileRef::Pyramid { row, index };
    let piles = vec![
        pile(slot(0, 0), "", "6S"),
        pile(slot(1, 0), "", "7C"),
        pile(slot(1, 1), "", "KD"),
    ];
    for rules in RULES {
        let recycles = if rules == PyramidRules::Relaxed { 2 } else { 0 };
        let position = Position::from_piles(rules, &piles, recycles).unwrap();
        assert!(position.is_dead(), "{rules:?}");
    }
}

#[test]
fn a_synthetic_pyramid_with_a_hole_is_not_falsely_marked_dead() {
    let slot = |row, index| PileRef::Pyramid { row, index };
    let piles = vec![pile(slot(0, 0), "", "6S"), pile(slot(2, 0), "", "7C")];
    let position = Position::from_piles(PyramidRules::Relaxed, &piles, 2).unwrap();
    assert!(!position.is_dead());
    assert!(matches!(search(&piles), Outcome::Won(_)));
}

#[test]
fn kings_are_removed_at_once() {
    let piles = small_pyramid(vec![]);
    let mut position = Position::from_piles(PyramidRules::Relaxed, &piles, 2).unwrap();
    let mut moves = Vec::new();
    position.settle(&mut moves);
    assert_eq!(moves.len(), 1);
    assert_eq!(position.mask.count_ones(), 2);
}

#[test]
fn a_king_that_the_winning_removal_uncovers_stays() {
    let slot = PileRef::Pyramid { row: 0, index: 0 };
    let piles = vec![pile(slot, "", "6S"), pile(PileRef::Stock, "", "KD 7C")];
    let Outcome::Won(moves) = search(&piles) else {
        panic!("the pair clears the pyramid");
    };
    assert_eq!(moves.len(), 1);
}
