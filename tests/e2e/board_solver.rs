//! What the board does with the solver: the best move, the winnable check and the end of a game
//! that is certainly won. The solver works until the test answers for it.

use std::time::Duration;

use oxysol::storage::SqliteStorage;
use oxysol_core::curated::Difficulty;
use oxysol_core::{Move, PileRef, ScorpionRules, Variant};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::{Lane, Modal, Proof, Settings, Storage};
use tempfile::TempDir;

use crate::support::board::{
    assert_now, click_move, focus_tableau, folder, moves, now_line, open_deal, open_deal_as_set,
    play_seed_five_move, returning, start_klondike,
};
use crate::support::deals::positions::{
    BELLE_LUCIE_BEFORE_MERCI, FREECELL_NO_WIN, PYRAMID_CERTAIN_WIN,
};
use crate::support::deals::wins::KLONDIKE_WIN;
use crate::support::harness::{Harness, STANDARD_SIZE, Setup};
use crate::support::solver::{Finding, SolverDesk};

/// The time between two moves of the auto-finish.
const FINISH_STEP: Duration = Duration::from_millis(400);

/// The piles of the first move of `KLONDIKE_WIN`.
const FIRST_MOVE: [PileRef; 2] = [PileRef::Tableau(4), PileRef::Tableau(1)];

/// The moves of `PYRAMID_CERTAIN_WIN` with those that finish it.
const MOVES_OF_THE_CERTAIN_WIN: usize = 26;

/// A deal of Scorpion without a win.
const UNWINNABLE_SCORPION: u64 = 0;

/// All moves of a pinned deal, for a line that is played to its end.
const WHOLE_LINE: usize = usize::MAX;

/// The deal of `KLONDIKE_WIN` as a fresh game that nobody asked the solver about.
fn fresh_winnable(folder: &TempDir, desk: &SolverDesk) -> Harness {
    let mut h = Setup {
        size: STANDARD_SIZE,
        solver: Some(desk.clone()),
        fresh_seeds: Box::new(|| KLONDIKE_WIN.seed),
        ..returning(|settings| settings.moves_panel = true)
    }
    .open(folder.path());
    start_klondike(&mut h);
    assert_eq!(desk.asked(), 0);
    h
}

/// Carries the first move of `KLONDIKE_WIN` with the keys.
fn play_first_move(h: &mut Harness) {
    focus_tableau(h, 4);
    h.press(KeyCode::Enter);
    focus_tableau(h, 1);
    h.press(KeyCode::Enter);
    assert_eq!(moves(h), 1);
}

/// The rest of the line of `KLONDIKE_WIN` after its first `played` moves.
fn rest_of_the_win(played: usize) -> Vec<Move> {
    KLONDIKE_WIN
        .line
        .split_whitespace()
        .skip(played)
        .map(|code| KLONDIKE_WIN.read(code))
        .collect()
}

/// Lets the application read what the solver handed in.
fn tick(h: &mut Harness) {
    h.advance(Duration::ZERO);
}

