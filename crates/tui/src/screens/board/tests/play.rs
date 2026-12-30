//! A move played by its snapshot code (P8-78): it counts and ends like the move of the hand, and a
//! refused code changes nothing, not even the hover, the notice or a running auto-finish.

use std::cell::Cell;
use std::time::Duration;

use oxysol_core::{DrawCount, SessionRecord, Variant};
use ratatui::crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};

use super::finish::{KLONDIKE_SEED, at_forced_win};
use super::*;
use crate::events::{AppEvent, Icon, NOTICE_DURATION, Notice, Observer, Outbox};
use crate::input::Input;
use crate::screens::board::status as board_status;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 12345;

/// Queues one notice on the first event it sees, so a test has a notice that must outlive a refused
/// move.
struct OneNotice(Cell<bool>);

impl Observer for OneNotice {
    fn on_event(&mut self, _event: &AppEvent, out: &mut Outbox) {
        if !self.0.replace(true) {
            out.push_notice(Notice::new(Icon::new("!", "!"), "board.status.restarted"));
        }
    }
}

fn hover(h: &mut Harness, column: u16, row: u16) {
    h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
}

fn start_with_a_notice() -> Harness {
    let mut h = Harness::new();
    h.app
        .register_observer(Box::new(OneNotice(Cell::new(false))));
    h.app.apply(Effect::Start {
        variant: KLONDIKE,
        seed: Some(SEED),
        undo_allowed: true,
    });
    h.advance(0);
    h
}

#[test]
fn a_played_code_counts_and_ends_exactly_like_the_key_that_plays_it() {
    let mut by_key = start(KLONDIKE, SEED);
    let mut by_code = start(KLONDIKE, SEED);

    by_key.type_char('s');
    by_code
        .app
        .play_code("S", by_code.now)
        .expect("the stock turn is legal here");

    assert_eq!(by_key.text(), by_code.text(), "the same screen");
    assert_eq!(cues(&by_key), cues(&by_code), "the same sound");
    assert_eq!(moves_made(&by_key), moves_made(&by_code), "the same count");
    assert_eq!(
        board(&by_key).assist(),
        board(&by_code).assist(),
        "the same counters"
    );
    let key_saved = saved_record(&by_key);
    let code_saved = saved_record(&by_code);
    assert!(key_saved.is_some(), "the move was saved");
    assert_eq!(code_saved, key_saved, "the same saved game");

    by_key.type_char('u');
    by_code.type_char('u');
    assert_eq!(
        by_key.text(),
        by_code.text(),
        "undo returns to the same screen"
    );
    assert_eq!(saved_record(&by_code), saved_record(&by_key));
}

/// The history and the undo mode of the saved game, without the playing time, which differs by the
/// instant each harness was built at.
fn saved_record(h: &Harness) -> Option<(SessionRecord, bool)> {
    let storage = h.storage.borrow();
    storage
        .saved
        .latest()
        .map(|game| (game.record.clone(), game.undo_allowed))
}

#[test]
fn a_refused_play_changes_nothing_and_a_running_finish_goes_on() {
    let mut h = start_with_a_notice();
    hover(&mut h, 10, 5);
    assert!(h.app.active_notice().is_some(), "a notice is on the screen");
    assert!(h.app.snapshot().hover.is_some(), "a card is under the pen");

    let before = h.app.snapshot();
    let text = h.text();
    let saved = h.storage.borrow().saved.latest().cloned();
    let late = h.now + NOTICE_DURATION + Duration::from_secs(1);
    let error = h
        .app
        .play_code("T2-", late)
        .expect_err("the code names no target in Klondike");

    assert!(error.to_string().contains("cannot be read"), "{error}");
    assert_eq!(h.app.snapshot(), before, "the state, the hover and all");
    assert_eq!(h.text(), text, "the screen, the notice and all");
    assert!(h.app.active_notice().is_some(), "the notice keeps its time");
    assert_eq!(moves_made(&h), 0, "no move was counted");
    assert_eq!(
        h.storage.borrow().saved.latest().cloned(),
        saved,
        "a refused move writes no save"
    );

    let (mut h, base, _) = at_forced_win(KLONDIKE, KLONDIKE_SEED, true);
    h.advance(1);
    assert_eq!(status(&h), Some(board_status::FINISHING));
    let before = h.app.snapshot();
    let text = h.text();
    let error = h
        .app
        .play_code("T2-", h.now)
        .expect_err("the code is unreadable in Klondike");
    assert!(error.to_string().contains("cannot be read"), "{error}");
    assert_eq!(h.app.snapshot(), before, "the finish is not interrupted");
    assert_eq!(h.text(), text);
    h.advance(1);
    assert_eq!(moves_made(&h), base + 1, "the finish plays on");
}
