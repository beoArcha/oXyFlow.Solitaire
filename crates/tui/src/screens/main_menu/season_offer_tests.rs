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
use crate::widgets::controls::keys::labelled;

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
                assert!(
                    text.contains(&format!("[ {} ]", labelled("y", &t(yes)))),
                    "{text}"
                );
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
    let turn_on = format!("► y: {} ◄", t("menu.season.turn_on"));
    let (column, row) = h.find(&turn_on).expect("the marker is on the first button");
    let cell = &h.terminal.backend().buffer()[(column + 2, row)];
    assert!(cell.modifier.contains(Modifier::REVERSED));
    h.press(KeyCode::Tab);
    let not_now = format!("► {} ◄", t("menu.low_vision.not_now"));
    assert!(h.text().contains(&not_now));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none() && h.app.menu_index().is_some());
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().seasons, Default::default());
}

#[test]
fn a_click_on_each_button_answers() {
    for (agreed, label) in [
        (true, format!("[ y: {} ]", t("menu.season.turn_on"))),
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

#[test]
fn the_question_border_draws_the_season_pictures_when_it_begins_and_when_it_ends() {
    use crate::card_style::SeasonPictures;
    use crate::glyphs::GlyphMode;

    let pictures = SeasonPictures::embedded();
    for mode in [GlyphMode::Font, GlyphMode::Unicode, GlyphMode::Ascii] {
        let strip = pictures.strip(SEASONS[0].pictures, mode, "  ");
        for (on, date) in [(false, "2026-12-07"), (true, "2027-01-07")] {
            let settings = Settings {
                glyph_mode: mode,
                font_confirmed: mode == GlyphMode::Font,
                low_vision_offered: true,
                ..Settings::default()
            };
            let storage = MemoryStorage {
                settings: Some(settings.with_season(&SEASONS[0], on)),
                ..MemoryStorage::new()
            };
            let day = Date::parse(date).expect("date");
            let mut dated = Harness::dated(storage, &Rc::new(Cell::new(day.unix_ms())), Zone::Utc);
            let text = dated.text();
            assert!(
                text.contains(&strip),
                "{mode:?} on={on}: missing {strip:?} in\n{text}"
            );
        }
    }
}

#[test]
fn the_logo_flanks_show_only_while_a_season_is_on_and_follow_the_last_season_turned_on() {
    use super::season_art::logo_flanks;
    use crate::card_style::SeasonPictures;
    use crate::glyphs::GlyphMode;
    use crate::settings::seasons::{Day, Season, SeasonScope};
    use crate::test_support::{PLAIN, TRUE_COLOR};

    let pictures = SeasonPictures::embedded();
    for (mode, caps) in [
        (GlyphMode::Font, TRUE_COLOR),
        (GlyphMode::Unicode, TRUE_COLOR),
        (GlyphMode::Ascii, PLAIN),
    ] {
        let (left, right) = (
            pictures.strip(&SEASONS[0].pictures[..3], mode, "  "),
            pictures.strip(&SEASONS[0].pictures[3..], mode, "  "),
        );
        let base = Settings {
            glyph_mode: mode,
            font_confirmed: mode == GlyphMode::Font,
            low_vision_offered: true,
            ..Settings::for_caps(&caps)
        };
        let mut off = Harness::with(
            MemoryStorage {
                settings: Some(base.clone()),
                ..MemoryStorage::new()
            },
            caps,
            100,
            30,
        );
        let off_text = off.text();
        assert!(!off_text.contains(&left), "{mode:?}: off drew left flank");
        assert!(!off_text.contains(&right), "{mode:?}: off drew right flank");

        let mut on = Harness::with(
            MemoryStorage {
                settings: Some(base.with_season(&SEASONS[0], true)),
                ..MemoryStorage::new()
            },
            caps,
            100,
            30,
        );
        let on_text = on.text();
        assert!(
            on_text.contains(&left),
            "{mode:?}: on missed left flank\n{on_text}"
        );
        assert!(
            on_text.contains(&right),
            "{mode:?}: on missed right flank\n{on_text}"
        );
    }

    const OTHER: Season = Season {
        id: "spooky_season",
        name_key: "settings.season.winter_holidays",
        first: Day { month: 10, day: 20 },
        last: Day { month: 10, day: 31 },
        scope: SeasonScope::International,
        pictures: &[
            "seasons/spooky-season/pumpkin",
            "seasons/spooky-season/ghost",
            "seasons/spooky-season/bat",
            "seasons/spooky-season/spider-web",
        ],
        changes: &[],
    };
    let two = [SEASONS[0], OTHER];
    let first_then_second = Settings::default()
        .with_season(&two[0], true)
        .with_season(&two[1], true);
    let second_then_first = Settings::default()
        .with_season(&two[1], true)
        .with_season(&two[0], true);
    let expected_other = (
        pictures.strip(&OTHER.pictures[..2], GlyphMode::Unicode, "  "),
        pictures.strip(&OTHER.pictures[2..], GlyphMode::Unicode, "  "),
    );
    let expected_winter = (
        pictures.strip(&SEASONS[0].pictures[..3], GlyphMode::Unicode, "  "),
        pictures.strip(&SEASONS[0].pictures[3..], GlyphMode::Unicode, "  "),
    );
    assert_eq!(
        logo_flanks(&first_then_second.seasons, &two, GlyphMode::Unicode),
        Some(expected_other)
    );
    assert_eq!(
        logo_flanks(&second_then_first.seasons, &two, GlyphMode::Unicode),
        Some(expected_winter)
    );
}
