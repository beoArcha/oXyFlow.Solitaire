use super::*;
use crate::game::{FreeCellCells, FreeCellRules, Game, GameOptions, Variant, deal_with};
use crate::games::freecell::FreeCell;
use crate::pile::{PileRef, PileSnapshot};
use crate::rules::{EmptyColumn, RunTarget, freecell_run_capacity};
use crate::solver::{SolveBudget, Verdict, report_from_with};
use crate::solver_models::recipe::{FromStart, Start};
use crate::solver_models::search::{Outcome, Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, pile, run_of, same_moves, walk_with};
use crate::test_support::normalized;

fn make(rules: FreeCellRules, cells: usize, game: &dyn Game) -> Option<Position> {
    Position::from_piles(rules, cells, &game.piles())
}

fn options_with(cells: FreeCellCells) -> GameOptions {
    GameOptions {
        freecell_cells: cells,
        ..GameOptions::DEFAULT
    }
}

fn freecell_option_cases() -> Vec<(FreeCellRules, GameOptions)> {
    let mut cases = Vec::new();
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        for cells in FreeCellCells::ALL {
            cases.push((rules, options_with(cells)));
        }
    }
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        cases.push((rules, GameOptions::DEFAULT));
    }
    cases
}

#[test]
fn direct_steps_are_the_engine_moves() {
    for (rules, options) in freecell_option_cases() {
        let cells = rules.cell_count(options);
        walk_with(Variant::FreeCell(rules), options, |game, seed, history| {
            let position = make(rules, cells, game).unwrap();
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let lens = position.columns.lens();
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .map(|mv| {
                    normalized(
                        mv,
                        &lens[..position.column_count],
                        position.first_free_cell(),
                    )
                })
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .map(|mv| {
                    normalized(
                        mv,
                        &lens[..position.column_count],
                        position.first_free_cell(),
                    )
                })
                .collect();
            same_moves(
                model,
                engine,
                &format!("{rules:?} {options:?} seed {seed} after {}", history.len()),
            );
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
        FreeCellCells::Four.count(),
        &spades_behind_cells(4),
    )
    .unwrap();
    let searched = run(Strategy::BestFirst, &position, 1_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Exhausted(_)));
}

#[test]
fn a_free_cell_makes_the_same_layout_winnable() {
    let mut piles = spades_behind_cells(3);
    piles.retain(|snapshot| snapshot.pile != PileRef::Tableau(1));
    piles.push(pile(PileRef::Tableau(1), "", "7S 6S"));
    let position =
        Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), &piles).unwrap();
    let searched = run(Strategy::BestFirst, &position, 10_000, NO_HOOKS);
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
            Position::from_piles(FreeCellRules::BakersGame, cells.count(), &piles).unwrap();
        assert_eq!(
            position.capacity(RunTarget::Occupied),
            freecell_run_capacity(EmptyColumn::Any, cells.count(), 7, RunTarget::Occupied)
        );
        assert_eq!(
            position.capacity(RunTarget::Empty),
            freecell_run_capacity(EmptyColumn::Any, cells.count(), 7, RunTarget::Empty)
        );

        let game_piles = engine.piles();
        let dealt_pos =
            Position::from_piles(FreeCellRules::BakersGame, cells.count(), &game_piles).unwrap();
        assert_eq!(
            dealt_pos.capacity(RunTarget::Occupied),
            freecell_run_capacity(EmptyColumn::Any, cells.count(), 0, RunTarget::Occupied)
        );
        let mv = Move::Transfer {
            from: PileRef::Tableau(0),
            to: PileRef::Cell(0),
            count: 1,
        };
        assert_eq!(engine.apply(mv), Ok(()));
        let after_pos =
            Position::from_piles(FreeCellRules::BakersGame, cells.count(), &engine.piles())
                .unwrap();
        assert_eq!(
            after_pos.capacity(RunTarget::Occupied),
            freecell_run_capacity(EmptyColumn::Any, cells.count() - 1, 0, RunTarget::Occupied)
        );
    }
}

fn same_suit_run_piles(cells: FreeCellCells) -> Vec<PileSnapshot> {
    let mut piles = vec![
        pile(PileRef::Tableau(0), "", "7S 6S 5S"),
        pile(PileRef::Tableau(1), "", "8S"),
    ];
    for (i, card) in ["2C", "3C", "4C", "5C", "6C", "7C"].iter().enumerate() {
        piles.push(pile(
            PileRef::Tableau(u8::try_from(i + 2).unwrap()),
            "",
            card,
        ));
    }
    for i in 0..u8::try_from(cells.count()).unwrap() {
        piles.push(pile(PileRef::Cell(i), "", ""));
    }
    piles
}

#[test]
fn one_cell_cannot_move_a_run_of_three_onto_an_occupied_column() {
    let one = Position::from_piles(
        FreeCellRules::BakersGame,
        FreeCellCells::One.count(),
        &same_suit_run_piles(FreeCellCells::One),
    )
    .unwrap();
    assert_eq!(one.capacity(RunTarget::Occupied), 2);
    let mut steps = StepBuf::new();
    one.direct(&mut steps);
    assert!(
        !steps
            .iter()
            .any(|step| matches!(step, Step::Run { from: 0, to: 1, .. }))
    );

    let two = Position::from_piles(
        FreeCellRules::BakersGame,
        FreeCellCells::Two.count(),
        &same_suit_run_piles(FreeCellCells::Two),
    )
    .unwrap();
    assert_eq!(two.capacity(RunTarget::Occupied), 3);
    steps.clear();
    two.direct(&mut steps);
    assert!(steps.iter().any(|step| step
        == Step::Run {
            from: 0,
            to: 1,
            count: 3,
        }));
}