/// The facts of the `Game` box of the guide as one line.
fn facts(h: &mut Harness) -> String {
    let lines = h.lines();
    let rows = lines
        .iter()
        .map(|line| line.chars().skip(100).collect::<String>())
        .skip(1)
        .take_while(|row| !row.contains('├'));
    let words: Vec<String> = rows
        .flat_map(|row| {
            let row = row.replace('│', " ");
            row.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    words.join(" ")
}

fn assert_fact(h: &mut Harness, expected: &str) {
    let facts = facts(h);
    assert!(facts.contains(expected), "expected {expected}: {facts}");
}

fn assert_no_fact(h: &mut Harness, unexpected: &str) {
    let facts = facts(h);
    assert!(!facts.contains(unexpected), "{unexpected}: {facts}");
}

fn hinted(h: &Harness) -> Vec<PileRef> {
    let marks = h.app.board().marks();
    marks.hints.iter().map(|pos| pos.pile).collect()
}

fn saved_proof(h: &Harness) -> Option<Proof> {
    let history = SqliteStorage::open_file(h.db_file())
        .expect("the harness database opens a second time")
        .history()
        .expect("the history is read");
    history.first().expect("the game is in the history").proof
}

/// Presses the button `label` of the quick options.
fn quick_button(h: &mut Harness, label: &str) {
    h.type_char('o');
    assert!(matches!(h.modal(), Some(Modal::Quick(_))));
    h.click_on(label);
}

#[test]
fn j_brd_12_the_best_move_waits_for_the_solver_and_marks_its_win() {
    let asks: [fn(&mut Harness); 2] = [|h| h.type_char('b'), |h| quick_button(h, "b: Best move")];
    for ask in asks {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = fresh_winnable(&folder, &desk);
        ask(&mut h);
        assert!(h.modal().is_none());
        assert!(desk.running(Lane::Deals).is_some());
        assert_fact(&mut h, "This deal: ▲ checking...");
        assert!(hinted(&h).is_empty());
        assert!(h.app.board().without_help());

        desk.answer(
            Lane::Deals,
            Finding::Win(rest_of_the_win(0), Some(Difficulty::Hard)),
        );
        tick(&mut h);
        assert_eq!(hinted(&h), FIRST_MOVE);
        assert_now(
            &mut h,
            "Now: Hint: eight of spades (Tableau 5 -> Tableau 2)",
        );
        assert_now(&mut h, "√ Looks at hidden cards.");
        assert_fact(&mut h, "This deal: √ winnable, hard");
        assert!(!h.app.board().without_help());
    }
}

#[test]
fn j_brd_12_the_win_is_followed_without_asking_until_the_player_leaves_it() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = fresh_winnable(&folder, &desk);
    h.type_char('b');
    desk.answer(Lane::Deals, Finding::Win(rest_of_the_win(0), None));
    tick(&mut h);

    play_first_move(&mut h);
    h.type_char('b');
    assert_eq!(desk.asked(), 1);
    assert_now(
        &mut h,
        "Now: Hint: 2 cards from nine of hearts (Tableau 2 -> Tableau 6)",
    );

    h.type_char('s');
    h.type_char('b');
    assert_eq!(desk.asked(), 2);
    let asked = desk.running(Lane::Position).expect("the position is asked");
    assert_eq!(asked.played.len(), 2);
    assert!(hinted(&h).is_empty());
}

#[test]
fn j_brd_12_a_position_without_a_win_opens_the_dialog() {
    let folder = folder();
    let desk = SolverDesk::default();
    let setup = Setup {
        solver: Some(desk.clone()),
        ..returning(|_| {})
    };
    let mut h = open_deal(folder.path(), &FREECELL_NO_WIN, setup, WHOLE_LINE);
    h.type_char('b');
    assert!(h.modal().is_none());
    desk.answer(Lane::Position, Finding::NoWin);
    tick(&mut h);
    assert_eq!(h.modal(), Some(&Modal::no_win(true)));
    assert_now(&mut h, "Now: No win is possible from here");
}

#[test]
fn j_brd_12_an_undecided_position_gets_the_usual_hint() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = Setup {
        solver: Some(desk.clone()),
        ..returning(|_| {})
    }
    .open(folder.path());
    start_klondike(&mut h);
    h.type_char('b');
    desk.answer(Lane::Deals, Finding::Unknown);
    tick(&mut h);
    assert_eq!(hinted(&h), [PileRef::Tableau(3), PileRef::Tableau(0)]);
    assert_now(&mut h, "× Not found; showing normal hint.");
}

