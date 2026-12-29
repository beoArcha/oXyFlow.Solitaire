//! Tests of the console font steps, of the size limits and of returning the font the console had.

use std::cell::RefCell;
use std::rc::Rc;

use super::*;

const START: i16 = 16;

fn face(name: &str) -> [u16; 32] {
    let mut face = [0_u16; 32];
    for (slot, unit) in face.iter_mut().zip(name.encode_utf16()) {
        *slot = unit;
    }
    face
}

fn info(height: i16) -> FontInfo {
    FontInfo {
        index: 7,
        width: 8,
        height,
        family: 54,
        weight: 400,
        face: face("Consolas"),
    }
}

#[derive(Default)]
struct State {
    font: Option<FontInfo>,
    sets: Vec<FontInfo>,
    refuse_set: bool,
    largest_at_start: Option<(u16, u16)>,
}

struct Fake(Rc<RefCell<State>>);

impl Console for Fake {
    fn font(&self) -> io::Result<FontInfo> {
        self.0
            .borrow()
            .font
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn set_font(&mut self, font: &FontInfo) -> io::Result<()> {
        let mut state = self.0.borrow_mut();
        if state.refuse_set {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        state.sets.push(*font);
        state.font = Some(*font);
        Ok(())
    }

    fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> {
        let largest = self.0.borrow().largest_at_start?;
        cells_at_height(largest, u16::try_from(START).ok()?, height)
    }
}

fn state_with(font: Option<FontInfo>) -> Rc<RefCell<State>> {
    Rc::new(RefCell::new(State {
        font,
        ..State::default()
    }))
}

fn zoom_of(state: &Rc<RefCell<State>>) -> FontZoom {
    FontZoom::new(Box::new(Fake(Rc::clone(state)))).expect("the fake console can be read")
}

fn height(state: &Rc<RefCell<State>>) -> Option<i16> {
    state.borrow().font.map(|font| font.height)
}

fn zoom_on_screen(largest_at_start: Option<(u16, u16)>) -> (Rc<RefCell<State>>, FontZoom) {
    let state = Rc::new(RefCell::new(State {
        font: Some(info(START)),
        largest_at_start,
        ..State::default()
    }));
    (Rc::clone(&state), zoom_of(&state))
}

#[test]
fn larger_and_smaller_move_two_pixels() {
    assert_eq!(target_height(START, 16, FontStep::Larger), Some(18));
    assert_eq!(target_height(START, 16, FontStep::Smaller), Some(14));
    assert_eq!(target_height(START, 18, FontStep::Smaller), Some(16));
}

#[test]
fn the_limits_change_nothing_and_never_pass() {
    assert_eq!(target_height(START, MAX_HEIGHT, FontStep::Larger), None);
    assert_eq!(target_height(START, MIN_HEIGHT, FontStep::Smaller), None);
    assert_eq!(
        target_height(START, MAX_HEIGHT - 1, FontStep::Larger),
        Some(MAX_HEIGHT)
    );
    assert_eq!(
        target_height(START, MIN_HEIGHT + 1, FontStep::Smaller),
        Some(MIN_HEIGHT)
    );
}

#[test]
fn reset_returns_to_the_start_size_and_is_a_no_op_there() {
    assert_eq!(target_height(START, 24, FontStep::Reset), Some(START));
    assert_eq!(target_height(START, 10, FontStep::Reset), Some(START));
    assert_eq!(target_height(START, START, FontStep::Reset), None);
}

#[test]
fn the_steps_change_the_size_and_keep_the_face() {
    let state = state_with(Some(info(START)));
    let mut zoom = zoom_of(&state);
    assert!(zoom.step(FontStep::Larger));
    assert!(zoom.step(FontStep::Larger));
    assert_eq!(height(&state), Some(20));
    assert!(zoom.step(FontStep::Smaller));
    assert_eq!(height(&state), Some(18));
    assert!(zoom.step(FontStep::Reset));
    assert_eq!(height(&state), Some(START));
    assert!(!zoom.step(FontStep::Reset));
    let state = state.borrow();
    assert!(state.sets.iter().all(|font| font.face == face("Consolas")));
    assert!(
        state
            .sets
            .iter()
            .all(|font| font.index == 7 && font.family == 54)
    );
}

#[test]
fn a_step_lets_the_system_pick_the_width_and_reset_restores_the_start_width() {
    let state = state_with(Some(info(START)));
    let mut zoom = zoom_of(&state);
    assert!(zoom.step(FontStep::Larger));
    assert_eq!(state.borrow().font.map(|font| font.width), Some(0));
    assert!(zoom.step(FontStep::Reset));
    assert_eq!(state.borrow().font.map(|font| font.width), Some(8));
}

#[test]
fn a_limit_makes_no_call() {
    let state = state_with(Some(info(MAX_HEIGHT)));
    let mut zoom = zoom_of(&state);
    assert!(!zoom.step(FontStep::Larger));
    assert!(state.borrow().sets.is_empty());
}

#[test]
fn a_console_that_refuses_is_not_an_error() {
    let state = state_with(Some(info(START)));
    let mut zoom = zoom_of(&state);
    state.borrow_mut().refuse_set = true;
    assert!(!zoom.step(FontStep::Larger));
    assert_eq!(height(&state), Some(START));
}

#[test]
fn an_unreadable_console_gives_no_zoom() {
    let state = state_with(None);
    assert!(FontZoom::new(Box::new(Fake(state))).is_none());
}

#[cfg(not(windows))]
#[test]
fn a_platform_without_a_console_api_has_no_font() {
    assert!(ClassicConsole.font().is_err());
    assert!(FontZoom::new(Box::new(ClassicConsole)).is_none());
}

pub(in crate::console) fn capture_font_logs(level: tracing::Level, f: impl FnOnce()) -> String {
    crate::test_support::capture_logs(level, f)
}

#[test]
fn apply_face_unregistered_logs_requested_and_actual_face() {
    struct KeepsConsolas(FontInfo);
    impl Console for KeepsConsolas {
        fn font(&self) -> io::Result<FontInfo> {
            Ok(self.0)
        }
        fn set_font(&mut self, _font: &FontInfo) -> io::Result<()> {
            Ok(())
        }
    }
    let mut console = KeepsConsolas(info(START));
    let mut saved = None;

    let log = capture_font_logs(tracing::Level::INFO, || {
        assert_eq!(
            card_font::apply_face(&mut console, &mut saved, "Lucida Console"),
            CardFontState::NotRegistered
        );
    });

    assert!(log.contains("face=\"Lucida Console\""), "{log}");
    assert!(log.contains("actual=Consolas"), "{log}");
    assert!(log.contains("not registered"), "{log}");
}

#[test]
fn use_size_refused_logs_height_and_cause() {
    let state = state_with(Some(info(START)));
    let mut zoom = zoom_of(&state);
    state.borrow_mut().refuse_set = true;

    let log = capture_font_logs(tracing::Level::INFO, || {
        assert!(!zoom.use_size(Some(24)));
    });

    assert!(log.contains("height=Some(24)"), "{log}");
    assert!(log.contains("permission denied"), "{log}");
}

#[test]
fn cells_scale_from_the_largest_window_at_the_current_font() {
    assert_eq!(cells_at_height((120, 36), 16, 32), Some((60, 18)));
    assert_eq!(cells_at_height((120, 36), 16, 18), Some((106, 32)));
    assert_eq!(cells_at_height((120, 36), 0, 18), None);
    assert_eq!(cells_at_height((120, 36), 16, 0), None);
    assert_eq!(cells_at_height((0, 36), 16, 18), None);
}

#[test]
fn a_large_screen_keeps_every_offered_size() {
    for size in [12_u16, 14, 16, 18, 20, 24, 28, 32] {
        let (state, mut zoom) = zoom_on_screen(Some((320, 120)));
        assert!(zoom.use_size(Some(size)), "{size}");
        assert_eq!(
            height(&state),
            Some(i16::try_from(size).unwrap_or_default()),
            "{size}"
        );
    }
}

#[test]
fn a_small_screen_takes_the_largest_size_that_fits() {
    let (state, mut zoom) = zoom_on_screen(Some((120, 36)));
    assert_eq!(zoom.cells_for_height(32), Some((60, 18)));
    assert!(zoom.use_size(Some(32)));
    assert_eq!(height(&state), Some(18));
}

#[test]
fn an_unknown_screen_size_changes_nothing() {
    let (state, mut zoom) = zoom_on_screen(None);
    assert_eq!(zoom.cells_for_height(32), None);
    assert!(zoom.use_size(Some(32)));
    assert_eq!(height(&state), Some(32));
}

#[test]
fn when_nothing_fits_the_smallest_offered_size_is_taken() {
    let (state, mut zoom) = zoom_on_screen(Some((60, 20)));
    assert!(zoom.use_size(Some(32)));
    assert_eq!(height(&state), Some(12));
}

#[test]
fn an_unreadable_cell_size_is_logged_once_and_again_after_a_success() {
    let state = state_with(Some(info(START)));
    let zoom = zoom_of(&state);

    let log = capture_font_logs(tracing::Level::DEBUG, || {
        state.borrow_mut().font = None;
        assert_eq!(zoom.cell_size(), None);
        assert_eq!(zoom.cell_size(), None);
        state.borrow_mut().font = Some(info(START));
        assert!(zoom.cell_size().is_some());
        state.borrow_mut().font = None;
        assert_eq!(zoom.cell_size(), None);
    });

    assert_eq!(log.matches("read for cell size").count(), 2, "{log}");
    assert!(log.contains("error="), "{log}");
}
