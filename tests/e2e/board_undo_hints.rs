//! Taking moves back, starting again and asking for a hint on the board, by keys and by mouse.

use oxysol_core::PileRef;
use oxysol_tui::SoundCue;
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers};
use oxysol_tui::settings::HintMode;

use crate::support::board::{
    assert_header, assert_now, click_move, folder, klondike_with, moves, play_seed_five_move,
};
use crate::support::harness::Harness;

#[test]
fn j_brd_09_moves_are_undone_and_redone_to_both_ends() {
    let ways: [[fn(&mut Harness); 2]; 3] = [
        [|h| h.type_char('u'), |h| h.type_char('r')],
        [
            |h| h.press_with(KeyCode::Char('z'), KeyModifiers::CONTROL),
            |h| h.press_with(KeyCode::Char('y'), KeyModifiers::CONTROL),
        ],
        [|h| click_move(h, "Undo"), |h| click_move(h, "Redo")],
    ];
    for [undo, redo] in ways {
        let folder = folder();
        let mut h = klondike_with(&folder, |_| {});
        play_seed_five_move(&mut h);
        let mark = h.cue_count();
        undo(&mut h);
        assert_now(&mut h, "√ Undone: seven of hearts (Tableau 1 -> Tableau 4)");
        assert_header(&mut h, "Moves: 0");
        redo(&mut h);
        assert_now(&mut h, "√ Redone: seven of hearts (Tableau 4 -> Tableau 1)");
        assert_header(&mut h, "Moves: 1");
        assert_eq!(game_cues(&h, mark), [SoundCue::Undo, SoundCue::Undo]);

        h.type_char('r');
        assert_now(&mut h, "× Nothing to redo.");
        h.type_char('u');
        h.type_char('u');
        assert_now(&mut h, "× Nothing to undo.");
        assert_eq!(moves(&h), 0);
    }
}

#[test]
fn j_brd_10_without_undo_a_restart_is_counted() {
    let restarts: [fn(&mut Harness); 2] = [
        |h| {
            h.type_char('R');
            assert!(h.text().contains("The restart will be"));
            h.press(KeyCode::Left);
            h.press(KeyCode::Enter);
        },
        |h| {
            click_move(h, "Restart");
            h.click_on("Yes");
        },
    ];
    for restart in restarts {
        let folder = folder();
        let mut h = klondike_with(&folder, |settings| settings.undo_allowed = false);
        play_seed_five_move(&mut h);
        assert_header(&mut h, "No undo");
        for key in ['u', 'r'] {
            h.type_char(key);
            assert_now(&mut h, "× Undo is off in this game.");
        }
        for row in ["× Undo: Undo is off", "× Redo: Undo is off"] {
            click_move(&mut h, row);
            assert_eq!(moves(&h), 1);
        }
        restart(&mut h);
        assert!(h.modal().is_none());
        assert_header(&mut h, "Moves: 0");
        assert_header(&mut h, "Restarts: 1");
    }
}

/// The cues since `mark` that the game made, without those of the window of possible moves.
fn game_cues(h: &Harness, mark: usize) -> Vec<SoundCue> {
    let mut cues = h.cues_since(mark);
    cues.retain(|cue| !matches!(cue, SoundCue::MenuSelect | SoundCue::MenuBack));
    cues
}

#[test]
fn j_brd_11_a_hint_marks_the_card_and_its_target() {
    let hints: [fn(&mut Harness); 2] = [|h| h.type_char('h'), |h| click_move(h, "Hint")];
    for hint in hints {
        for mode in [HintMode::Player, HintMode::Rules] {
            let folder = folder();
            let mut h = klondike_with(&folder, |settings| settings.hint_mode = mode);
            let mark = h.cue_count();
            hint(&mut h);
            assert_eq!(game_cues(&h, mark), [SoundCue::Hint]);
            assert_now(
                &mut h,
                "Now: Hint: seven of hearts (Tableau 4 -> Tableau 1)",
            );
            let hinted: Vec<PileRef> = h
                .app
                .board()
                .marks()
                .hints
                .iter()
                .map(|pos| pos.pile)
                .collect();
            assert_eq!(hinted, [PileRef::Tableau(3), PileRef::Tableau(0)]);
            let text = h.text();
            assert!(text.contains("7♥►?→"), "{text}");
            assert!(text.contains("8♠─→?"), "{text}");
        }
    }
}

#[test]
fn j_brd_11_a_full_hint_without_an_answer_falls_back_to_the_usual_one() {
    let folder = folder();
    let mut h = klondike_with(&folder, |settings| settings.hint_mode = HintMode::Full);
    h.type_char('h');
    assert_now(
        &mut h,
        "Now: Hint: seven of hearts (Tableau 4 -> Tableau 1)",
    );
    assert_now(&mut h, "× Not found; showing normal hint.");
}
