use std::time::Duration;

use super::{FRAME_STEP, MAX_DURATION, duration, frame_at};

#[test]
fn duration_steps_on_frame_transitions_and_caps_at_four_seconds() {
    assert_eq!(MAX_DURATION, Duration::from_secs(4));
    assert_eq!(FRAME_STEP, Duration::from_millis(200));
    assert_eq!(duration(0), Duration::ZERO);
    assert_eq!(duration(1), Duration::ZERO);
    assert_eq!(duration(2), Duration::from_millis(200));
    assert_eq!(duration(5), Duration::from_millis(800));
    assert_eq!(duration(21), Duration::from_secs(4));
    assert_eq!(duration(40), Duration::from_secs(4));
}

#[test]
fn frame_at_handles_single_multi_and_capped_sequences() {
    assert_eq!(frame_at(1, Duration::ZERO, false), (0, true));
    assert_eq!(frame_at(1, Duration::from_secs(2), false), (0, true));

    assert_eq!(frame_at(4, Duration::ZERO, false), (0, false));
    assert_eq!(frame_at(4, Duration::from_millis(199), false), (0, false));
    assert_eq!(frame_at(4, Duration::from_millis(200), false), (1, false));
    assert_eq!(frame_at(4, Duration::from_millis(400), false), (2, false));
    assert_eq!(frame_at(4, Duration::from_millis(600), false), (3, true));
    assert_eq!(frame_at(4, Duration::from_secs(5), false), (3, true));

    assert_eq!(frame_at(30, Duration::ZERO, false), (0, false));
    assert!(!frame_at(30, Duration::from_millis(3999), false).1);
    assert_eq!(frame_at(30, Duration::from_secs(4), false), (29, true));
}

#[test]
fn reduced_motion_starts_on_final_static_frame_as_done() {
    assert_eq!(frame_at(4, Duration::ZERO, true), (3, true));
    assert_eq!(frame_at(30, Duration::from_millis(200), true), (29, true));
    assert_eq!(frame_at(1, Duration::ZERO, true), (0, true));
}
