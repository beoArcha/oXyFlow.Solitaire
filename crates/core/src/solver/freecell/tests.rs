use super::*;
use crate::game::{FreeCellCells, FreeCellRules, Game, GameOptions, Variant, deal_with};
use crate::games::freecell::{FreeCell, freecell_run_capacity};
use crate::pile::PileSnapshot;
use crate::solver::search::{Outcome, Strategy, run};
use crate::solver::tests::{check_steps, no_finish, pile, run_of, same_moves, walk};
use crate::solver::{DEFAULT_FREECELL_NODES, SolveBudget, Verdict, report_from_with};
use crate::test_support::normalized;
use std::time::{Duration, Instant};

fn make(rules: FreeCellRules, cells: FreeCellCells, game: &dyn Game) -> Option<Position> {
    Position::from_piles(rules, cells, &game.piles())
}

#[test]
fn direct_steps_are_the_engine_moves() {
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        walk(Variant::FreeCell(rules), |game, seed, history| {
            let position = make(rules, FreeCellCells::Four, game).unwrap();
            let mut steps = Vec::new();
            position.direct(&mut steps);
            let model = steps
                .iter()
                .filter_map(|&step| position.engine_move(step))
                .map(|mv| normalized(mv, &position.len, position.first_free_cell()))
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .map(|mv| normalized(mv, &position.len, position.first_free_cell()))
                .collect();
            same_moves(
                model,
                engine,
                &format!("{rules:?} seed {seed} after {}", history.len()),
            );
        });
    }
}

#[test]
fn steps_play_legally_and_reach_the_engine_position() {
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        check_steps(Variant::FreeCell(rules), |game| {
            make(rules, FreeCellCells::Four, game)
        });
    }
}

fn spades_behind_cells(cells: usize) -> Vec<PileSnapshot> {
    let mut piles = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(PileRef::Tableau(0), "", "AS 2S"),
    ];
    for (i, card) in ["7S", "8S", "9S", "10S", "JS", "QS", "KS"]
        .iter()
        .enumerate()
    {
        piles.push(pile(
            PileRef::Tableau(u8::try_from(i + 1).unwrap()),
            "",
            card,
        ));
    }
    for (i, card) in ["3S", "4S", "5S", "6S"].iter().take(cells).enumerate() {
        piles.push(pile(PileRef::Cell(u8::try_from(i).unwrap()), "", card));
    }
    piles
}

#[test]
fn four_full_cells_and_no_empty_column_are_a_dead_end() {
    let position = Position::from_piles(
        FreeCellRules::Classic,
        FreeCellCells::Four,
        &spades_behind_cells(4),
    )
    .unwrap();
    let searched = run(Strategy::BestFirst, &position, 1_000, &no_finish);
    assert!(matches!(searched.outcome, Outcome::Exhausted));
}

#[test]
fn a_free_cell_makes_the_same_layout_winnable() {
    let mut piles = spades_behind_cells(3);
    piles.retain(|snapshot| snapshot.pile != PileRef::Tableau(1));
    piles.push(pile(PileRef::Tableau(1), "", "7S 6S"));
    let position = Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four, &piles)
        .unwrap();
    let searched = run(Strategy::BestFirst, &position, 10_000, &no_finish);
    assert!(matches!(searched.outcome, Outcome::Won(_)));
}

#[test]
fn capacity_counts_free_cells_and_empty_columns_and_matches_the_engine() {
    for cells in FreeCellCells::ALL {
        let options = GameOptions {
            freecell_cells: cells,
            ..GameOptions::DEFAULT
        };
        let mut engine = FreeCell::deal_with(FreeCellRules::BakersGame, 1, options);
        let mut piles = vec![pile(PileRef::Tableau(0), "", "KS")];
        for i in 0..u8::try_from(cells.count()).unwrap() {
            piles.push(pile(PileRef::Cell(i), "", ""));
        }
        let position =
            Position::from_piles(FreeCellRules::BakersGame, cells, &piles).unwrap();
        assert_eq!(position.capacity(false), freecell_run_capacity(cells.count(), 7, false));
        assert_eq!(position.capacity(true), freecell_run_capacity(cells.count(), 7, true));

        let game_piles = engine.piles();
        let dealt_pos =
            Position::from_piles(FreeCellRules::BakersGame, cells, &game_piles).unwrap();
        assert_eq!(dealt_pos.capacity(false), freecell_run_capacity(cells.count(), 0, false));
        let mv = Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Cell(0),
            count: 1,
        };
        assert_eq!(engine.apply(mv), Ok(()));
        let after_pos =
            Position::from_piles(FreeCellRules::BakersGame, cells, &engine.piles()).unwrap();
        assert_eq!(
            after_pos.capacity(false),
            freecell_run_capacity(cells.count() - 1, 0, false)
        );
    }
}

