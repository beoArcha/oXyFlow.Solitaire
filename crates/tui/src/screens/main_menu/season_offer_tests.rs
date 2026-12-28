//! The question about a season under the list: its words in every language, its place beside a
//! saved game, the keys and the mouse.

use std::cell::Cell;
use std::rc::Rc;

use oxysol_core::{DrawCount, Variant};
use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use crate::action::Screen;
use crate::clock::{Date, Zone};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::screens::Effect;
use crate::screens::settings::{changes_text, last_day_text};
use crate::settings::Settings;
use crate::settings::seasons::SEASONS;
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;
use crate::text::width;

fn menu(locale: Locale, on: bool, date: &str) -> Harness {
    set_locale(locale);
    let settings = Settings {
        locale,
        low_vision_offered: true,
        ..Settings::default()
    };
    let storage = MemoryStorage {
        settings: Some(settings.with_season(&SEASONS[0], on)),
        ..MemoryStorage::new()
    };
    let date = Date::parse(date).expect("a day of the calendar");
    Harness::dated(storage, &Rc::new(Cell::new(date.unix_ms())), Zone::Utc)
}

fn beginning(locale: Locale) -> Harness {
    menu(locale, false, "2026-12-07")
}

fn end(locale: Locale) -> Harness {
    menu(locale, true, "2027-01-07")
}

fn with_a_saved_game(mut h: Harness) -> Harness {
    h.app.apply(Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(7),
        undo_allowed: true,
    });
    h.app.apply(Effect::Goto(Screen::MainMenu));
    h.advance(60);
    h
}

fn words(key: &str) -> String {
    let season = &SEASONS[0];
    let name = t(season.name_key);
    tf(key, &[("season", &name), ("last", &last_day_text(season))])
}

/// `text` without the frame of the box and the blanks at which its words wrap.
fn unframed(text: &str) -> String {
    let kept = text.chars().filter(|c| *c != '│' && !c.is_whitespace());
    kept.collect()
}

#[test]
fn both_questions_fit_with_a_saved_game_in_every_language() {
    for locale in Locale::ALL {
        for saved in [false, true] {
            let mut first = beginning(locale);
            let mut last = end(locale);
            if saved {
                first = with_a_saved_game(first);
                last = with_a_saved_game(last);
            }
            let changes = changes_text(&SEASONS[0]);
            let own_look = t("menu.season.own_look").into_owned();
            for (h, prompt, detail, yes, not_now) in [
                (
                    &mut first,
                    "menu.season.begins",
                    changes,
                    "menu.season.turn_on",
                    "menu.low_vision.not_now",
                ),
                (
                    &mut last,
                    "menu.season.ends",
                    own_look,
                    "menu.season.turn_off",
                    "menu.season.keep",
                ),
            ] {
                let text = h.text();
                assert!(text.contains(&words(prompt)), "{locale:?} {prompt}\n{text}");
                assert!(
                    unframed(&text).contains(&unframed(&detail)),
                    "{locale:?}\n{text}"
                );
                assert!(text.contains(&format!("[ {} (y) ]", t(yes))), "{text}");
                assert!(text.contains(&format!("[ {} ]", t(not_now))), "{text}");
                let quit = t("common.menu.quit");
                assert!(text.contains(&*quit), "{locale:?}\n{text}");
                assert_eq!(text.contains(&*t("menu.resume")), saved, "{text}");
                assert_eq!(h.app.menu_index(), Some(0), "{locale:?}");
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn every_message_fits_in_one_row_in_every_language() {
    for locale in Locale::ALL {
        set_locale(locale);
        for key in [
            "menu.season.on_notice",
            "menu.season.later_notice",
            "menu.season.off_notice",
            "menu.season.kept_notice",
            "menu.season.began_notice",
            "menu.season.ended_notice",
        ] {
            let text = words(key);
            assert!(
                !text.contains('{') && width(&text) <= 96,
                "{locale:?} {text}"
            );
        }
        for (mut h, key) in [
            (beginning(locale), "menu.season.on_notice"),
            (end(locale), "menu.season.off_notice"),
        ] {
            h.type_char('y');
            let text = h.text();
            assert!(text.contains(&words(key)), "{locale:?} {key}\n{text}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_focus_starts_on_the_list_and_shows_on_the_buttons_without_colour() {
    let mut h = beginning(Locale::EnUs);
    assert_eq!(h.app.menu_index(), Some(0));
    h.press(KeyCode::Tab);
    let turn_on = format!("► [ {} (y) ]", t("menu.season.turn_on"));
    let (column, row) = h.find(&turn_on).expect("the marker is on the first button");
    let cell = &h.terminal.backend().buffer()[(column + 2, row)];
    assert!(cell.modifier.contains(Modifier::REVERSED));
    h.press(KeyCode::Tab);
    let not_now = format!("► [ {} ]", t("menu.low_vision.not_now"));
    assert!(h.text().contains(&not_now));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none() && h.app.menu_index().is_some());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().seasons, Default::default());
}

#[test]
fn a_click_on_each_button_answers() {
    for (agreed, label) in [
        (true, format!("[ {} (y) ]", t("menu.season.turn_on"))),
        (false, format!("[ {} ]", t("menu.low_vision.not_now"))),
    ] {
        let mut h = beginning(Locale::EnUs);
        let (column, row) = h.find(&label).expect("the button");
        h.click(column + 1, row);
        assert_eq!(h.app.settings().seasons.is_on(&SEASONS[0]), agreed);
        assert!(h.find(&label).is_none());
        let stored = h.storage.borrow().settings.clone();
        assert_eq!(
            stored.map(|s| s.seasons),
            Some(h.app.settings().seasons.clone())
        );
    }
}
