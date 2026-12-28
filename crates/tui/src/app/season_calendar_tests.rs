//! The seasons follow the date in the running application: the question of the menu, the automatic
//! seasons with their messages, the calm moment, a restart and a second window.

use std::cell::Cell;
use std::rc::Rc;

use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::clock::Date;
use crate::i18n::t;
use crate::settings::seasons::{SEASONS, Season, SeasonStart};
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;
use crate::theme::ThemeId;
use oxysol_core::{DrawCount, Variant};

const WINTER: &Season = &SEASONS[0];

fn player() -> Settings {
    Settings {
        theme: ThemeId::Dracula,
        low_vision_offered: true,
        ..Settings::default()
    }
}

fn automatic() -> Settings {
    player().with_season_start(SEASONS, SeasonStart::Automatic)
}

fn midnight(date: &str) -> i64 {
    Date::parse(date).expect("a day of the calendar").unix_ms()
}

struct Player {
    h: Harness,
    wall: Rc<Cell<i64>>,
}

impl Player {
    fn start_in(settings: Settings, date: &str, zone: Zone) -> Self {
        let wall = Rc::new(Cell::new(midnight(date)));
        let storage = MemoryStorage {
            settings: Some(settings),
            ..MemoryStorage::new()
        };
        let h = Harness::dated(storage, &wall, zone);
        Self { h, wall }
    }

    fn start(settings: Settings, date: &str) -> Self {
        Self::start_in(settings, date, Zone::Utc)
    }

    fn restart(&self, date: &str) -> Self {
        Self::start(self.stored(), date)
    }

    fn date(&mut self, date: &str) {
        self.wall.set(midnight(date));
        self.h.send(Input::Tick);
    }

    fn stored(&self) -> Settings {
        let storage = self.h.storage.borrow();
        storage.settings.clone().expect("the settings are stored")
    }

    fn offers(&mut self, button: &str) -> bool {
        self.h.text().contains(&format!("[ {} (y) ]", t(button)))
    }

    fn is_on(&self) -> bool {
        self.h.app.settings().seasons.is_on(WINTER)
    }

    fn notice(&self) -> Option<&'static str> {
        self.h.app.active_notice().map(|notice| notice.key)
    }

    fn deal(&mut self) {
        self.h.app.apply(Effect::Start {
            variant: Variant::Klondike(DrawCount::One),
            seed: Some(7),
            undo_allowed: true,
        });
    }
}

pub(super) fn in_season() -> Harness {
    Player::start(player(), "2026-12-07").h
}

#[test]
fn one_key_turns_the_offered_season_on_and_later_off() {
    let mut p = Player::start(player(), "2026-12-06");
    assert!(!p.offers("menu.season.turn_on"));
    p.date("2026-12-07");
    assert!(p.offers("menu.season.turn_on"));
    assert!(!p.is_on(), "nothing changes without an answer");
    p.h.type_char('y');
    assert!(p.is_on());
    assert_eq!(p.h.app.theme().id(), ThemeId::FireworksEve);
    assert_eq!(p.notice(), Some("menu.season.on_notice"));
    assert!(!p.offers("menu.season.turn_on"));

    let mut p = p.restart("2027-01-06");
    assert!(p.is_on() && !p.offers("menu.season.turn_off"));
    p.date("2027-01-07");
    assert!(p.offers("menu.season.turn_off"));
    let mut p = p.restart("2027-01-09");
    assert!(p.offers("menu.season.turn_off"), "asked at each start");
    p.h.type_char('y');
    assert_eq!(p.h.app.theme().id(), ThemeId::Dracula);
    assert_eq!(p.notice(), Some("menu.season.off_notice"));
    assert!(!p.restart("2027-01-10").offers("menu.season.turn_off"));
}

#[test]
fn not_now_and_keep_hold_after_a_restart() {
    let mut p = Player::start(player(), "2026-12-07");
    let mut unanswered = p.restart("2026-12-08");
    assert!(unanswered.offers("menu.season.turn_on"));
    p.h.press(KeyCode::Tab);
    p.h.press(KeyCode::Tab);
    p.h.press(KeyCode::Enter);
    assert_eq!(p.notice(), Some("menu.season.later_notice"));
    assert!(!p.restart("2026-12-08").offers("menu.season.turn_on"));
    assert!(p.restart("2027-12-07").offers("menu.season.turn_on"));

    p.h.app
        .apply(Effect::Apply(p.h.app.settings().with_season(WINTER, true)));
    let mut p = p.restart("2027-01-07");
    p.h.press(KeyCode::Right);
    p.h.press(KeyCode::Right);
    p.h.press(KeyCode::Enter);
    assert!(p.is_on());
    assert_eq!(p.notice(), Some("menu.season.kept_notice"));
    assert!(!p.restart("2027-02-01").offers("menu.season.turn_off"));
    assert!(p.restart("2028-01-07").offers("menu.season.turn_off"));
}

