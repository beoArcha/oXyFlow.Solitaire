//! The solver of the Monte Carlo family as the game uses it, for every variant and every value of its
//! option: positions in the middle of a game, after gaps closed and after an undo, wins played to
//! their end on the engine, and the stop.

use oxysol_core::solver::{STOP_POLL_NODES, solve_from_piles};
use oxysol_core::{
    GameOptions, HintKnowledge, MonteCarloRules, Move, Report, Session, SolveBudget, Variant,
    Verdict, solve_stoppable_with,
};
use std::cell::Cell;

const CLASSIC: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
const THIRTEENS: Variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);

const DEFAULT: GameOptions = GameOptions::DEFAULT;
const AUTO_CLOSE: GameOptions = GameOptions {
    monte_carlo_auto_close: true,
    ..DEFAULT
};
const RESERVE_ROW: GameOptions = GameOptions {
    nestor_reserve_row: true,
    ..DEFAULT
};

const RULE_SETS: [(Variant, GameOptions); 6] = [
    (CLASSIC, DEFAULT),
    (CLASSIC, AUTO_CLOSE),
    (THIRTEENS, DEFAULT),
    (THIRTEENS, AUTO_CLOSE),
    (Variant::Nestor, DEFAULT),
    (Variant::Nestor, RESERVE_ROW),
];

const DEALS: u64 = 12;
/// A choice of moves that is not the same at every step and needs no random numbers.
const MOVE_STRIDE: usize = 7;

fn solve(session: &Session, stop: &dyn Fn() -> bool) -> Report {
    let budget = SolveBudget::default_for_with(session.variant(), session.options());
    solve_stoppable_with(
        session.variant(),
        session.seed(),
        session.options(),
        session.played(),
        budget,
        stop,
    )
}

fn answer(session: &Session) -> Report {
    solve(session, &|| false)
}

fn play(session: &mut Session, moves: &[Move]) {
    for &mv in moves {
        assert_eq!(session.apply(mv), Ok(()));
    }
}

fn undo(session: &mut Session, moves: usize) {
    for _ in 0..moves {
        assert_eq!(session.undo(), Ok(true));
    }
}

/// Plays the win in `report` to its end on the engine and takes it back again.
fn assert_wins(session: &mut Session, report: &Report, context: &str) {
    assert!(
        matches!(report.verdict, Verdict::Winnable { .. }),
        "{context}: {:?}",
        report.verdict
    );
    if let Verdict::Winnable { moves } = &report.verdict {
        play(session, moves);
        assert!(session.game().is_won(), "{context}");
        undo(session, moves.len());
    }
}

#[test]
fn every_position_on_a_winning_line_is_won_from_there() {
    for (variant, options) in RULE_SETS {
        let mut won = 0;
        for seed in 0..DEALS {
            let mut session = Session::with_options(variant, seed, options);
            let Verdict::Winnable { moves } = answer(&session).verdict else {
                continue;
            };
            won += 1;
            for (step, &mv) in moves.iter().enumerate() {
                session.apply(mv).unwrap();
                let context = format!("{variant:?} {options:?} seed {seed} step {step}");
                let report = answer(&session);
                assert_wins(&mut session, &report, &context);
            }
        }
        assert!(won > 0, "{variant:?} {options:?}");
    }
}

/// Other moves than the best ones lead away from the win. Every position on the way has a verdict, a
/// lost one is followed by lost ones only, and after the undo each answer is the one from before.
#[test]
fn a_game_played_on_and_taken_back_gives_the_same_answers() {
    for (variant, options) in RULE_SETS {
        let mut lost_from_a_win = 0;
        let mut closed_gaps = 0;
        for seed in 0..DEALS {
            let mut session = Session::with_options(variant, seed, options);
            let mut before = Vec::new();
            loop {
                let context = format!("{variant:?} {options:?} seed {seed} {}", before.len());
                let report = answer(&session);
                match report.verdict {
                    Verdict::Winnable { .. } => assert_wins(&mut session, &report, &context),
                    Verdict::Unwinnable => {}
                    Verdict::Unknown => panic!("{context}: no verdict"),
                }
                before.push(report);
                let moves = session.legal_moves();
                if moves.is_empty() {
                    break;
                }
                let mv = moves[before.len() * MOVE_STRIDE % moves.len()];
                closed_gaps += u32::from(mv == Move::Stock);
                session.apply(mv).unwrap();
            }
            let wins: Vec<bool> = before
                .iter()
                .map(|report| matches!(report.verdict, Verdict::Winnable { .. }))
                .collect();
            assert!(
                wins.is_sorted_by(|earlier, later| earlier >= later),
                "{wins:?}"
            );
            lost_from_a_win += u32::from(wins.first() != wins.last());
            let expected_redo = before.clone();
            before.pop();
            while let Some(expected) = before.pop() {
                undo(&mut session, 1);
                assert_eq!(answer(&session), expected, "{variant:?} seed {seed}");
            }
            if seed == 0 {
                for expected in expected_redo.into_iter().skip(1) {
                    assert_eq!(session.redo(), Ok(true));
                    assert_eq!(answer(&session), expected, "{variant:?} redo seed {seed}");
                }
            }
        }
        assert!(lost_from_a_win > 0, "{variant:?} {options:?}");
        let closes_by_hand = variant != Variant::Nestor && options.is_default();
        assert_eq!(closed_gaps > 0, closes_by_hand, "{variant:?} {options:?}");
    }
}

