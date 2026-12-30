use super::*;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR, capture_logs};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::cell::Cell;
use std::collections::VecDeque;
use std::panic;

fn key(c: char) -> Input {
    Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

#[test]
fn events_are_translated_to_inputs() {
    let press = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(translate(Event::Key(press)), Input::Key(press));
    assert_eq!(
        translate(Event::Paste("golf 42".to_owned())),
        Input::Paste("golf 42".to_owned())
    );
    assert_eq!(translate(Event::Resize(80, 24)), Input::Resize(80, 24));
    assert_eq!(translate(Event::FocusLost), Input::Tick);
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 1,
        row: 2,
        modifiers: KeyModifiers::NONE,
    };
    assert_eq!(translate(Event::Mouse(click)), Input::Mouse(click));
}

#[test]
fn the_loop_draws_every_input_until_the_player_quits() {
    let Harness {
        mut app,
        mut terminal,
        ..
    } = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 40);
    let mut script = VecDeque::from([
        Input::Tick,
        key('?'),
        Input::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Input::Resize(100, 30),
        key('q'),
        Input::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
        Input::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    ]);
    let mut frames = 0;
    let result = drive(
        &mut app,
        &SystemClock,
        |app| {
            frames += 1;
            if frames > 20 {
                return Err(io::Error::other("the loop did not stop"));
            }
            terminal
                .draw(|frame| app.draw(frame))
                .map(|_| ())
                .unwrap_or_else(|never| match never {});
            Ok(())
        },
        || Ok(script.pop_front().unwrap_or(Input::Tick)),
    );
    assert!(result.is_ok());
    assert!(app.should_quit());
    assert!(script.is_empty());
    assert_eq!(frames, 7);
}

#[test]
fn the_loop_never_draws_after_quit_and_stops_on_an_io_error() {
    let Harness { mut app, .. } = Harness::new();
    let mut draws = 0;
    let failed = drive(
        &mut app,
        &SystemClock,
        |_| {
            draws += 1;
            Ok(())
        },
        || Err(io::Error::other("input lost")),
    );
    assert!(failed.is_err());
    assert_eq!(draws, 1);
    assert!(!app.should_quit());
}

#[test]
fn a_draw_failure_stops_the_loop() {
    let Harness { mut app, .. } = Harness::new();
    let failed = drive(
        &mut app,
        &SystemClock,
        |_| Err(io::Error::other("terminal gone")),
        || Ok(Input::Tick),
    );
    assert!(failed.is_err());
}

thread_local! {
    static RESTORES: Cell<u32> = const { Cell::new(0) };
}

fn count_restore() -> io::Result<()> {
    RESTORES.set(RESTORES.get() + 1);
    Ok(())
}

const COUNTED: &[RestoreStep] = &[("count", count_restore)];

#[test]
fn a_normal_exit_restores_the_terminal_once() {
    let mode = GameMode::new(COUNTED);
    let guard = mode.begin();
    assert_eq!(RESTORES.get(), 0);
    drop(guard);
    assert_eq!(RESTORES.get(), 1);
}

#[test]
fn an_error_exit_restores_the_terminal_once() {
    let mode = GameMode::new(COUNTED);
    let failing = || -> io::Result<()> {
        let _guard = mode.begin();
        Err(io::Error::other("terminal gone"))
    };
    assert!(failing().is_err());
    assert_eq!(RESTORES.get(), 1);
}

#[test]
fn unwinding_after_the_panic_hook_does_not_restore_again() {
    let mode = GameMode::new(COUNTED);
    let unwound = panic::catch_unwind(|| {
        let _guard = mode.begin();
        assert!(mode.end().is_empty());
        assert_eq!(RESTORES.get(), 1);
        panic::resume_unwind(Box::new("the hook has run"));
    });
    assert!(unwound.is_err());
    assert_eq!(RESTORES.get(), 1);
}

#[test]
fn a_terminal_that_never_entered_game_mode_is_left_alone() {
    assert!(GameMode::new(COUNTED).end().is_empty());
    assert_eq!(RESTORES.get(), 0);
}

#[test]
fn bracketed_paste_is_used_only_where_crossterm_reads_it() {
    assert!(uses_bracketed_paste(false));
    assert!(!uses_bracketed_paste(true));
}

#[test]
fn bracketed_paste_is_switched_off_only_where_it_was_switched_on() {
    let has_disable = |steps: &'static [RestoreStep]| {
        steps
            .iter()
            .any(|(name, _)| *name == "disable bracketed paste")
    };
    assert!(has_disable(restore_steps(true)), "{RESTORE_STEPS:?}");
    assert!(!has_disable(restore_steps(false)));
    assert_eq!(restore_steps(true).len(), 5);
    assert_eq!(restore_steps(false).len(), 4);
}

const FAILING_FIRST: &[RestoreStep] = &[
    ("first", || Err(io::Error::other("refused"))),
    ("second", count_restore),
    ("third", || Err(io::Error::other("gone"))),
];

#[test]
fn a_failed_step_stops_no_other_step_and_is_returned_without_logging() {
    let mode = GameMode::new(FAILING_FIRST);
    let guard = mode.begin();
    let mut steps = Vec::new();
    let logged = capture_logs(|| steps.extend(mode.end().into_iter().map(|failure| failure.step)));
    drop(guard);
    assert_eq!(steps, ["first", "third"]);
    assert_eq!(RESTORES.get(), 1);
    assert!(logged.is_empty(), "{logged:?}");
}

#[test]
fn the_guard_logs_every_failed_step() {
    let mode = GameMode::new(FAILING_FIRST);
    let logged = capture_logs(|| drop(mode.begin()));
    assert_eq!(RESTORES.get(), 1);
    assert_eq!(logged.len(), 2, "{logged:?}");
}

#[test]
fn a_resize_to_the_same_size_redraws_the_whole_screen_once() {
    let Harness {
        mut app,
        mut terminal,
        ..
    } = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 40);
    let mut script = VecDeque::from([
        Input::Tick,
        Input::Resize(120, 40),
        Input::Tick,
        key('q'),
        Input::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
        Input::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    ]);
    let mut frames = 0;
    let mut clears = 0;
    let result = drive(
        &mut app,
        &SystemClock,
        |app| {
            frames += 1;
            if frames > 20 {
                return Err(io::Error::other("the loop did not stop"));
            }
            if app.take_redraw_all() {
                clears += 1;
                terminal.clear().unwrap_or_else(|never| match never {});
            }
            terminal
                .draw(|frame| app.draw(frame))
                .map(|_| ())
                .unwrap_or_else(|never| match never {});
            Ok(())
        },
        || Ok(script.pop_front().unwrap_or(Input::Tick)),
    );
    assert!(result.is_ok());
    assert!(app.should_quit());
    assert!(script.is_empty());
    assert_eq!(clears, 1);
}

#[test]
fn back_to_back_resizes_before_one_draw_clear_at_most_once() {
    let Harness { mut app, .. } = Harness::with(MemoryStorage::new(), TRUE_COLOR, 120, 40);
    let now = SystemClock.now();
    app.handle(Input::Resize(130, 40), now);
    app.handle(Input::Resize(120, 40), now);
    assert!(app.take_redraw_all());
    assert!(!app.take_redraw_all());
}
