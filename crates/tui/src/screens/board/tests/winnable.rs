//! The winnable check of the board: the key `w` asks the two questions, the answers stand in the
//! facts, an answer belongs to its position, and a game the solver cannot model refuses.

use oxysol_core::{DrawCount, GameOptions, ScorpionRules, Variant};
use ratatui::crossterm::event::KeyCode;

use super::footer::board_game;
use crate::action::{BoardCommand, BoardInput};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::Input;
use crate::screens::Effect;
use crate::solver::{Answer, DealCheck, Lane, Proof};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
pub(super) const SEED: u64 = 5;
pub(super) const STANDARD: (u16, u16) = (130, 40);
const COMPACT: (u16, u16) = (100, 30);

const DEAL_YES: &str = "This deal: √ winnable";
const HERE_YES: &str = "From here: √ winnable";
pub(super) const HERE_NO: &str = "From here: × not winnable";

pub(super) fn game(deal: Proof, here: Proof, size: (u16, u16)) -> Harness {
    let mut h = board_game(Locale::EnUs, KLONDIKE, SEED, size.0, size.1);
    {
        let mut solver = h.solver.borrow_mut();
        solver.verdicts.insert(SEED, deal);
        solver.position_proof = Some(here);
    }
    h.send(Input::Tick);
    h
}

/// A game whose header has room for one of the two answers only: the no-undo badge is in it too.
pub(super) fn crowded(locale: Locale, deal: Proof, here: Proof) -> Harness {
    let mut h = board_game(locale, KLONDIKE, SEED, COMPACT.0, COMPACT.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: false,
    });
    {
        let mut solver = h.solver.borrow_mut();
        solver.verdicts.insert(SEED, deal);
        solver.position_proof = Some(here);
    }
    h.send(Input::Tick);
    h
}

pub(super) fn positions_asked(h: &Harness) -> usize {
    h.solver
        .borrow()
        .submitted
        .iter()
        .filter(|query| query.lane() == Lane::Position)
        .count()
}

pub(super) fn status(h: &Harness) -> Option<&'static str> {
    h.app.board().status_key()
}

pub(super) fn ask_after_a_move(h: &mut Harness) {
    h.type_char('s');
    h.type_char('w');
}

#[test]
fn both_questions_start_at_once_and_the_answers_appear_after_a_poll_and_not_before() {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    h.solver.borrow_mut().held = true;
    h.type_char('s');
    h.type_char('w');
    let waiting = h.text();
    assert!(
        waiting.contains("From here:") && waiting.contains("checking..."),
        "{waiting}"
    );
    assert!(!waiting.contains(HERE_YES));
    assert_eq!(positions_asked(&h), 1);
    h.solver.borrow_mut().release(2);
    h.send(Input::Tick);
    let answered = h.text();
    assert!(answered.contains(HERE_YES), "{answered}");
}

#[test]
fn a_winnable_position_makes_the_deal_winnable_and_stores_it() {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    let text = h.text();
    assert!(text.contains(DEAL_YES), "{text}");
    assert!(text.contains(HERE_YES), "{text}");
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
    let stored: Vec<_> = h
        .storage
        .borrow()
        .history
        .iter()
        .map(|row| row.proof)
        .collect();
    assert_eq!(stored, vec![Some(Proof::Winnable)]);
}

#[test]
fn a_deal_that_is_not_winnable_leaves_no_position_to_ask_about() {
    let mut h = game(Proof::Unwinnable, Proof::Winnable, STANDARD);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    let text = h.text();
    assert!(text.contains(HERE_NO), "{text}");
    assert!(!text.contains(HERE_YES));
    assert_eq!(positions_asked(&h), 0);
}

#[test]
fn a_deal_proved_unwinnable_while_the_position_is_checked_overrules_the_position() {
    let mut h = board_game(Locale::EnUs, KLONDIKE, SEED, STANDARD.0, STANDARD.1);
    {
        let mut solver = h.solver.borrow_mut();
        solver.held = true;
        solver.verdicts.insert(SEED, Proof::Unwinnable);
        solver.position_proof = Some(Proof::Winnable);
    }
    h.type_char('s');
    h.type_char('w');
    assert_eq!(positions_asked(&h), 1);
    h.solver.borrow_mut().release(2);
    h.send(Input::Tick);
    assert_eq!(h.app.board().deal(), DealCheck::Known(Proof::Unwinnable));
    let text = h.text();
    assert!(text.contains(HERE_NO), "{text}");
    assert!(!text.contains(HERE_YES), "{text}");
}