#[test]
fn j_brd_12_a_best_move_that_is_off_or_unknown_to_the_solver_is_refused() {
    let off = folder();
    let desk = SolverDesk::default();
    let mut h = Setup {
        solver: Some(desk.clone()),
        ..returning(|settings| settings.best_move = false)
    }
    .open(off.path());
    start_klondike(&mut h);
    h.type_char('b');
    assert_now(&mut h, "× Best move is off in Settings.");
    h.type_char('o');
    assert!(!h.text().contains("b: Best move"));
    assert_eq!(desk.asked(), 0);

    let other = folder();
    let mut h = open_fans(&other, &desk);
    h.type_char('b');
    assert_now(&mut h, "× Best move not available for this game.");
    assert_eq!(desk.asked(), 0);
}

/// La Belle Lucie, which the solver cannot play.
fn open_fans(folder: &TempDir, desk: &SolverDesk) -> Harness {
    let setup = Setup {
        size: STANDARD_SIZE,
        solver: Some(desk.clone()),
        ..returning(|_| {})
    };
    open_deal(folder.path(), &BELLE_LUCIE_BEFORE_MERCI, setup, 0)
}

#[test]
fn j_brd_13_the_check_of_a_deal_shows_its_sign_and_level() {
    let asks: [fn(&mut Harness); 3] = [
        |h| h.type_char('w'),
        |h| h.click_on("• Winnable?"),
        |h| {
            quick_button(h, "w: Winnable?");
            assert!(h.text().contains("This deal: ▲ checking..."));
            h.press(KeyCode::Esc);
        },
    ];
    for ask in asks {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = fresh_winnable(&folder, &desk);
        assert_no_fact(&mut h, "This deal");
        ask(&mut h);
        assert_fact(&mut h, "This deal: ▲ checking...");
        assert_eq!(saved_proof(&h), None);
        desk.answer(
            Lane::Deals,
            Finding::Win(rest_of_the_win(0), Some(Difficulty::Hard)),
        );
        tick(&mut h);
        assert_fact(&mut h, "This deal: √ winnable, hard");
        assert_eq!(saved_proof(&h), Some(Proof::Winnable));
        assert_now(&mut h, "√ Deal: a win in about 120 moves found");
        h.type_char('w');
        assert_now(&mut h, "√ This deal is winnable: hard.");
        assert_eq!(desk.asked(), 1);
    }
}

#[test]
fn j_brd_13_an_answer_without_a_win_is_told_again_on_request() {
    for (finding, fact, told, proof) in [
        (
            Finding::Unknown,
            "This deal: ? unknown",
            "× This deal: not decided.",
            Proof::Unknown,
        ),
        (
            Finding::NoWin,
            "This deal: × not winnable",
            "× This deal is not winnable.",
            Proof::Unwinnable,
        ),
    ] {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = scorpion(&folder, &desk);
        h.type_char('w');
        assert_fact(&mut h, "This deal: ▲ checking...");
        desk.answer(Lane::Deals, finding);
        tick(&mut h);
        assert_fact(&mut h, fact);
        assert_eq!(saved_proof(&h), Some(proof));
        let now = now_line(&mut h);
        assert!(!now.contains(told), "the facts say it already: {now}");
        h.type_char('w');
        assert_now(&mut h, told);
        assert_eq!(desk.asked(), 1);
    }
}

/// A deal of Scorpion without a win, whose seed the player chose, so its check runs at once.
fn scorpion(folder: &TempDir, desk: &SolverDesk) -> Harness {
    Setup {
        size: STANDARD_SIZE,
        solver: Some(desk.clone()),
        start_game: Some(Variant::Scorpion(ScorpionRules::Classic)),
        start_seed: Some(UNWINNABLE_SCORPION),
        ..returning(|_| {})
    }
    .open(folder.path())
}