#[test]
fn cell_and_column_order_do_not_change_the_key() {
    let a = vec![
        pile(PileRef::Tableau(0), "", "KS QH"),
        pile(PileRef::Tableau(1), "", "5D"),
        pile(PileRef::Cell(0), "", "2C"),
        pile(PileRef::Cell(2), "", "9H"),
    ];
    let b = vec![
        pile(PileRef::Tableau(5), "", "KS QH"),
        pile(PileRef::Tableau(2), "", "5D"),
        pile(PileRef::Cell(3), "", "2C"),
        pile(PileRef::Cell(1), "", "9H"),
    ];
    let key = |piles: &[PileSnapshot]| {
        Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four, piles)
            .unwrap()
            .key()
    };
    assert_eq!(key(&a), key(&b));
}

#[test]
fn falling_columns_are_a_forced_finish() {
    let piles = vec![
        pile(PileRef::Tableau(0), "", "KS 9H 4C"),
        pile(PileRef::Tableau(1), "", "QD 7S 2H"),
    ];
    assert!(
        Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four, &piles)
            .unwrap()
            .columns_descend()
    );
    let piles = vec![pile(PileRef::Tableau(0), "", "4C 9H")];
    assert!(
        !Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four, &piles)
            .unwrap()
            .columns_descend()
    );
}

#[test]
fn solver_handles_bakers_game_and_fewer_cells() {
    let options = GameOptions {
        freecell_cells: FreeCellCells::One,
        ..GameOptions::DEFAULT
    };
    let one_cell_bakers = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(PileRef::Foundation(3), "", "AS 2S 3S 4S 5S 6S 7S 8S 9S"),
        pile(PileRef::Tableau(0), "", "KS QS JS 10S"),
        pile(PileRef::Cell(0), "", ""),
    ];
    let pos = Position::from_piles(FreeCellRules::BakersGame, FreeCellCells::One, &one_cell_bakers)
        .unwrap();
    let searched = run(Strategy::BestFirst, &pos, 1_000, &no_finish);
    assert!(matches!(searched.outcome, Outcome::Won(_)));

    let report = report_from_with(
        Variant::FreeCell(FreeCellRules::BakersGame),
        0,
        options,
        &[],
        SolveBudget::nodes(2_000),
    );
    if let Verdict::Winnable { moves } = report.verdict {
        let mut game = deal_with(Variant::FreeCell(FreeCellRules::BakersGame), 0, options);
        assert!(moves.iter().all(|&mv| game.apply(mv).is_ok()) && game.is_won());
    }
}

#[test]
#[ignore = "benchmark: run with --release -- --ignored --nocapture"]
fn measure_freecell_family_and_cell_counts() {
    const SEEDS: u64 = 50;
    let budget = SolveBudget::nodes(DEFAULT_FREECELL_NODES);
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        for cells in FreeCellCells::ALL {
            let options = GameOptions {
                freecell_cells: cells,
                ..GameOptions::DEFAULT
            };
            let (mut won, mut lost, mut unknown, mut nodes) = (0_u32, 0_u32, 0_u32, 0_u64);
            let mut total = Duration::ZERO;
            let mut slowest = Duration::ZERO;
            for seed in 0..SEEDS {
                let started = Instant::now();
                let report = report_from_with(
                    Variant::FreeCell(rules),
                    seed,
                    options,
                    &[],
                    budget,
                );
                let took = started.elapsed();
                total += took;
                slowest = slowest.max(took);
                nodes += report.nodes;
                match report.verdict {
                    Verdict::Winnable { .. } => won += 1,
                    Verdict::Unwinnable => lost += 1,
                    Verdict::Unknown => unknown += 1,
                }
            }
            println!(
                "{rules:?} {} cells: won {won} lost {lost} unknown {unknown} | avg {:.1} ms, slowest {:.1} ms, avg {} nodes",
                cells.count(),
                total.as_secs_f64() * 1000.0 / SEEDS as f64,
                slowest.as_secs_f64() * 1000.0,
                nodes / SEEDS,
            );
        }
    }
}