#[test]
fn a_move_an_undo_a_restart_and_a_new_game_clear_the_answer() {
    let mut h = game(Proof::Winnable, Proof::Unwinnable, STANDARD);
    for clear in ['s', 'u'] {
        ask_after_a_move(&mut h);
        h.send(Input::Tick);
        assert!(h.text().contains(HERE_NO), "before {clear}");
        h.type_char(clear);
        let text = h.text();
        assert!(!text.contains("From here"), "after {clear}\n{text}");
        assert_eq!(h.app.board().here(), DealCheck::Unchecked);
    }
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    assert!(h.text().contains(HERE_NO));
    h.app.apply(Effect::Restart);
    h.send(Input::Tick);
    assert!(!h.text().contains("From here"));
    h.type_char('w');
    h.type_char('s');
    assert!(!h.text().contains("From here"));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED + 1),
        undo_allowed: true,
    });
    assert!(!h.text().contains("From here"));
}

#[test]
fn an_answer_that_arrives_for_an_old_position_is_ignored() {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    h.solver.borrow_mut().held = true;
    h.type_char('s');
    h.type_char('w');
    let id = h.solver.borrow().submitted.last().map(|query| query.id);
    h.type_char('s');
    assert!(h.solver.borrow().cancelled.contains(&Lane::Position));
    if let Some(id) = id {
        h.solver.borrow_mut().deliver(Answer {
            proof: Proof::Winnable,
            ..Answer::unknown(id)
        });
    }
    h.send(Input::Tick);
    let text = h.text();
    assert!(!text.contains("From here"), "{text}");
    assert_ne!(h.app.board().deal(), DealCheck::Known(Proof::Winnable));
}

#[test]
fn asking_again_at_the_same_position_asks_nothing_new_and_repeats_the_answer() {
    let mut h = game(Proof::Unknown, Proof::Unwinnable, STANDARD);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    let asked = h.solver.borrow().submitted.len();
    h.type_char('w');
    assert_eq!(h.solver.borrow().submitted.len(), asked);
    assert_eq!(status(&h), Some("board.status.winnable_here_no"));
    assert!(h.text().contains(HERE_NO));
}

#[test]
fn asking_again_while_it_is_checking_does_nothing() {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    h.solver.borrow_mut().held = true;
    ask_after_a_move(&mut h);
    let asked = h.solver.borrow().submitted.len();
    h.type_char('w');
    assert_eq!(h.solver.borrow().submitted.len(), asked);
}

#[test]
fn the_deal_alone_is_asked_before_the_first_move_and_a_random_deal_gets_checked() {
    let mut h = Harness::with(
        crate::storage::memory::MemoryStorage::default(),
        TRUE_COLOR,
        STANDARD.0,
        STANDARD.1,
    );
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: None,
        undo_allowed: true,
    });
    assert!(h.solver.borrow().submitted.is_empty());
    h.solver.borrow_mut().accept_nth = Some(1);
    h.type_char('w');
    assert_eq!(h.solver.borrow().submitted.len(), 1);
    assert_eq!(positions_asked(&h), 0);
    h.send(Input::Tick);
    let text = h.text();
    assert!(text.contains(DEAL_YES), "{text}");
    assert!(text.contains(HERE_YES), "{text}");
}

#[test]
fn scorpion_family_variants_submit_a_winnable_check_and_unmodeled_refuses() {
    let mut scorpion = board_game(
        Locale::EnUs,
        Variant::Scorpion(ScorpionRules::Classic),
        SEED,
        STANDARD.0,
        STANDARD.1,
    );
    scorpion.type_char('w');
    assert_ne!(status(&scorpion), Some("board.status.winnable_off"));
    assert!(!scorpion.solver.borrow().submitted.is_empty());

    let mut wasp = board_game(Locale::EnUs, KLONDIKE, SEED, STANDARD.0, STANDARD.1);
    let before_replay = wasp.solver.borrow().submitted.len();
    wasp.app.apply(Effect::Replay {
        variant: Variant::Scorpion(ScorpionRules::Wasp),
        seed: SEED,
        options: GameOptions::DEFAULT,
        undo_allowed: true,
    });
    assert!(wasp.solver.borrow().submitted.len() > before_replay);
    let entry = wasp
        .app
        .board()
        .move_entries()
        .into_iter()
        .find(|entry| entry.action == BoardInput::Command(BoardCommand::Winnable));
    let entry = entry.expect("the entry is listed");
    assert!(entry.active);
    assert_eq!(entry.reason, None);

    let mut belle_lucie = board_game(
        Locale::EnUs,
        Variant::BelleLucie,
        SEED,
        STANDARD.0,
        STANDARD.1,
    );
    belle_lucie.type_char('w');
    assert_eq!(status(&belle_lucie), Some("board.status.winnable_off"));
    assert!(belle_lucie.solver.borrow().submitted.is_empty());
    let entry = belle_lucie
        .app
        .board()
        .move_entries()
        .into_iter()
        .find(|entry| entry.action == BoardInput::Command(BoardCommand::Winnable));
    let entry = entry.expect("the entry is listed");
    assert!(!entry.active);
    assert_eq!(entry.reason.as_deref(), Some("No check for this game"));
}