#[test]
fn an_automatic_season_goes_on_and_off_with_a_message() {
    let mut p = Player::start(automatic(), "2026-12-06");
    assert!(!p.is_on() && p.notice().is_none());
    p.date("2026-12-07");
    assert!(p.is_on() && p.stored().seasons.is_on(WINTER));
    assert_eq!(p.notice(), Some("menu.season.began_notice"));
    let mut p = p.restart("2027-01-06");
    assert!(p.is_on() && p.notice().is_none());
    p.date("2027-01-07");
    assert!(!p.is_on() && !p.stored().seasons.is_on(WINTER));
    assert_eq!(p.h.app.theme().id(), ThemeId::Dracula);
    assert_eq!(p.notice(), Some("menu.season.ended_notice"));
}

#[test]
fn automatic_starts_late_when_the_game_was_closed_and_never_overrules_the_player() {
    let mut p = Player::start(automatic(), "2027-01-02");
    assert!(p.is_on());
    assert_eq!(p.notice(), Some("menu.season.began_notice"));
    let off = p.h.app.settings().with_season(WINTER, false);
    p.h.app.apply(Effect::Apply(off));
    p.date("2027-01-03");
    assert!(!p.is_on());
    assert!(!p.restart("2027-01-04").is_on());
    assert!(p.restart("2027-12-07").is_on());
}

#[test]
fn a_day_that_begins_during_a_game_waits_for_the_menu() {
    for settings in [player(), automatic()] {
        let mut p = Player::start(settings.clone(), "2026-12-06");
        p.deal();
        p.date("2026-12-07");
        assert!(!p.is_on() && p.notice() != Some("menu.season.began_notice"));
        p.h.app.apply(Effect::Goto(Screen::MainMenu));
        p.h.send(Input::Tick);
        assert_eq!(p.is_on(), settings == automatic());
        assert_eq!(p.offers("menu.season.turn_on"), settings == player());
    }
}

#[test]
fn the_day_is_the_one_of_the_time_zone_of_the_player() {
    let hour = 60;
    let east = Zone::Local { minutes: 9 * hour };
    let west = Zone::Local { minutes: -9 * hour };
    for (zone, offered) in [(east, true), (Zone::Utc, false), (west, false)] {
        let mut p = Player::start_in(player(), "2026-12-06", zone);
        p.wall.set(midnight("2026-12-07") - 1);
        p.h.send(Input::Tick);
        assert_eq!(p.offers("menu.season.turn_on"), offered, "{zone:?}");
    }
    let mut p = Player::start_in(player(), "2026-12-07", west);
    assert!(!p.offers("menu.season.turn_on"));
}

#[test]
fn a_clock_that_goes_back_changes_nothing() {
    let mut p = Player::start(automatic(), "2026-12-07");
    p.h.advance(60);
    let settings = p.h.app.settings().clone();
    for date in ["2026-12-06", "2026-12-07", "2000-01-01", "2026-12-08"] {
        p.date(date);
        assert_eq!(p.h.app.settings(), &settings, "{date}");
        assert_eq!(p.notice(), None, "{date}");
    }
}

#[test]
fn an_answer_in_another_window_is_taken_over() {
    let mut p = Player::start(automatic(), "2026-12-06");
    let other = Player::start(automatic(), "2026-12-07");
    let mut other_settings = other.h.app.settings().with_season(WINTER, false);
    other_settings.note_season_switches(
        &other.h.app.settings().seasons,
        SEASONS,
        Date::at(midnight("2026-12-07"), Zone::Utc),
    );
    p.h.storage.borrow_mut().settings = Some(Settings {
        seasons: other_settings.seasons,
        ..p.stored()
    });
    p.date("2026-12-07");
    assert!(!p.is_on(), "the other window turned it off by hand");

    let mut p = Player::start(player(), "2026-12-06");
    let mut other = Player::start(player(), "2026-12-07");
    other.h.type_char('y');
    p.h.storage.borrow_mut().settings = Some(other.stored());
    p.date("2026-12-07");
    assert!(p.is_on() && !p.offers("menu.season.turn_on"));
}

#[test]
fn the_low_vision_offer_comes_before_the_season() {
    let mut p = Player::start(
        Settings {
            low_vision_offered: false,
            ..player()
        },
        "2026-12-07",
    );
    assert!(p.h.text().contains(&*t("menu.low_vision.prompt")));
    p.h.type_char('y');
    assert!(
        !p.is_on(),
        "the key answers only the question that is shown"
    );
    p.h.press(KeyCode::Tab);
    p.h.press(KeyCode::Tab);
    p.h.press(KeyCode::Enter);
    assert!(p.offers("menu.season.turn_on"));
}

#[test]
fn the_season_key_answers_nothing_that_is_out_of_sight() {
    let mut p = Player::start(player(), "2026-12-07");
    p.h.type_char('?');
    p.h.type_char('y');
    assert!(!p.is_on());
    p.h.press(KeyCode::Esc);
    p.h.press(KeyCode::Down);
    p.h.press(KeyCode::Enter);
    p.h.type_char('y');
    assert!(!p.is_on());
    p.h.app.apply(Effect::Goto(Screen::Settings));
    p.h.type_char('y');
    assert!(!p.is_on());
}