#[test]
fn j_brd_13_a_position_is_asked_beside_its_deal_and_its_win_settles_both() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = fresh_winnable(&folder, &desk);
    play_first_move(&mut h);
    h.type_char('w');
    assert_fact(&mut h, "This deal: ▲ checking...");
    assert_fact(&mut h, "From here: ▲ checking...");
    let here = desk.running(Lane::Position).expect("the position is asked");
    assert_eq!(here.played, [KLONDIKE_WIN.read("T5-T2")]);
    assert!(desk.running(Lane::Deals).is_some());

    desk.answer(
        Lane::Position,
        Finding::Win(rest_of_the_win(1), Some(Difficulty::Easy)),
    );
    tick(&mut h);
    assert!(desk.running(Lane::Deals).is_none());
    assert_fact(
        &mut h,
        "This deal: √ winnable From here: √ winnable, rest: easy",
    );
    assert_now(&mut h, "√ Rest: a win in about 120 moves found");
    h.type_char('w');
    assert_now(&mut h, "√ Winnable from here, rest: easy.");
    assert_eq!(desk.asked(), 2);
}

#[test]
fn j_brd_13_a_deal_without_a_win_has_none_from_here() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = scorpion(&folder, &desk);
    h.type_char('s');
    h.type_char('w');
    assert_eq!(desk.asked(), 2);
    desk.answer(Lane::Deals, Finding::NoWin);
    tick(&mut h);
    assert!(desk.running(Lane::Position).is_none());
    assert_fact(
        &mut h,
        "This deal: × not winnable From here: × not winnable",
    );
    let now = now_line(&mut h);
    assert!(
        !now.contains("Not winnable"),
        "the facts say it already: {now}"
    );
    h.type_char('w');
    assert_now(&mut h, "× Not winnable from here.");
    assert_eq!(desk.asked(), 2);
}

/// A check that has run for a second: of the deal, and after a `move_made` also of the position.
fn running_check(folder: &TempDir, desk: &SolverDesk, move_made: bool) -> Harness {
    let mut h = fresh_winnable(folder, desk);
    if move_made {
        h.type_char('s');
    }
    h.type_char('w');
    assert_no_fact(&mut h, "t to stop");
    h.advance_secs(1);
    assert_fact(&mut h, "1 s, t to stop");
    assert_eq!(lanes_at_work(desk), (true, move_made));
    h
}

/// Whether the solver works on the deal and on the position.
fn lanes_at_work(desk: &SolverDesk) -> (bool, bool) {
    (
        desk.running(Lane::Deals).is_some(),
        desk.running(Lane::Position).is_some(),
    )
}

fn assert_nothing_is_checked(h: &mut Harness, desk: &SolverDesk) {
    assert_eq!(lanes_at_work(desk), (false, false));
    assert_no_fact(h, "This deal");
    assert_no_fact(h, "From here");
    assert_eq!(saved_proof(h), None);
}

#[test]
fn j_brd_13_one_press_of_the_stop_key_ends_the_whole_check() {
    for move_made in [false, true] {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = running_check(&folder, &desk, move_made);
        h.type_char('t');
        assert_nothing_is_checked(&mut h, &desk);
    }
}

#[test]
fn j_brd_13_a_click_on_a_line_stops_the_check_it_tells_about() {
    let at_the_deal = folder();
    let desk = SolverDesk::default();
    let mut h = running_check(&at_the_deal, &desk, false);
    h.click_on("t to stop");
    assert_nothing_is_checked(&mut h, &desk);

    let after_a_move = folder();
    let desk = SolverDesk::default();
    let mut h = running_check(&after_a_move, &desk, true);
    h.click_on("t to stop");
    assert_eq!(lanes_at_work(&desk), (false, true));
    assert_no_fact(&mut h, "This deal");
    assert_fact(&mut h, "From here: ► checking...");
    h.click_on("t to stop");
    assert_nothing_is_checked(&mut h, &desk);
}

