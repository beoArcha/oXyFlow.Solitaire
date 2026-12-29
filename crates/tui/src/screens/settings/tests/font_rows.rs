//! The font face and font size rows (P3-29): what they ask of the classic console, how they share
//! the face with the oXySol font, and what they show in every other terminal.

use std::cell::RefCell;
use std::rc::Rc;

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, FontField};
use super::super::tabs::Tab;
use super::{focus_in_tab, goto_settings, line_of};
use crate::app::{
    CardFontState, ConsoleFont, DisplayDeps, DisplayFacts, FontStep, NullConsoleDisplay,
};
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{CONSOLE_FONT_SIZES, ConsoleFace, Settings, TerminalKind};
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;

#[derive(Default)]
struct Calls {
    faces: Vec<Option<String>>,
    sizes: Vec<Option<u16>>,
    /// Replaces the screen the console was built with: its cells at a font of 16 pixels.
    screen: Option<(u16, u16)>,
}

struct Fake {
    calls: Rc<RefCell<Calls>>,
    face_answer: CardFontState,
    card_answer: CardFontState,
    largest_at_16: Option<(u16, u16)>,
}

impl ConsoleFont for Fake {
    fn step(&mut self, _step: FontStep) -> bool {
        false
    }

    fn use_card_font(&mut self, on: bool) -> CardFontState {
        if on {
            self.card_answer
        } else {
            CardFontState::Off
        }
    }

    fn use_face(&mut self, face: Option<&str>) -> CardFontState {
        self.calls.borrow_mut().faces.push(face.map(str::to_owned));
        if face.is_some() {
            self.face_answer
        } else {
            CardFontState::Off
        }
    }

    fn use_size(&mut self, height: Option<u16>) -> bool {
        self.calls.borrow_mut().sizes.push(height);
        true
    }

    fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> {
        let largest = self.calls.borrow().screen.or(self.largest_at_16)?;
        let scaled = |cells: u16| {
            u16::try_from(u32::from(cells) * 16 / u32::from(height)).unwrap_or(u16::MAX)
        };
        Some((scaled(largest.0), scaled(largest.1)))
    }
}

type Shared = Rc<RefCell<Calls>>;

fn harness(
    kind: TerminalKind,
    (face_answer, card_answer): (CardFontState, CardFontState),
    stored: Option<Settings>,
) -> (Harness, Shared) {
    harness_on_screen(kind, (face_answer, card_answer), stored, None)
}

fn harness_on_screen(
    kind: TerminalKind,
    (face_answer, card_answer): (CardFontState, CardFontState),
    stored: Option<Settings>,
    largest_at_16: Option<(u16, u16)>,
) -> (Harness, Shared) {
    let calls = Shared::default();
    let display = DisplayDeps {
        priority: crate::app::PriorityDeps::none(),
        display: Box::new(NullConsoleDisplay),
        facts: DisplayFacts {
            owns_window: false,
            kind,
            flag: None,
        },
        font: Box::new(Fake {
            calls: Rc::clone(&calls),
            face_answer,
            card_answer,
            largest_at_16,
        }),
    };
    let storage = MemoryStorage {
        settings: stored,
        ..MemoryStorage::new()
    };
    (Harness::with_display(storage, display), calls)
}

fn classic() -> (Harness, Shared) {
    harness(
        TerminalKind::ClassicConsole,
        (CardFontState::Active, CardFontState::Active),
        None,
    )
}

fn open(mut h: Harness) -> Harness {
    goto_settings(&mut h);
    h
}

fn focus(h: &mut Harness, field: Field) {
    focus_in_tab(h, Tab::Display, field);
}

fn row_text(h: &mut Harness, field: Field) -> String {
    line_of(h, &format!("{} .", t(field.label_key())))
}

#[test]
fn a_face_is_asked_of_the_console_at_once_and_shown() {
    let (h, calls) = classic();
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Face));
    assert!(row_text(&mut h, Field::Font(FontField::Face)).contains("Console default"));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().console_face, ConsoleFace::Consolas);
    assert_eq!(
        calls.borrow().faces.last(),
        Some(&Some("Consolas".to_owned()))
    );
    assert!(row_text(&mut h, Field::Font(FontField::Face)).contains("Consolas"));
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.console_face),
        Some(ConsoleFace::Consolas)
    );
}

#[test]
fn a_size_is_asked_of_the_console_at_once_and_shown() {
    let (h, calls) = classic();
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Size));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().console_font_size, 12);
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(12)));
    assert!(row_text(&mut h, Field::Font(FontField::Size)).contains("12 px"));
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.console_font_size),
        Some(12)
    );
}

#[test]
fn keeping_saves_the_face_and_the_size() {
    let (h, _) = classic();
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Face));
    h.press(KeyCode::Right);
    h.press(KeyCode::Down);
    h.press(KeyCode::Right);
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    let saved = h.storage.borrow().settings.clone();
    assert!(
        saved.is_some_and(|s| s.console_face == ConsoleFace::Consolas && s.console_font_size == 12)
    );
}

