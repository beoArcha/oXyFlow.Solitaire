//! The search for a winnable deal that a new game starts while `Winnable deals only` is on, by keys
//! and by mouse.

use std::time::Duration;

use oxysol_core::Move;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{Lane, Screen};
use tempfile::TempDir;

use crate::support::board::{
    KLONDIKE_ONE_LABEL, assert_header, assert_hidden, assert_shown, folder, returning,
};
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::{Harness, Setup};
use crate::support::solver::{Finding, SolverDesk};

/// How many seeds one search tries.
const SEEDS_OF_A_SEARCH: usize = 40;

/// How long a search works before its dialog appears.
const DIALOG_DELAY: Duration = Duration::from_millis(500);

const TITLE: &str = "Searching for a winnable deal";

/// Seeds of the search in front of the one of `KLONDIKE_WIN`.
const SEEDS_BEFORE_THE_WIN: u64 = 2;
const FIRST_SEED: u64 = KLONDIKE_WIN.seed - SEEDS_BEFORE_THE_WIN;

/// A new game of `variant` that searches from `FIRST_SEED` on.
fn search(folder: &TempDir, desk: &SolverDesk, variant: &str) -> Harness {
    let mut seeds = FIRST_SEED..;
    let mut h = Setup {
        solver: Some(desk.clone()),
        fresh_seeds: Box::new(move || seeds.next().expect("there is always a next seed")),
        ..returning(|settings| settings.winnable_only = true)
    }
    .open(folder.path());
    h.press(KeyCode::Enter);
    h.focus_variant(variant);
    h.press(KeyCode::Enter);
    assert_eq!(h.screen(), Screen::GameSelect);
    assert_eq!(desk.asked(), SEEDS_OF_A_SEARCH);
    h
}

/// The answer that the deal of `KLONDIKE_WIN` can be won.
fn the_win() -> Finding {
    let line: Vec<Move> = KLONDIKE_WIN
        .line
        .split_whitespace()
        .map(|code| KLONDIKE_WIN.read(code))
        .collect();
    Finding::Win(line, None)
}

/// Lets the solver answer for all seeds in front of the one that can be won.
fn answer_the_first_seeds(desk: &SolverDesk) {
    for _ in 0..SEEDS_BEFORE_THE_WIN {
        desk.answer(Lane::Deals, Finding::Unknown);
    }
}

fn answer_all(desk: &SolverDesk, finding: &Finding) {
    for _ in 0..SEEDS_OF_A_SEARCH {
        desk.answer(Lane::Deals, finding.clone());
    }
}

fn running_seed(h: &Harness) -> u64 {
    h.app.board().session().expect("a game runs").seed()
}

#[test]
fn j_ovl_09_the_dialog_counts_the_seeds_and_says_how_to_stop() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = search(&folder, &desk, KLONDIKE_ONE_LABEL);
    assert_hidden(&mut h, TITLE);
    h.advance(DIALOG_DELAY);
    assert_shown(&mut h, TITLE);
    assert_shown(
        &mut h,
        "▼ Looking for a winnable deal of Klondike, Draw 1...",
    );
    assert_shown(&mut h, "Seeds tried: 0 of 40");
    assert_shown(&mut h, "► Cancel ◄");
    assert_hidden(&mut h, "Esc to stop");
    assert_hidden(&mut h, "rarely proven winnable");
    answer_the_first_seeds(&desk);
    h.advance(DIALOG_DELAY);
    assert_shown(&mut h, "Seeds tried: 2 of 40");
    assert_shown(&mut h, "1 s, Esc to stop");
}

#[test]
fn j_ovl_09_a_game_that_is_hard_to_prove_warns_of_a_long_search() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = search(&folder, &desk, "Scorpion");
    h.advance(DIALOG_DELAY);
    assert_shown(&mut h, "This game is rarely proven winnable");
}