#[test]
fn from_start_requires_the_cell_count_option_to_match_the_piles() {
    let rules = FreeCellRules::Classic;
    let variant = Variant::FreeCell(rules);
    let options = options_with(FreeCellCells::Two);
    let game = deal_with(variant, 0, options);
    let piles = game.piles();
    let matching = Start {
        variant,
        options,
        piles: &piles,
        stock: None,
    };
    assert!(Position::from_start(&matching).is_some());
    let wrong = Start {
        variant,
        options: GameOptions::DEFAULT,
        piles: &piles,
        stock: None,
    };
    assert!(Position::from_start(&wrong).is_none());
}

#[test]
fn from_start_ignores_the_cell_option_for_eight_off_and_seahaven() {
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        let variant = Variant::FreeCell(rules);
        let game = deal_with(variant, 0, GameOptions::DEFAULT);
        let piles = game.piles();
        let start = Start {
            variant,
            options: options_with(FreeCellCells::One),
            piles: &piles,
            stock: None,
        };
        assert!(Position::from_start(&start).is_some(), "{rules:?}");
    }
}

#[test]
fn covers_every_freecell_cell_count() {
    for cells in FreeCellCells::ALL {
        assert!(covers(options_with(cells)), "{cells:?}");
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
        Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), piles)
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
        Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), &piles)
            .unwrap()
            .columns_descend()
    );
    let piles = vec![pile(PileRef::Tableau(0), "", "4C 9H")];
    assert!(
        !Position::from_piles(FreeCellRules::Classic, FreeCellCells::Four.count(), &piles)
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
    let pos = Position::from_piles(
        FreeCellRules::BakersGame,
        FreeCellCells::One.count(),
        &one_cell_bakers,
    )
    .unwrap();
    let searched = run(Strategy::BestFirst, &pos, 1_000, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Won(_)));

    let report = report_from_with(
        Variant::FreeCell(FreeCellRules::BakersGame),
        0,
        options,
        &[],
        SolveBudget::nodes(2_000),
        NO_HOOKS.stop,
    );
    if let Verdict::Winnable { moves } = report.verdict {
        let mut game = deal_with(Variant::FreeCell(FreeCellRules::BakersGame), 0, options);
        assert!(moves.iter().all(|&mv| game.apply(mv).is_ok()) && game.is_won());
    }
}

#[test]
fn solver_enforces_king_only_empty_columns_and_no_empty_doubling_for_eight_off_and_seahaven() {
    for rules in [FreeCellRules::EightOff, FreeCellRules::SeahavenTowers] {
        let cells = rules.cell_count(GameOptions::DEFAULT);
        let mut piles = vec![
            pile(PileRef::Foundation(0), "", &run_of('C', 1)),
            pile(PileRef::Foundation(1), "", &run_of('D', 1)),
            pile(PileRef::Foundation(2), "", &run_of('H', 1)),
            pile(PileRef::Foundation(3), "", "AS 2S 3S 4S 5S 6S 7S 8S"),
            pile(PileRef::Tableau(0), "", "KS QS JS 10S 9S"),
        ];
        for i in 0..u8::try_from(cells).unwrap() {
            piles.push(pile(PileRef::Cell(i), "", ""));
        }
        let pos = Position::from_piles(rules, cells, &piles).unwrap();
        assert_eq!(pos.capacity(RunTarget::Occupied), cells + 1);
        assert_eq!(pos.capacity(RunTarget::Empty), cells + 1);

        let mut steps = StepBuf::new();
        pos.direct(&mut steps);
        let empty_runs: Vec<u8> = steps
            .iter()
            .filter_map(|step| match step {
                Step::Run { to, count, .. } if pos.columns.is_empty(usize::from(to)) => Some(count),
                _ => None,
            })
            .collect();
        assert_eq!(empty_runs, vec![5]);
        let searched = run(Strategy::BestFirst, &pos, 1_000, NO_HOOKS);
        assert!(matches!(searched.outcome, Outcome::Won(_)));
    }
}

#[test]
fn solver_solves_and_replays_eight_off_and_seahaven_deals() {
    for (rules, seed) in [
        (FreeCellRules::EightOff, 0),
        (FreeCellRules::SeahavenTowers, 0),
    ] {
        let report = report_from_with(
            Variant::FreeCell(rules),
            seed,
            GameOptions::DEFAULT,
            &[],
            SolveBudget::default_for(Variant::FreeCell(rules)),
            NO_HOOKS.stop,
        );
        let Verdict::Winnable { moves } = report.verdict else {
            panic!("{rules:?} seed {seed} should be winnable");
        };
        let mut game = deal_with(Variant::FreeCell(rules), seed, GameOptions::DEFAULT);
        assert!(moves.iter().all(|&mv| game.apply(mv).is_ok()) && game.is_won());
    }
}