#[test]
fn the_check_marks_nothing_in_the_statistics() {
    let mut h = game(Proof::Unknown, Proof::Unknown, STANDARD);
    h.type_char('s');
    let before = (h.storage.borrow().history.clone(), h.app.board().assist());
    h.type_char('w');
    h.send(Input::Tick);
    assert!(h.text().contains("From here: ? unknown"));
    let after = (h.storage.borrow().history.clone(), h.app.board().assist());
    assert_eq!(before.0.len(), after.0.len());
    assert_eq!(
        before.0.iter().map(|row| row.proof).collect::<Vec<_>>(),
        after.0.iter().map(|row| row.proof).collect::<Vec<_>>()
    );
    assert_eq!(before.1, after.1);
}

#[test]
fn a_click_on_the_entry_does_what_the_key_does() {
    let mut h = game(Proof::Unknown, Proof::Winnable, STANDARD);
    h.type_char('s');
    let at = h.find("Winnable?");
    let (column, row) = at.expect("the entry is drawn");
    h.click(column, row);
    h.send(Input::Tick);
    assert!(h.text().contains(HERE_YES));
}

#[test]
fn the_word_comes_with_a_sign_in_the_ascii_glyph_set_too() {
    let storage = crate::storage::memory::MemoryStorage::default();
    let mut h = Harness::with(storage, PLAIN, STANDARD.0, STANDARD.1);
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.solver.borrow_mut().verdicts.insert(SEED, Proof::Winnable);
    h.solver.borrow_mut().position_proof = Some(Proof::Unwinnable);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    let text = h.text();
    assert!(text.contains("This deal: + winnable"), "{text}");
    assert!(text.contains("From here: x not winnable"), "{text}");
}

#[test]
fn a_header_without_room_tells_the_answer_once_in_the_status_line() {
    let mut h = crowded(Locale::EnUs, Proof::Winnable, Proof::Unwinnable);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    let header = h.lines()[0].clone();
    assert!(!header.contains("From here"), "{header}");
    assert_eq!(status(&h), Some("board.status.winnable_here_no"));
    let text = h.text();
    assert!(text.contains("Not winnable from here."), "{text}");
    h.press(KeyCode::Right);
    assert!(!h.text().contains("Not winnable from here."));
}

#[test]
fn a_panel_with_room_does_not_repeat_the_answer_in_the_status_line() {
    let mut h = game(Proof::Winnable, Proof::Unwinnable, STANDARD);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    assert!(h.text().contains(HERE_NO));
    assert_eq!(status(&h), None);
}

#[test]
fn the_facts_fit_the_panel_and_the_status_line_in_every_language() {
    for locale in Locale::offered() {
        let mut h = board_game(locale, KLONDIKE, SEED, STANDARD.0, STANDARD.1);
        {
            let mut solver = h.solver.borrow_mut();
            solver.verdicts.insert(SEED, Proof::Winnable);
            solver.position_proof = Some(Proof::Unwinnable);
        }
        h.send(Input::Tick);
        ask_after_a_move(&mut h);
        h.send(Input::Tick);
        set_locale(locale);
        let panel: String = h
            .lines()
            .iter()
            .map(|line| line.chars().skip(100).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        for (key, answer_key, mark) in [
            ("board.header.deal", "board.header.answer_yes", "√"),
            ("board.header.here", "board.header.answer_no", "×"),
        ] {
            let answer = tf(answer_key, &[("sign", mark)]);
            let fact = tf(key, &[("answer", &answer)]);
            assert!(panel.contains(&fact), "{locale:?}: {fact}\n{panel}");
        }
        for key in [
            "board.status.winnable_deal_yes",
            "board.status.winnable_deal_no",
            "board.status.winnable_deal_unknown",
            "board.status.winnable_here_yes",
            "board.status.winnable_here_no",
            "board.status.winnable_here_unknown",
            "board.status.winnable_off",
            "board.status.winnable_asked",
        ] {
            let text = t(key).into_owned();
            assert!(text.chars().count() <= 40, "{locale:?}: {text}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_narrow_screen_says_every_answer_in_every_language() {
    for locale in Locale::offered() {
        let mut h = crowded(locale, Proof::Winnable, Proof::Unwinnable);
        ask_after_a_move(&mut h);
        h.send(Input::Tick);
        set_locale(locale);
        let text = h.text();
        let answer = tf("board.header.answer_no", &[("sign", "×")]);
        let fact = tf("board.header.here", &[("answer", &answer)]);
        let told = t("board.status.winnable_here_no").into_owned();
        assert!(
            text.contains(&fact) || text.contains(&told),
            "{locale:?}: neither the fact nor the status line says it\n{text}"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_checking_note_of_the_status_line_goes_when_the_facts_show_the_answer() {
    let mut h = game(Proof::Winnable, Proof::Winnable, COMPACT);
    ask_after_a_move(&mut h);
    h.send(Input::Tick);
    assert_ne!(status(&h), Some("board.status.winnable_asked"));
    assert!(!h.text().contains("Checking if it is winnable"));
}
