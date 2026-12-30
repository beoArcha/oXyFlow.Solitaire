//! The aids that need a solver in the Monte Carlo family, each game with its rule option off and on:
//! new games that can be won, and the best move from the middle of a game.

use oxysol_core::{GameOptions, MonteCarloRules, Move, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::effect::Effect;
use crate::i18n::t;
use crate::input::Input;
use crate::settings::Settings;
use crate::solver::{DealCheck, Lane, Proof, Query, solve_query};
use crate::storage::memory::{HistoryRow, MemoryStorage, SavedDeals};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, TRUE_COLOR};

const FAMILY: [Variant; 3] = [
    Variant::MonteCarlo(MonteCarloRules::Classic),
    Variant::MonteCarlo(MonteCarloRules::Thirteens),
    Variant::Nestor,
];

const MOVES_BEFORE_THE_SAVE: usize = 5;

fn rule_sets() -> impl Iterator<Item = (Variant, GameOptions)> {
    FAMILY.into_iter().flat_map(|variant| {
        let changed = GameOptions {
            monte_carlo_auto_close: true,
            nestor_reserve_row: true,
            ..GameOptions::DEFAULT
        };
        [GameOptions::DEFAULT, changed.for_variant(variant)].map(|options| (variant, options))
    })
}

fn query(variant: Variant, seed: u64, options: GameOptions, played: &[Move]) -> Query {
    Query {
        id: 0,
        variant,
        seed,
        options,
        played: played.to_vec(),
    }
}

fn won_line(query: &Query) -> Option<Vec<Move>> {
    let answer = solve_query(query, &|| false);
    (answer.proof == Proof::Winnable).then_some(answer.moves)
}

fn resumed(session: &Session) -> Harness {
    let storage = MemoryStorage {
        saved: SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 1_000,
            undo_allowed: true,
        }),
        history: vec![HistoryRow::open(1, session.variant(), session.seed())],
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 130, 40);
    h.app.apply(Effect::Resume);
    h.send(Input::Tick);
    h
}

#[test]
fn only_winnable_deals_are_searched_under_the_chosen_rules() {
    for (variant, options) in rule_sets() {
        let storage = MemoryStorage {
            settings: Some(Settings {
                winnable_only: true,
                game_options: options,
                ..Settings::default()
            }),
            ..MemoryStorage::default()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 130, 40);
        h.solver.borrow_mut().accept_nth = Some(2);
        h.press(KeyCode::Enter);
        h.focus_game_variant(variant);
        assert!(!h.text().contains(&*t("menu.winnable.no_search_hint")));
        h.press(KeyCode::Enter);
        assert_eq!(h.app.screen(), Screen::Board, "{variant:?}");
        let submitted = h.solver.borrow().submitted.clone();
        assert!(submitted.len() >= 2, "{variant:?}");
        for sent in &submitted {
            assert_eq!((sent.variant, sent.options), (variant, options));
        }
        assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
        assert_eq!(
            h.app.board().session().map(Session::seed),
            Some(submitted[1].seed)
        );
    }
}

#[test]
fn the_best_moves_from_the_middle_of_a_game_win_it() {
    for (variant, options) in rule_sets() {
        let (seed, line) = (0..20)
            .find_map(|seed| Some((seed, won_line(&query(variant, seed, options, &[]))?)))
            .unwrap();
        let mut session = Session::with_options(variant, seed, options);
        for &mv in &line[..MOVES_BEFORE_THE_SAVE] {
            session.apply(mv).unwrap();
        }
        let rest = won_line(&query(variant, seed, options, session.played())).unwrap();
        let mut h = resumed(&session);
        h.solver.borrow_mut().position_proof = Some(Proof::Winnable);
        h.solver.borrow_mut().position_moves = Some(rest.clone());
        for (step, &wanted) in rest.iter().enumerate() {
            h.type_char('b');
            h.send(Input::Tick);
            assert_eq!(
                h.app.board().shown_hint(),
                Some(wanted),
                "{variant:?} {step}"
            );
            h.app.board_mut().apply_test_move(wanted).unwrap();
            h.send(Input::Tick);
        }
        assert!(h.app.board().is_won(), "{variant:?} {options:?}");
        let asked = h.solver.borrow().submitted.clone();
        let of_the_position: Vec<&Query> = asked
            .iter()
            .filter(|sent| sent.lane() == Lane::Position)
            .collect();
        assert_eq!(
            of_the_position.len(),
            1,
            "{variant:?}: one search is enough"
        );
        assert_eq!(of_the_position[0].options, options);
        assert_eq!(of_the_position[0].played, line[..MOVES_BEFORE_THE_SAVE]);
    }
}