#[test]
fn resetting_gives_the_console_its_face_and_size_back() {
    let (h, calls) = classic();
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Face));
    h.press(KeyCode::Right);
    h.press(KeyCode::Down);
    h.press(KeyCode::Right);
    h.press(KeyCode::Backspace);
    h.press(KeyCode::Up);
    h.press(KeyCode::Backspace);
    assert_eq!(h.app.settings().console_face, ConsoleFace::Default);
    assert_eq!(h.app.settings().console_font_size, 0);
    assert_eq!(calls.borrow().faces.last(), Some(&None));
    assert_eq!(calls.borrow().sizes.last(), Some(&None));
    let saved = h.storage.borrow().settings.clone();
    assert!(
        saved.is_some_and(|s| s.console_face == ConsoleFace::Default && s.console_font_size == 0)
    );
}

#[test]
fn a_face_the_machine_does_not_have_says_not_installed() {
    let (h, _) = harness(
        TerminalKind::ClassicConsole,
        (CardFontState::NotRegistered, CardFontState::Active),
        None,
    );
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Face));
    h.press(KeyCode::Right);
    let text = row_text(&mut h, Field::Font(FontField::Face));
    assert!(text.contains("(not installed)"), "{text}");
    assert!(h.text().contains(&*t("settings.desc.font_face_missing")));
}

#[test]
fn the_oxysol_font_holds_the_face_and_the_row_says_so() {
    let (h, calls) = classic();
    let mut h = open(h);
    focus(&mut h, Field::ConsoleFont);
    h.press(KeyCode::Right);
    assert!(h.app.settings().console_font);
    h.press(KeyCode::Down);
    let text = row_text(&mut h, Field::Font(FontField::Face));
    assert!(text.contains("oXySol font"), "{text}");
    assert!(h.text().contains(&*t("settings.desc.font_face_card")));
    let asked = calls.borrow().faces.len();
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().console_face, ConsoleFace::Default);
    assert_eq!(calls.borrow().faces.len(), asked);
}

#[test]
fn turning_the_oxysol_font_off_brings_the_chosen_face_back() {
    let (h, calls) = classic();
    let mut h = open(h);
    focus(&mut h, Field::ConsoleFont);
    h.press(KeyCode::Down);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().console_face, ConsoleFace::Consolas);
    h.press(KeyCode::Up);
    h.press(KeyCode::Right);
    h.press(KeyCode::Right);
    assert!(!h.app.settings().console_font);
    assert_eq!(
        calls.borrow().faces.last(),
        Some(&Some("Consolas".to_owned()))
    );
}

#[test]
fn a_saved_face_and_size_reach_the_console_at_start() {
    let stored = Settings {
        console_face: ConsoleFace::LucidaConsole,
        console_font_size: 20,
        ..Settings::default()
    };
    let (_h, calls) = harness(
        TerminalKind::ClassicConsole,
        (CardFontState::Active, CardFontState::Active),
        Some(stored),
    );
    assert_eq!(
        calls.borrow().faces.last(),
        Some(&Some("Lucida Console".to_owned()))
    );
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(20)));
}

#[test]
fn other_terminals_say_their_font_is_theirs_and_show_the_zoom_keys_on_the_size_row() {
    let kinds = [
        TerminalKind::WindowsTerminal,
        TerminalKind::Linux,
        TerminalKind::MacOs,
    ];
    for kind in kinds {
        let keys = kind
            .font_keys_key()
            .expect("a terminal that draws its font has zoom keys");
        for font in FontField::ALL {
            let field = Field::Font(font);
            let (h, calls) = harness(
                kind,
                (CardFontState::Unavailable, CardFontState::Unavailable),
                None,
            );
            let mut h = open(h);
            focus(&mut h, field);
            let text = row_text(&mut h, field);
            let expected = match field {
                Field::Font(FontField::Face) => t("settings.value.terminal_font"),
                _ => t(keys),
            };
            assert!(text.contains(&*expected), "{kind:?} {field:?}: {text}");
            assert_eq!(
                text.contains(&*t(keys)),
                field == Field::Font(FontField::Size),
                "{kind:?} {field:?}: {text}"
            );
            let screen = h.text();
            assert!(
                screen.contains("its own font"),
                "{kind:?} {field:?}:\n{screen}"
            );
            let before = h.app.settings().clone();
            h.press(KeyCode::Right);
            h.press(KeyCode::Enter);
            assert_eq!(h.app.settings(), &before, "{kind:?} {field:?}");
            assert!(calls.borrow().faces.is_empty() && calls.borrow().sizes.is_empty());
        }
    }
}

