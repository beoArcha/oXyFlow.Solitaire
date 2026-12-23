//! What the winnable check tells about a win: its level, for the deal and for the rest of the game
//! in different words, and its length.

use oxysol_core::curated::Difficulty;
use oxysol_core::{DrawCount, Move, Variant};
use ratatui::crossterm::event::KeyCode;

use super::winnable::{SEED, STANDARD, ask_after_a_move, crowded, game};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::Input;
use crate::screens::board::Question;
use crate::solver::{Answer, DealCheck, Lane, Proof, Query, solve_query};
use crate::test_support::Harness;
use crate::widgets::text::width;

/// Columns the status line leaves for the text of an answer, its sign taken off.
const STATUS_ROOM: usize = 40;

/// The first column of the side panel on the standard screen.
const PANEL_COLUMN: usize = 100;

const LEVELS: [Option<Difficulty>; 6] = [
    Some(Difficulty::VeryEasy),
    Some(Difficulty::Easy),
    Some(Difficulty::Medium),
    Some(Difficulty::Hard),
    Some(Difficulty::VeryHard),
    None,
];

const LEVEL_NAMES: [&str; 6] = [
    "very_easy",
    "easy",
    "medium",
    "hard",
    "very_hard",
    "not_rated",
];

fn line(length: usize) -> Vec<Move> {
    vec![Move::Stock; length]
}

fn rate(h: &Harness, deal: Option<Difficulty>, here: Option<Difficulty>) {
    let mut solver = h.solver.borrow_mut();
    solver.deal_moves.insert(SEED, line(148));
    solver.position_moves = Some(line(83));
    solver.deal_level = deal;
    solver.position_level = here;
}

/// The words of the side panel, where a fact may take two rows.
fn panel_words(h: &mut Harness) -> String {
    let panel: Vec<String> = h
        .lines()
        .iter()
        .map(|line| line.chars().skip(PANEL_COLUMN).collect::<String>())
        .collect();
    let words = panel.join(" ");
    let words: Vec<&str> = words
        .split_whitespace()
        .filter(|word| !matches!(*word, "│" | "├" | "┤"))
        .collect();
    words.join(" ")
}

/// A game whose deal is hard and whose rest is easy, both asked about after one move.
pub(super) fn answered(size: (u16, u16)) -> Harness {
    let mut h = game(Proof::Unknown, Proof::Unknown, size);
    h.app.apply(crate::screens::Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(SEED),
        undo_allowed: true,
    });
    {
        let mut solver = h.solver.borrow_mut();
        solver.verdicts.insert(SEED, Proof::Winnable);
        solver.position_proof = Some(Proof::Winnable);
    }
    rate(&h, Some(Difficulty::Hard), Some(Difficulty::Easy));
    h.send(Input::Tick);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    h
}

#[test]
fn the_deal_and_the_rest_each_tell_a_level_in_their_own_words() {
    let mut h = answered(STANDARD);
    let text = panel_words(&mut h);
    assert!(text.contains("√ winnable, hard"), "{text}");
    assert!(text.contains("rest: easy"), "{text}");
}

#[test]
fn the_status_line_tells_the_length_that_was_found_and_then_the_level() {
    let mut h = answered(STANDARD);
    let found = "Rest: a win in about 85 moves found";
    assert!(h.text().contains(found), "{}", h.text());
    h.type_char('w');
    let level = "Winnable from here, rest: easy.";
    assert!(h.text().contains(level), "{}", h.text());
    assert!(!h.text().contains(found));
    h.type_char('w');
    assert!(h.text().contains(found));
}

