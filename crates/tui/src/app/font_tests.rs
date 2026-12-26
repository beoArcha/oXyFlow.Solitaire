use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::*;
use crate::input::Input;
use crate::settings::{Settings, TerminalKind};
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;

struct Recording {
    steps: Rc<RefCell<Vec<FontStep>>>,
    obeys: bool,
}

impl ConsoleFont for Recording {
    fn step(&mut self, step: FontStep) -> bool {
        self.steps.borrow_mut().push(step);
        self.obeys
    }
}

fn harness(obeys: bool) -> (Harness, Rc<RefCell<Vec<FontStep>>>) {
    let steps = Rc::new(RefCell::new(Vec::new()));
    let display = DisplayDeps {
        font: Box::new(Recording {
            steps: Rc::clone(&steps),
            obeys,
        }),
        ..DisplayDeps::none()
    };
    (Harness::with_display(MemoryStorage::new(), display), steps)
}

fn ctrl(h: &mut Harness, code: char) {
    h.send(Input::Key(KeyEvent::new(
        KeyCode::Char(code),
        KeyModifiers::CONTROL,
    )));
}

#[test]
fn ctrl_plus_minus_and_zero_ask_the_console_font() {
    let (mut h, steps) = harness(true);
    ctrl(&mut h, '=');
    ctrl(&mut h, '-');
    ctrl(&mut h, '0');
    assert_eq!(
        *steps.borrow(),
        [FontStep::Larger, FontStep::Smaller, FontStep::Reset]
    );
}

#[test]
fn the_font_keys_work_in_a_terminal_that_is_too_small() {
    let (mut h, steps) = harness(true);
    h.resize(80, 24);
    assert!(h.text().contains("Terminal too small"));
    ctrl(&mut h, '-');
    assert_eq!(*steps.borrow(), [FontStep::Smaller]);
}

#[test]
fn plain_keys_never_reach_the_console_font() {
    let (mut h, steps) = harness(true);
    for code in ['=', '-', '0', '+', '[', ']'] {
        h.type_char(code);
    }
    assert!(steps.borrow().is_empty());
}

#[test]
fn a_console_that_refuses_leaves_the_key_to_the_application() {
    let (mut h, steps) = harness(false);
    ctrl(&mut h, '0');
    assert_eq!(*steps.borrow(), [FontStep::Reset]);
    assert_eq!(h.app.screen(), Screen::MainMenu);
    assert!(!h.app.should_quit());
}

type SharedCell = Rc<Cell<(u16, u16)>>;

struct SizedFont(SharedCell);

struct UnreadableFont;

impl ConsoleFont for UnreadableFont {
    fn step(&mut self, _step: FontStep) -> bool {
        true
    }
}

impl ConsoleFont for SizedFont {
    fn step(&mut self, _step: FontStep) -> bool {
        let (width, height) = self.0.get();
        self.0.set((width, height + 2));
        true
    }

    fn use_size(&mut self, height: Option<u16>) -> bool {
        self.0.set((7, height.unwrap_or(16)));
        true
    }

    fn cell_size(&self) -> Option<(u16, u16)> {
        Some(self.0.get())
    }
}

struct RefitDisplay {
    asked: Rc<Cell<u32>>,
    answer: Rc<Cell<WindowFit>>,
}

impl ConsoleDisplay for RefitDisplay {
    fn set_full_screen(&mut self, _on: bool) -> bool {
        true
    }

    fn set_window_size(&mut self, _columns: u16, _rows: u16) -> bool {
        true
    }

    fn refit_window(&mut self) -> WindowFit {
        self.asked.set(self.asked.get() + 1);
        self.answer.get()
    }
}

struct Sized {
    h: Harness,
    cell: SharedCell,
    refits: Rc<Cell<u32>>,
    answer: Rc<Cell<WindowFit>>,
}

fn sized_with(settings: Settings, font: impl FnOnce(SharedCell) -> Box<dyn ConsoleFont>) -> Sized {
    let cell = Rc::new(Cell::new((7, 16)));
    let refits = Rc::new(Cell::new(0));
    let answer = Rc::new(Cell::new(WindowFit::Changed));
    let display = DisplayDeps {
        display: Box::new(RefitDisplay {
            asked: Rc::clone(&refits),
            answer: Rc::clone(&answer),
        }),
        facts: DisplayFacts {
            owns_window: true,
            kind: TerminalKind::ClassicConsole,
            flag: Some(true),
        },
        font: font(Rc::clone(&cell)),
        ..DisplayDeps::none()
    };
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    Sized {
        h: Harness::with_display(storage, display),
        cell,
        refits,
        answer,
    }
}

fn sized_harness() -> (Harness, SharedCell, Rc<Cell<u32>>) {
    let sized = sized_with(Settings::default(), |cell| Box::new(SizedFont(cell)));
    (sized.h, sized.cell, sized.refits)
}

