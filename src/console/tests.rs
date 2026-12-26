//! Tests of the console window size the game asks for and of the wait before an exit after an
//! error.

use std::cell::Cell;

use super::*;

#[test]
fn only_a_failed_run_in_an_owned_interactive_console_pauses() {
    assert!(should_pause(true, true, true));
    assert!(!should_pause(false, true, true));
    assert!(!should_pause(true, false, true));
    assert!(!should_pause(true, true, false));
    assert!(!should_pause(false, false, false));
}

#[test]
fn widened_increases_width_to_target_and_preserves_larger_width() {
    assert_eq!(widened((120, 30), (200, 60)), Some((130, 30)));
    assert_eq!(widened((100, 30), (200, 60)), Some((130, 30)));
    assert_eq!(widened((140, 20), (200, 60)), Some((140, 30)));
}

#[test]
fn widened_ensures_minimum_rows_and_keeps_larger_height() {
    assert_eq!(widened((120, 25), (200, 60)), Some((130, 30)));
    assert_eq!(widened((120, 45), (200, 60)), Some((130, 45)));
}

#[test]
fn widened_returns_none_when_both_targets_already_met() {
    assert_eq!(widened((130, 30), (200, 60)), None);
    assert_eq!(widened((130, 40), (200, 60)), None);
    assert_eq!(widened((150, 50), (200, 60)), None);
}

#[test]
fn widened_returns_none_when_largest_cannot_fit_target_columns() {
    assert_eq!(widened((120, 30), (125, 60)), None);
    assert_eq!(widened((100, 30), (129, 60)), None);
}

#[test]
fn widened_returns_none_when_largest_cannot_fit_target_rows() {
    assert_eq!(widened((120, 25), (200, 28)), None);
    assert_eq!(widened((120, 45), (200, 40)), None);
}

#[test]
fn default_console_target_is_130_columns() {
    assert_eq!(TARGET_COLUMNS, 130);
    assert_eq!(TARGET_ROWS, 30);
}

#[test]
fn fit_window_clamps_to_largest_and_rejects_zero() {
    assert_eq!(fit_window((130, 40), (200, 60)), Some((130, 40)));
    assert_eq!(fit_window((260, 80), (220, 55)), Some((220, 55)));
    assert_eq!(fit_window((0, 40), (200, 60)), None);
    assert_eq!(fit_window((130, 40), (200, 0)), None);
}

#[test]
fn a_panic_is_held_once_and_then_goes_on() {
    let holds = Cell::new(0);
    let held = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        hold_after_panic(
            || panic::resume_unwind(Box::new("the game panicked")),
            || holds.set(holds.get() + 1),
        )
    }));
    let payload = held.map_err(|payload| payload.downcast_ref::<&str>().copied());
    assert_eq!(payload, Err::<(), _>(Some("the game panicked")));
    assert_eq!(holds.get(), 1);
}

#[test]
fn a_run_without_a_panic_is_not_held() {
    let holds = Cell::new(0);
    let outcome = hold_after_panic(|| 7, || holds.set(holds.get() + 1));
    assert_eq!((outcome, holds.get()), (7, 0));
}