#[test]
fn j_brd_13_an_answer_for_a_position_the_player_left_is_not_shown() {
    let answers: [fn(&mut Harness, &SolverDesk); 2] = [
        |h, desk| {
            desk.answer(Lane::Position, Finding::Win(rest_of_the_win(1), None));
            h.type_char('s');
        },
        |h, desk| {
            h.type_char('s');
            desk.answer_too_late(Lane::Position, Finding::Win(rest_of_the_win(1), None));
        },
    ];
    for answer in answers {
        let folder = folder();
        let desk = SolverDesk::default();
        let mut h = fresh_winnable(&folder, &desk);
        play_first_move(&mut h);
        h.type_char('b');
        assert!(desk.running(Lane::Position).is_some());
        answer(&mut h, &desk);
        tick(&mut h);
        assert!(desk.running(Lane::Position).is_none());
        assert_no_fact(&mut h, "From here");
        assert!(hinted(&h).is_empty());
        assert_eq!(moves(&h), 2);

        h.type_char('w');
        assert_fact(&mut h, "From here: ▲ checking...");
    }
}

#[test]
fn j_brd_13_a_game_without_a_solver_refuses_the_check() {
    let folder = folder();
    let desk = SolverDesk::default();
    let mut h = open_fans(&folder, &desk);
    h.type_char('w');
    assert_now(&mut h, "× No winnable check for this game.");
    assert_eq!(desk.asked(), 0);
}

fn certain_win(folder: &TempDir, auto_finish: bool) -> Harness {
    let setup = returning(|settings: &mut Settings| settings.auto_finish = auto_finish);
    let h = open_deal_as_set(folder.path(), &PYRAMID_CERTAIN_WIN, setup, WHOLE_LINE);
    assert!(!h.app.board().is_won());
    h
}

/// Lets the finish play until the game is won, one move in each of its steps.
fn watch_the_finish(h: &mut Harness) {
    for _ in moves(h)..MOVES_OF_THE_CERTAIN_WIN {
        assert!(!h.app.board().is_won());
        let before = moves(h);
        assert_now(h, "√ Game solved — finishing");
        h.advance(FINISH_STEP.saturating_sub(Duration::from_millis(1)));
        assert_eq!(moves(h), before);
        h.advance(Duration::from_millis(1));
        assert_eq!(moves(h), before + 1);
    }
    assert!(h.app.board().is_won());
    assert!(matches!(h.modal(), Some(Modal::Win(_))));
}

#[test]
fn j_brd_14_a_certain_win_plays_itself_out() {
    let folder = folder();
    let mut h = certain_win(&folder, true);
    watch_the_finish(&mut h);
}

#[test]
fn j_brd_14_any_input_stops_the_finish_and_the_key_or_a_click_goes_on() {
    let interrupts: [fn(&mut Harness); 2] = [|h| h.press(KeyCode::Tab), |h| h.click(0, 1)];
    let resumes: [fn(&mut Harness); 2] = [|h| h.type_char('f'), |h| click_move(h, "• Finish game")];
    for (interrupt, resume) in interrupts.into_iter().zip(resumes) {
        let folder = folder();
        let mut h = certain_win(&folder, true);
        h.advance(FINISH_STEP);
        let played = moves(&h);
        interrupt(&mut h);
        h.advance_secs(5);
        assert_eq!(moves(&h), played);
        assert!(!now_line(&mut h).contains("finishing"));
        resume(&mut h);
        watch_the_finish(&mut h);
    }
}

#[test]
fn j_brd_14_without_auto_finish_the_moves_are_played_at_once() {
    let finishes: [fn(&mut Harness); 2] =
        [|h| h.type_char('f'), |h| click_move(h, "• Finish game")];
    for finish in finishes {
        let folder = folder();
        let mut h = certain_win(&folder, false);
        let played = moves(&h);
        h.advance_secs(5);
        assert_eq!(moves(&h), played);
        finish(&mut h);
        assert!(h.app.board().is_won());
        assert!(matches!(h.modal(), Some(Modal::Win(_))));
    }
}

#[test]
fn j_brd_14_a_game_that_is_not_certain_has_nothing_to_finish() {
    let folder = folder();
    let mut h = returning(|_| {}).open(folder.path());
    start_klondike(&mut h);
    play_seed_five_move(&mut h);
    h.type_char('f');
    assert_now(&mut h, "× Not a certain win: nothing to finish.");
    assert_eq!(moves(&h), 1);
}