#[test]
fn a_console_that_does_not_tell_its_cell_size_is_never_fitted() {
    let mut sized = sized_with(Settings::default(), |_| Box::new(UnreadableFont));
    ctrl(&mut sized.h, '=');
    sized.h.send(Input::Tick);
    assert_eq!(sized.refits.get(), 0);
}

#[test]
fn a_window_that_kept_its_grid_is_asked_once_and_not_redrawn() {
    let mut sized = sized_with(Settings::default(), |cell| Box::new(SizedFont(cell)));
    sized.answer.set(WindowFit::Kept);
    ctrl(&mut sized.h, '=');
    sized.h.send(Input::Tick);
    assert_eq!(sized.refits.get(), 1);
    assert!(!sized.h.app.take_redraw_all());
}

#[test]
fn a_minimised_window_is_fitted_after_it_is_restored() {
    let mut sized = sized_with(Settings::default(), |cell| Box::new(SizedFont(cell)));
    sized.answer.set(WindowFit::Later);
    ctrl(&mut sized.h, '=');
    sized.h.send(Input::Tick);
    assert_eq!(sized.refits.get(), 2);
    assert!(!sized.h.app.take_redraw_all());
    sized.answer.set(WindowFit::Changed);
    sized.h.send(Input::Tick);
    assert!(sized.h.app.take_redraw_all());
    sized.h.send(Input::Tick);
    assert_eq!(sized.refits.get(), 3);
}

#[test]
fn a_saved_font_size_is_fitted_at_the_start() {
    let settings = Settings {
        console_font_size: 24,
        ..Settings::default()
    };
    let mut sized = sized_with(settings, |cell| Box::new(SizedFont(cell)));
    assert_eq!(sized.cell.get(), (7, 24));
    assert_eq!(sized.refits.get(), 1);
    sized.h.send(Input::Tick);
    assert_eq!(sized.refits.get(), 1);
}

#[test]
fn a_moving_pointer_and_a_closing_game_do_not_fit_the_window() {
    let (mut h, cell, refits) = sized_harness();
    cell.set((7, 17));
    for kind in [
        MouseEventKind::Moved,
        MouseEventKind::Drag(MouseButton::Left),
    ] {
        h.send(Input::Mouse(MouseEvent {
            kind,
            column: 1,
            row: 1,
            modifiers: KeyModifiers::NONE,
        }));
    }
    assert_eq!(refits.get(), 0);
    h.app.quit = true;
    h.send(Input::Tick);
    assert_eq!(refits.get(), 0);
}

#[test]
fn a_font_key_fits_the_window_once_and_draws_the_screen_whole() {
    let (mut h, _cell, refits) = sized_harness();
    h.send(Input::Tick);
    assert_eq!(refits.get(), 0);
    assert!(!h.app.take_redraw_all());
    ctrl(&mut h, '=');
    assert_eq!(refits.get(), 1);
    assert!(h.app.take_redraw_all());
    h.send(Input::Tick);
    assert_eq!(refits.get(), 1);
    assert!(!h.app.take_redraw_all());
}

#[test]
fn a_zoom_the_console_made_itself_is_noticed_at_the_next_tick() {
    let (mut h, cell, refits) = sized_harness();
    cell.set((7, 17));
    h.send(Input::Tick);
    assert_eq!(refits.get(), 1);
}

#[test]
fn a_font_size_from_the_settings_fits_the_window_too() {
    let (mut h, cell, refits) = sized_harness();
    h.app.apply_settings(Settings {
        console_font_size: 24,
        ..h.app.settings().clone()
    });
    h.send(Input::Tick);
    assert_eq!(cell.get(), (7, 24));
    assert_eq!(refits.get(), 1);
}

#[test]
fn the_card_size_keys_leave_the_window_alone() {
    let (mut h, _cell, refits) = sized_harness();
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::Board);
    for key in [']', '[', '0'] {
        h.type_char(key);
    }
    assert_eq!(refits.get(), 0);
}

struct Leaving(&'static str, Rc<RefCell<Vec<&'static str>>>);

impl Drop for Leaving {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}

impl ConsoleFont for Leaving {
    fn step(&mut self, _step: FontStep) -> bool {
        false
    }
}

impl ConsoleDisplay for Leaving {
    fn set_full_screen(&mut self, _on: bool) -> bool {
        true
    }

    fn set_window_size(&mut self, _columns: u16, _rows: u16) -> bool {
        true
    }
}

#[test]
fn the_old_font_comes_back_before_full_screen_is_left() {
    let order = Rc::new(RefCell::new(Vec::new()));
    let display = DisplayDeps {
        display: Box::new(Leaving("full screen", Rc::clone(&order))),
        font: Box::new(Leaving("font", Rc::clone(&order))),
        ..DisplayDeps::none()
    };
    drop(Harness::with_display(MemoryStorage::new(), display));
    assert_eq!(*order.borrow(), ["font", "full screen"]);
}