#[test]
fn j_ovl_09_the_seed_that_can_be_won_is_dealt() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = search(&folder, &desk, KLONDIKE_ONE_LABEL);
    answer_the_first_seeds(&desk);
    desk.answer(Lane::Deals, the_win());
    h.advance(Duration::ZERO);
    assert_eq!(h.screen(), Screen::Board);
    assert!(h.modal().is_none());
    assert_eq!(running_seed(&h), KLONDIKE_WIN.seed);
    assert_header(&mut h, "This deal: √ winnable");
    assert!(desk.running(Lane::Deals).is_none());
}

#[test]
fn j_ovl_09_a_dialog_that_appeared_stays_long_enough_to_be_read() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = search(&folder, &desk, KLONDIKE_ONE_LABEL);
    h.advance(DIALOG_DELAY);
    answer_the_first_seeds(&desk);
    desk.answer(Lane::Deals, the_win());
    h.advance(Duration::from_millis(999));
    assert_shown(&mut h, TITLE);
    h.advance(Duration::from_millis(1));
    assert_eq!(h.screen(), Screen::Board);
    assert_eq!(running_seed(&h), KLONDIKE_WIN.seed);
}

#[test]
fn j_ovl_09_a_search_is_cancelled_while_it_runs_and_at_its_end() {
    let cancels: [fn(&mut Harness); 3] = [
        |h| h.press(KeyCode::Esc),
        |h| {
            h.press_until(KeyCode::Right, |h| h.text().contains("► Cancel ◄"));
            h.press(KeyCode::Enter);
        },
        |h| h.click_on("Cancel "),
    ];
    for cancel in cancels {
        for ended in [false, true] {
            let folder = folder();
            let desk = SolverDesk::default();
            let mut h = search(&folder, &desk, KLONDIKE_ONE_LABEL);
            h.advance_secs(1);
            if ended {
                answer_all(&desk, &Finding::Unknown);
                h.advance(Duration::ZERO);
                assert_shown(&mut h, "No winnable deal was found in 40 seeds.");
            }
            cancel(&mut h);
            assert!(h.modal().is_none(), "{}", h.text());
            assert_eq!(h.screen(), Screen::GameSelect);
            assert!(desk.running(Lane::Deals).is_none());
            h.advance_secs(5);
            assert!(h.modal().is_none());
            assert!(h.app.board().session().is_none());
        }
    }
}

#[test]
fn j_ovl_09_at_the_cap_the_best_candidate_can_be_played() {
    let plays: [fn(&mut Harness); 2] = [
        |h| h.press(KeyCode::Enter),
        |h| h.click_on("Play as unknown"),
    ];
    for play in plays {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = search(&folder, &desk, KLONDIKE_ONE_LABEL);
        desk.answer(Lane::Deals, Finding::NoWin);
        for _ in 1..SEEDS_OF_A_SEARCH {
            desk.answer(Lane::Deals, Finding::Unknown);
        }
        h.advance(Duration::ZERO);
        assert_shown(&mut h, "► Play as unknown ◄");
        play(&mut h);
        assert_eq!(h.screen(), Screen::Board);
        assert_eq!(running_seed(&h), FIRST_SEED + 1);
        assert_header(&mut h, "This deal: ? unknown");
    }
}

#[test]
fn j_ovl_09_at_the_cap_the_search_can_go_on_with_new_seeds() {
    let goes_on: [fn(&mut Harness); 2] = [
        |h| h.press(KeyCode::Enter),
        |h| h.click_on("Keep searching ◄"),
    ];
    for go_on in goes_on {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = search(&folder, &desk, KLONDIKE_ONE_LABEL);
        answer_all(&desk, &Finding::NoWin);
        h.advance(Duration::ZERO);
        assert_shown(&mut h, "► Keep searching ◄");
        assert_hidden(&mut h, "Play as unknown ");
        go_on(&mut h);
        h.advance_secs(1);
        assert_eq!(desk.asked(), 2 * SEEDS_OF_A_SEARCH);
        assert_shown(&mut h, "Seeds tried: 0 of 40");
        let next = desk.running(Lane::Deals).expect("the search goes on");
        assert_eq!(next.seed, FIRST_SEED + 40);
    }
}