fn check_hints_and_piles(session: &mut Session, context: &str) {
    let budget = SolveBudget::default_for_with(session.variant(), session.options());
    let piles = session.game().piles();
    let direct = solve_from_piles(
        session.variant(),
        session.options(),
        &piles,
        session.game().stock_status(),
        budget,
    );
    let expected = answer(session).verdict;
    assert_eq!(direct, expected, "{context}: solve_from_piles");
    if let Verdict::Winnable { moves } = direct {
        let mut replay = session.game().fork();
        for mv in moves {
            assert_eq!(replay.apply(mv), Ok(()), "{context}: replay {mv:?}");
        }
        assert!(replay.is_won(), "{context}: replay did not win");
    }
    let legal = session.legal_moves().to_vec();
    for knowledge in [
        HintKnowledge::DEFAULT,
        HintKnowledge::Full,
        HintKnowledge::Rules,
    ] {
        assert_eq!(
            session.set_hint_knowledge(knowledge),
            Ok(()),
            "{context} {knowledge:?}"
        );
        if let Some(mv) = session.hint() {
            assert!(
                legal.contains(&mv),
                "{context} {knowledge:?}: illegal hint {mv:?}"
            );
            assert_eq!(
                session.game().fork().apply(mv),
                Ok(()),
                "{context} {knowledge:?}: hint rejected"
            );
        }
    }
}

/// Hints and `solve_from_piles` still name cards that are really on the table in the middle of a
/// game, after gaps are opened, after gaps are closed, and after an undo.
#[test]
fn hints_and_solve_from_piles_name_real_cards_after_gaps_and_undo() {
    for (variant, options) in RULE_SETS {
        let mut session = Session::with_options(variant, 1, options);
        let first = session.legal_moves()[0];
        session.apply(first).unwrap();
        check_hints_and_piles(&mut session, &format!("{variant:?} {options:?} after move"));
        if let Some(&close) = session.legal_moves().iter().find(|&&mv| mv == Move::Stock) {
            session.apply(close).unwrap();
            check_hints_and_piles(&mut session, &format!("{variant:?} {options:?} closed"));
            undo(&mut session, 1);
            check_hints_and_piles(&mut session, &format!("{variant:?} {options:?} undone"));
        } else {
            undo(&mut session, 1);
            check_hints_and_piles(&mut session, &format!("{variant:?} {options:?} undone"));
        }
    }
}

/// Searches large enough to trigger multiple stop polls for each set of rules, verifying both an
/// immediate stop and a mid-search stop without affecting the unstopped answer afterwards.
#[test]
fn a_search_under_every_option_stops_when_it_is_asked_to() {
    let seeds = [192, 18_191, 16, 20_321, 23_053, 24_531];
    for ((variant, options), seed) in RULE_SETS.into_iter().zip(seeds) {
        let context = format!("{variant:?} {options:?} seed {seed}");
        let session = Session::with_options(variant, seed, options);
        let whole = answer(&session);
        assert!(!whole.stopped, "{context}");
        let first = solve(&session, &|| true);
        assert_eq!(first.verdict, Verdict::Unknown, "{context}");
        assert!(first.stopped, "{context}");
        assert!(first.nodes <= STOP_POLL_NODES, "{context}");
        let asked = Cell::new(0u32);
        let second = solve(&session, &|| {
            asked.set(asked.get() + 1);
            asked.get() >= 2
        });
        assert_eq!(asked.get(), 2, "{context}: poll 2");
        assert_eq!(second.verdict, Verdict::Unknown, "{context}: poll 2");
        assert!(second.stopped, "{context}: poll 2");
        assert!(second.nodes <= 2 * STOP_POLL_NODES, "{context}: poll 2");
        assert_eq!(answer(&session), whole, "{context}: after a stop");
    }
}