#[test]
fn windows_terminal_names_the_profile_and_other_terminals_do_not() {
    let (h, _) = harness(
        TerminalKind::WindowsTerminal,
        (CardFontState::Unavailable, CardFontState::Unavailable),
        None,
    );
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Face));
    assert!(h.text().contains("profile"));
    let (h, _) = harness(
        TerminalKind::Linux,
        (CardFontState::Unavailable, CardFontState::Unavailable),
        None,
    );
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Face));
    assert!(!h.text().contains("profile"));
}

fn on_screen(largest_at_16: Option<(u16, u16)>, stored: Option<Settings>) -> (Harness, Shared) {
    harness_on_screen(
        TerminalKind::ClassicConsole,
        (CardFontState::Active, CardFontState::Active),
        stored,
        largest_at_16,
    )
}

#[test]
fn a_size_picked_on_a_small_screen_becomes_the_largest_that_fits() {
    let (h, calls) = on_screen(Some((120, 36)), None);
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Size));
    for _ in 0..7 {
        h.press(KeyCode::Right);
    }
    assert_eq!(h.app.settings().console_font_size, 18);
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(18)));
    assert!(row_text(&mut h, Field::Font(FontField::Size)).contains("18 px"));
    assert!(
        h.text().contains(&*t("settings.desc.font_size_fitted")),
        "{}",
        h.text()
    );
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.console_font_size),
        Some(18)
    );
}

#[test]
fn a_saved_size_on_a_small_screen_is_fitted_at_start() {
    let stored = Settings {
        console_font_size: 32,
        ..Settings::default()
    };
    let (h, calls) = on_screen(Some((120, 36)), Some(stored));
    assert_eq!(h.app.settings().console_font_size, 18);
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(18)));
    assert!(!calls.borrow().sizes.contains(&Some(32)));
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Size));
    assert!(
        h.text().contains(&*t("settings.desc.font_size_fitted")),
        "{}",
        h.text()
    );
}

#[test]
fn an_applied_size_that_turns_out_too_large_is_fitted_and_told() {
    let stored = Settings {
        console_font_size: 32,
        ..Settings::default()
    };
    let (h, calls) = on_screen(Some((320, 120)), Some(stored));
    let mut h = open(h);
    calls.borrow_mut().screen = Some((120, 36));
    focus(&mut h, Field::Font(FontField::Face));
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().console_font_size, 18);
    focus(&mut h, Field::Font(FontField::Size));
    assert!(
        h.text().contains(&*t("settings.desc.font_size_fitted")),
        "{}",
        h.text()
    );
}

#[test]
fn a_large_screen_keeps_the_saved_and_picked_size() {
    for size in CONSOLE_FONT_SIZES.iter().copied().filter(|size| *size > 0) {
        let stored = Settings {
            console_font_size: size,
            ..Settings::default()
        };
        let (h, calls) = on_screen(Some((320, 120)), Some(stored));
        assert_eq!(h.app.settings().console_font_size, size, "{size}");
        assert_eq!(calls.borrow().sizes.last(), Some(&Some(u16::from(size))));
    }
    let (h, calls) = on_screen(Some((320, 120)), None);
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Size));
    for _ in 0..8 {
        h.press(KeyCode::Right);
    }
    assert_eq!(h.app.settings().console_font_size, 32);
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(32)));
}

#[test]
fn an_unknown_screen_size_changes_nothing_at_start_or_when_picked() {
    let stored = Settings {
        console_font_size: 32,
        ..Settings::default()
    };
    let (h, calls) = on_screen(None, Some(stored));
    assert_eq!(h.app.settings().console_font_size, 32);
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(32)));
    let (h, _) = on_screen(None, None);
    let mut h = open(h);
    focus(&mut h, Field::Font(FontField::Size));
    for _ in 0..8 {
        h.press(KeyCode::Right);
    }
    assert_eq!(h.app.settings().console_font_size, 32);
}

#[test]
fn when_nothing_fits_the_smallest_size_is_taken() {
    let stored = Settings {
        console_font_size: 32,
        ..Settings::default()
    };
    let (h, calls) = on_screen(Some((60, 20)), Some(stored));
    assert_eq!(h.app.settings().console_font_size, 12);
    assert_eq!(calls.borrow().sizes.last(), Some(&Some(12)));
}

#[test]
fn the_rows_and_their_texts_exist_in_every_offered_language() {
    for locale in Locale::offered() {
        set_locale(locale);
        for font in FontField::ALL {
            let field = Field::Font(font);
            for key in [field.label_key(), field.description_key()] {
                assert_ne!(t(key), key, "{locale:?} {key}");
            }
        }
        for key in [
            "settings.value.console_default",
            "settings.value.pixels",
            "settings.value.oxysol_font_in_use",
            "settings.value.terminal_font",
            "settings.desc.font_face_card",
            "settings.desc.font_size_fitted",
            "settings.desc.font_face_missing",
            "settings.desc.font_face_refused",
            "settings.desc.font_terminal_wt",
            "settings.desc.font_terminal_other",
        ] {
            assert_ne!(t(key), key, "{locale:?} {key}");
        }
    }
    set_locale(Locale::EnUs);
}