#[test]
fn before_the_first_move_the_length_is_that_of_the_deal() {
    let mut h = game(Proof::Unknown, Proof::Unknown, STANDARD);
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    rate(&h, Some(Difficulty::VeryHard), None);
    h.app.apply(crate::screens::Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.send(Input::Tick);
    assert!(panel_words(&mut h).contains("√ winnable, very hard"));
    assert!(!h.text().contains("a win in about"));
    h.type_char('w');
    let found = "Deal: a win in about 150 moves found";
    assert!(h.text().contains(found), "{}", h.text());
}

#[test]
fn a_header_without_room_leaves_the_level_to_the_status_line() {
    let mut h = crowded(Locale::EnUs, Proof::Winnable, Proof::Winnable);
    rate(&h, Some(Difficulty::Hard), Some(Difficulty::VeryEasy));
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    assert!(!h.lines()[0].contains("From here"), "{}", h.lines()[0]);
    let level = "Winnable from here, rest: very easy.";
    assert!(h.text().contains(level), "{}", h.text());
    h.type_char('w');
    assert!(h.text().contains("Rest: a win in about 85 moves found"));
}

#[test]
fn a_win_under_unmeasured_rules_says_that_it_is_not_rated() {
    let mut h = game(Proof::Winnable, Proof::Winnable, STANDARD);
    rate(&h, Some(Difficulty::Hard), None);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    assert!(h.text().contains("rest: not rated"), "{}", h.text());
}

#[test]
fn only_a_win_has_a_level() {
    for proof in [Proof::Unwinnable, Proof::Unknown] {
        let mut h = game(proof, proof, STANDARD);
        rate(&h, Some(Difficulty::Hard), Some(Difficulty::Hard));
        ask_after_a_move(&mut h);
        h.send(Input::Tick);
        let text = h.text();
        assert!(!text.contains("hard"), "{proof:?}\n{text}");
        assert!(!text.contains("a win in about"), "{proof:?}\n{text}");
    }
}

#[test]
fn a_move_forgets_the_level_of_the_position_and_keeps_that_of_the_deal() {
    let mut h = answered(STANDARD);
    h.type_char('s');
    let text = panel_words(&mut h);
    assert!(!text.contains("rest: easy"), "{text}");
    assert!(text.contains("winnable, hard"), "{text}");
}

/// A game after one move with the question about the deal and the one about the position still open.
fn both_open(size: (u16, u16)) -> Harness {
    let mut h = game(Proof::Unknown, Proof::Unknown, size);
    h.app.apply(crate::screens::Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.solver.borrow_mut().held = true;
    ask_after_a_move(&mut h);
    h
}

fn last_id(h: &Harness, lane: Lane) -> u64 {
    let solver = h.solver.borrow();
    let mut asked = solver.submitted.iter().rev();
    asked.find(|query| query.lane() == lane).unwrap().id
}

fn answer(h: &mut Harness, lane: Lane, proof: Proof, moves: Vec<Move>) {
    let id = last_id(h, lane);
    let level = (proof == Proof::Winnable).then_some(Difficulty::Medium);
    h.solver.borrow_mut().deliver(Answer {
        proof,
        moves,
        level,
        ..Answer::unknown(id)
    });
    h.send(Input::Tick);
}

#[test]
fn a_position_that_can_be_won_ends_the_check_of_the_deal_which_is_winnable_without_a_level() {
    let mut h = both_open(STANDARD);
    let deal = last_id(&h, Lane::Deals);
    answer(&mut h, Lane::Position, Proof::Winnable, line(40));
    assert!(h.solver.borrow().cancelled.contains(&Lane::Deals));
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
    let facts = "This deal: √ winnable From here: √ winnable, rest: medium";
    let panel = panel_words(&mut h);
    assert!(panel.contains(facts), "{panel}");
    h.solver.borrow_mut().deliver(Answer {
        proof: Proof::Winnable,
        moves: line(150),
        level: Some(Difficulty::Hard),
        ..Answer::unknown(deal)
    });
    h.send(Input::Tick);
    assert!(panel_words(&mut h).contains(facts));
}

#[test]
fn a_late_win_of_the_deal_leaves_the_status_line_to_the_position() {
    for (size, proof, told) in [
        (STANDARD, Proof::Unwinnable, "Not winnable from here."),
        ((100, 30), Proof::Unwinnable, "Not winnable from here."),
        (STANDARD, Proof::Unknown, "From here: not decided."),
    ] {
        let mut h = both_open(size);
        answer(&mut h, Lane::Position, proof, Vec::new());
        h.type_char('w');
        assert!(h.text().contains(told), "{}", h.text());
        answer(&mut h, Lane::Deals, Proof::Winnable, line(150));
        let text = h.text();
        assert!(text.contains(told), "{text}");
        assert!(!text.contains("a win in about"), "{text}");
        assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
        let win = h.app.board().win(Question::Deal);
        assert_eq!(win.map(|win| win.length), Some(150));
    }
}

#[test]
fn a_late_win_of_the_deal_is_silent_while_the_position_is_checked_and_after_the_cursor_moved() {
    let mut h = both_open(STANDARD);
    answer(&mut h, Lane::Deals, Proof::Winnable, line(150));
    assert!(panel_words(&mut h).contains("√ winnable, medium"));
    assert!(!h.text().contains("a win in about"), "{}", h.text());

    let mut h = both_open(STANDARD);
    answer(&mut h, Lane::Position, Proof::Unwinnable, Vec::new());
    h.press(KeyCode::Right);
    answer(&mut h, Lane::Deals, Proof::Winnable, line(150));
    assert!(!h.text().contains("a win in about"), "{}", h.text());
}

#[test]
fn a_stop_after_the_win_was_found_gives_a_stopped_answer_and_no_win_without_a_level() {
    let query = Query::deal(1, Variant::Klondike(DrawCount::One), 1);
    let asked = std::cell::Cell::new(0_u32);
    let stop_at = |last: u32| {
        asked.set(0);
        solve_query(&query, &|| {
            asked.set(asked.get() + 1);
            asked.get() >= last
        })
    };
    assert_eq!(stop_at(u32::MAX).level, Some(Difficulty::VeryHard));
    let all = asked.get();
    for last in [all - 1, all] {
        let answer = stop_at(last);
        assert!(answer.stopped, "{last} of {all}");
        assert_eq!(answer.win(), None);
    }
    assert!(!stop_at(all + 1).stopped);
}

#[test]
fn the_guide_window_tells_the_level_and_the_length_of_both() {
    let mut h = answered((100, 30));
    h.type_char('g');
    h.press(KeyCode::End);
    let text = h.text();
    assert!(text.contains("This deal: hard."), "{text}");
    assert!(text.contains("From here, rest: easy."), "{text}");
    assert!(text.contains("about 150 moves was found."), "{text}");
    assert!(text.contains("about 85 moves was found."), "{text}");
}

#[test]
fn the_solver_answers_a_win_with_its_level() {
    let klondike = Variant::Klondike(DrawCount::One);
    let answer = solve_query(&Query::deal(1, klondike, 9), &|| false);
    assert_eq!(answer.level, Some(Difficulty::VeryEasy));
    assert_eq!(answer.win().map(|win| win.length), Some(answer.moves.len()));
    assert_eq!(Answer::unknown(1).win(), None);
}

#[test]
fn every_level_fits_the_smallest_screen_in_every_language() {
    for locale in Locale::offered() {
        for level in LEVELS {
            let mut h = crowded(locale, Proof::Winnable, Proof::Winnable);
            rate(&h, level, level);
            h.app.apply(crate::screens::Effect::Start {
                variant: Variant::Klondike(DrawCount::One),
                seed: Some(SEED),
                undo_allowed: false,
            });
            h.send(Input::Tick);
            ask_after_a_move(&mut h);
            h.send(Input::Tick);
            set_locale(locale);
            let name = LEVEL_NAMES[LEVELS.iter().position(|of| *of == level).unwrap()];
            let rest = t(&format!("board.level_rest.{name}")).into_owned();
            let deal = t(&format!("board.level.{name}")).into_owned();
            let told = tf("board.status.winnable_here_level", &[("level", &rest)]);
            assert!(h.text().contains(&told), "{locale:?} {told}\n{}", h.text());
            let texts = [
                told,
                tf("board.status.winnable_deal_level", &[("level", &deal)]),
                tf("board.status.winnable_deal_length", &[("moves", "9995")]),
                tf("board.status.winnable_here_length", &[("moves", "9995")]),
            ];
            for text in texts {
                assert!(width(&text) <= STATUS_ROOM, "{locale:?}: {text}");
            }
            h.type_char('o');
            let dialog = h.text();
            assert!(dialog.contains(&rest), "{locale:?} {rest}\n{dialog}");
            assert!(dialog.contains(&deal), "{locale:?} {deal}\n{dialog}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn both_answers_are_whole_in_the_side_panel_in_every_language() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = super::footer::board_game(
            locale,
            Variant::Klondike(DrawCount::One),
            SEED,
            STANDARD.0,
            STANDARD.1,
        );
        {
            let mut solver = h.solver.borrow_mut();
            solver.verdicts.insert(SEED, Proof::Winnable);
            solver.position_proof = Some(Proof::Winnable);
        }
        rate(&h, Some(Difficulty::VeryHard), Some(Difficulty::VeryHard));
        h.send(Input::Tick);
        ask_after_a_move(&mut h);
        h.send(Input::Tick);
        set_locale(locale);
        let shown = panel_words(&mut h);
        for key in ["board.level.very_hard", "board.level_rest.very_hard"] {
            let level = t(key).into_owned();
            assert!(shown.contains(&level), "{locale:?} {level}\n{shown}");
        }
    }
    set_locale(Locale::EnUs);
}
