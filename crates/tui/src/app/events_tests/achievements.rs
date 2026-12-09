use std::time::Duration;

use oxysol_core::achievements::{ids, keys};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::events::NOTICE_DURATION;
use crate::input::Input;
use crate::screens::Effect;

fn now_row_of(h: &mut Harness) -> String {
    let prefix = tf("board.action.now", &[("text", "")]);
    h.lines()
        .into_iter()
        .find(|line| line.starts_with(&prefix))
        .expect("board has Now: row")
}

#[test]
fn a_win_runs_both_observers_and_the_save_without_borrow_conflicts() {
    let mut h = harness_one_move_from_win(true, 1);
    h.advance(1);
    assert!(h.app.board().is_won());
    let storage = h.storage.borrow();
    assert!(storage.game.is_none());
    assert_eq!(storage.counters.get(keys::WINS), 1);
    assert!(storage.achievements.contains_key(ids::FIRST_WIN));
    assert!(storage.achievements.contains_key(ids::WIN_AFTER_RESTART));
    drop(storage);
    assert!(h.app.active_notice().is_some());
    h.press(KeyCode::Enter);
    h.press(KeyCode::Esc);
    h.app.apply(Effect::Goto(Screen::Achievements));
    let text = h.text();
    assert!(text.contains("First win") && text.contains("Win after restart"));
}

#[test]
fn board_event_preempts_an_active_notice_which_returns_once_the_event_clears() {
    let mut h = Harness::new();
    start_klondike(&mut h);
    let earned = t("achievements.item.first_game.name").into_owned();
    assert!(h.app.active_notice().is_some());
    assert!(now_row_of(&mut h).contains(&earned));

    h.type_char('u');
    let nothing = t("board.status.nothing_to_undo").into_owned();
    let during_event = now_row_of(&mut h);
    assert!(during_event.contains(&nothing), "{during_event:?}");
    assert!(!during_event.contains(&earned), "{during_event:?}");

    h.now += Duration::from_secs(1);
    h.press(KeyCode::Right);
    assert!(h.app.active_notice().is_some());
    let after_clear = now_row_of(&mut h);
    assert!(!after_clear.contains(&nothing), "{after_clear:?}");
    assert!(after_clear.contains(&earned), "{after_clear:?}");

    h.now += NOTICE_DURATION;
    h.send(Input::Tick);
    assert!(h.app.active_notice().is_none());
    assert!(!now_row_of(&mut h).contains(&earned));
}
