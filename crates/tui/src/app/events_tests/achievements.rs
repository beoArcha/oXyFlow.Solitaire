use std::time::Duration;

use oxysol_core::achievements::{ids, keys};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::effect::Effect;
use crate::events::NOTICE_DURATION;
use crate::input::Input;
use crate::storage::Storage;

fn storage_with_earned(records: &[(&str, i64)]) -> MemoryStorage {
    let mut storage = MemoryStorage::new();
    for (id, at) in records {
        storage
            .record_achievement(id, *at)
            .expect("seed an earned achievement");
    }
    storage
}

fn header_line(h: &mut Harness) -> String {
    h.lines()
        .into_iter()
        .find(|line| line.contains("seed "))
        .expect("board has a header row")
}

#[test]
fn the_menu_shows_the_latest_achievement_in_its_corner() {
    let storage = storage_with_earned(&[(ids::FIRST_WIN, 100), (ids::TEN_WINS, 200)]);
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    assert_eq!(
        h.app.latest_achievement().map(|latest| latest.id),
        Some(ids::TEN_WINS)
    );
    let first_line = h.lines()[0].clone();
    assert!(first_line.contains("∞ Ten wins"), "{first_line:?}");
}

#[test]
fn the_menu_corner_uses_the_ascii_icon_in_ascii_mode() {
    let storage = storage_with_earned(&[(ids::TEN_WINS, 200)]);
    let mut h = Harness::with(storage, PLAIN, 100, 30);
    assert!(h.text().contains("10 Ten wins"), "{}", h.text());
}

#[test]
fn nothing_earned_shows_no_corner() {
    let mut h = Harness::new();
    assert!(h.app.latest_achievement().is_none());
    assert!(!h.text().contains("First win"));
}

#[test]
fn a_new_achievement_appears_in_the_corner_right_after_the_win() {
    let mut h = harness_one_move_from_win(true, 0);
    h.advance(1);
    assert!(h.app.board().is_won());
    assert_eq!(
        h.app.latest_achievement().map(|latest| latest.id),
        Some(ids::WIN_WITHOUT_HELP)
    );
    h.app.apply(Effect::Goto(Screen::MainMenu));
    let first_line = h.lines()[0].clone();
    assert!(
        first_line.contains("§ Win without help"),
        "corner missing on the menu right after the win: {first_line:?}"
    );
}

#[test]
fn after_a_win_the_board_corner_behind_the_win_screen_shows_the_newest_achievement() {
    let mut h = harness_one_move_from_win(true, 1);
    h.app.apply(Effect::Apply(Settings {
        interface_size: crate::layout::InterfaceSize::XL,
        ..h.app.settings().clone()
    }));
    h.resize(200, 60);
    h.advance(1);
    assert!(h.app.board().is_won());
    assert!(matches!(h.app.modal(), Some(Modal::Win(_))));
    assert_eq!(
        h.app.latest_achievement().map(|latest| latest.id),
        Some(ids::WIN_WITHOUT_HELP)
    );
    let heading = corner_row(&mut h, true);
    assert!(!heading.contains("Win without help"), "{heading:?}");
    expire_notices(&mut h);
    let heading = corner_row(&mut h, true);
    assert!(heading.contains("Win without help"), "{heading:?}");
    assert!(!heading.contains("First win"), "{heading:?}");
}

fn expire_notices(h: &mut Harness) {
    for _ in 0..4 {
        if h.app.active_notice().is_none() {
            break;
        }
        h.now += NOTICE_DURATION;
        h.send(Input::Tick);
    }
    assert!(h.app.active_notice().is_none(), "notices did not expire");
}

fn corner_row(h: &mut Harness, wide: bool) -> String {
    if wide {
        h.lines()
            .into_iter()
            .find(|line| line.contains("Game") && line.contains("New game"))
            .expect("the Game compartment heading row")
    } else {
        header_line(h)
    }
}

#[test]
fn the_board_corner_waits_until_the_achievement_message_is_gone() {
    for (cols, rows) in [(120, 40), (200, 50)] {
        let wide = cols > 130;
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, cols, rows);
        start_klondike(&mut h);
        assert!(h.app.active_notice().is_some());
        let corner = corner_row(&mut h, wide);
        assert!(!corner.contains("First game"), "{cols}x{rows}: {corner:?}");
        let now = now_row_of(&mut h);
        assert!(now.contains("First game"), "{cols}x{rows}: {now:?}");

        h.now += NOTICE_DURATION;
        h.send(Input::Tick);
        assert!(h.app.active_notice().is_none());
        let corner = corner_row(&mut h, wide);
        assert!(corner.contains("☺ First game"), "{cols}x{rows}: {corner:?}");
    }
}

#[test]
fn the_header_row_shows_the_corner_at_its_right_end() {
    let storage = storage_with_earned(&[(ids::FIRST_GAME, 100), (ids::FIRST_WIN, 200)]);
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    start_klondike(&mut h);
    let header = header_line(&mut h);
    assert!(header.contains("☼ First win"), "{header:?}");
    assert!(
        header.find("☼ First win").expect("corner position") > header.find("seed ").expect("seed"),
        "the corner stands after the facts: {header:?}"
    );
}

#[test]
fn the_game_box_shows_the_corner_beside_the_new_game_button_at_wide_size() {
    let storage = storage_with_earned(&[(ids::FIRST_WIN, 100)]);
    let mut h = Harness::with(storage, TRUE_COLOR, 200, 50);
    start_klondike(&mut h);
    expire_notices(&mut h);
    let heading = corner_row(&mut h, true);
    assert!(heading.contains("☺ First game"), "{heading:?}");
}

#[test]
fn at_100x30_the_corner_is_dropped_first_and_no_fact_moves() {
    let plain_storage = storage_with_earned(&[(ids::FIRST_GAME, 50)]);
    let mut plain = Harness::with(plain_storage, TRUE_COLOR, 100, 30);
    start_klondike(&mut plain);
    let seeded_storage =
        storage_with_earned(&[(ids::FIRST_GAME, 50), (ids::FIVE_HUNDRED_WINS, 100)]);
    let mut seeded = Harness::with(seeded_storage, TRUE_COLOR, 100, 30);
    start_klondike(&mut seeded);

    let plain_line = header_line(&mut plain);
    let seeded_line = header_line(&mut seeded);
    assert!(
        !seeded_line.contains("Five hundred wins"),
        "{seeded_line:?}"
    );
    assert_eq!(
        seeded_line.trim_end(),
        plain_line.replace("☺ First game", "").trim_end(),
        "every fact stays where it was:\n{plain_line:?}\n{seeded_line:?}"
    );
}

#[test]
fn each_notice_after_a_win_is_visible_for_its_time() {
    let mut h = harness_one_move_from_win(true, 1);
    h.advance(1);
    assert!(h.app.board().is_won());
    assert!(
        now_row_of(&mut h).contains("First win"),
        "{:?}",
        now_row_of(&mut h)
    );

    h.now += NOTICE_DURATION;
    h.send(Input::Tick);
    assert!(
        now_row_of(&mut h).contains("Win after restart"),
        "{:?}",
        now_row_of(&mut h)
    );

    h.now += NOTICE_DURATION;
    h.send(Input::Tick);
    assert!(
        now_row_of(&mut h).contains("Win without help"),
        "{:?}",
        now_row_of(&mut h)
    );
}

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
    assert!(storage.saved.is_empty());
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
