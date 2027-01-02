//! The seasons follow the date: the main menu asks about one that begins or is over, and one that the
//! player set to Automatic goes on and off with a message. This happens only while the menu shows its
//! items, so a day that begins during a game waits for the end of that game.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::App;
use crate::action::Screen;
use crate::clock::{Date, Zone};
use crate::events::{Icon, Notice};
use crate::i18n::t;
use crate::screens::settings::last_day_text;
use crate::settings::seasons::{SEASONS, SeasonDue, SeasonMoment};
use crate::settings::{SeasonWin, Settings};

/// How long the message of an automatic season stays: nobody waits for it, so it needs more time to
/// be noticed than the answer to a key press.
const AUTOMATIC_NOTICE_DURATION: Duration = Duration::from_secs(10);

/// The wall clock of the application, shared with the observer that dates the achievements.
type SharedClock = Rc<RefCell<Box<dyn FnMut() -> i64>>>;

/// Tells the day of the player for the seasons.
pub(super) struct Calendar {
    clock: SharedClock,
    zone: Zone,
    seasons_follow: bool,
}

impl Calendar {
    pub(super) fn new(unix_ms: Box<dyn FnMut() -> i64>, zone: Zone, seasons_follow: bool) -> Self {
        Self {
            clock: Rc::new(RefCell::new(unix_ms)),
            zone,
            seasons_follow,
        }
    }

    /// The same clock for another reader.
    pub(super) fn clock(&self) -> Box<dyn FnMut() -> i64> {
        let clock = Rc::clone(&self.clock);
        Box::new(move || (clock.borrow_mut())())
    }

    /// The time zone of the player's calendar.
    pub(super) fn zone(&self) -> Zone {
        self.zone
    }

    /// The day in the time zone of the player, or `None` when the seasons do not follow the date.
    pub(super) fn today(&self) -> Option<Date> {
        let now = self.seasons_follow.then(|| (self.clock.borrow_mut())())?;
        Some(Date::at(now, self.zone))
    }
}

impl App {
    /// Turns the automatic seasons on or off and hands the menu its question, when the date asks for
    /// it and the menu shows its items.
    pub(super) fn attend_seasons(&mut self) {
        let Some(today) = self.services.today().filter(|_| self.is_calm()) else {
            return;
        };
        let question = self.settings.season_question(SEASONS, today);
        let new_question = question.is_some() && question != self.screens.menu.season_question();
        if new_question || !self.settings.automatic_seasons(SEASONS, today).is_empty() {
            self.take_over_stored_seasons();
        }
        for due in self.settings.automatic_seasons(SEASONS, today) {
            self.switch_automatic_season(due);
        }
        let question = self.settings.season_question(SEASONS, today);
        self.screens.menu.ask_about_season(question);
    }

    /// Whether the main menu shows its items and nothing lies over it.
    fn is_calm(&self) -> bool {
        self.screen == Screen::MainMenu
            && self.screens.menu.shows_items()
            && !self.modal_takes_keys()
            && self.overlays.quit_asked.is_none()
    }

    fn switch_automatic_season(&mut self, due: SeasonDue) {
        self.apply_settings(self.settings.with_season_answer(due, true));
        let key = match due.moment {
            SeasonMoment::Begins => "menu.season.began_notice",
            SeasonMoment::Ends => "menu.season.ended_notice",
        };
        let notice = season_notice(key, due).with_duration(AUTOMATIC_NOTICE_DURATION);
        self.events.push_notice(notice, self.now);
    }

    /// The question about a season that the player sees in the menu now.
    pub(super) fn season_asked(&self) -> Option<SeasonDue> {
        (self.screen == Screen::MainMenu && !self.modal_takes_keys())
            .then(|| self.screens.menu.season_asked(&self.settings))
            .flatten()
    }

    pub(super) fn answer_season(&mut self, due: SeasonDue, agreed: bool) {
        self.apply_settings(self.settings.with_season_answer(due, agreed));
        let key = match (due.moment, agreed) {
            (SeasonMoment::Begins, true) => "menu.season.on_notice",
            (SeasonMoment::Begins, false) => "menu.season.later_notice",
            (SeasonMoment::Ends, true) => "menu.season.off_notice",
            (SeasonMoment::Ends, false) => "menu.season.kept_notice",
        };
        self.events.push_notice(season_notice(key, due), self.now);
    }

    /// Stores for how long a season that the player switched by hand is on or off.
    pub(super) fn note_season_switches(&self, settings: &mut Settings) {
        if let Some(today) = self.services.today() {
            settings.note_season_switches(&self.settings.seasons, SEASONS, today);
        }
    }

    /// Takes over what another open window stored about the seasons, so that this one neither asks a
    /// question that was answered there nor turns a season on that was turned off there. While the
    /// settings cannot be written, what this window knows is newer.
    fn take_over_stored_seasons(&mut self) {
        if self.saves.settings_write_failed() {
            return;
        }
        let stored = self.services.storage.borrow().stored_seasons();
        match stored {
            Ok(Some(seasons)) if seasons != self.settings.seasons => {
                let season_win = if seasons.win_families(SEASONS).is_empty() {
                    SeasonWin::Season
                } else {
                    self.settings.season_win
                };
                self.show_settings(Settings {
                    seasons,
                    season_win,
                    ..self.settings.clone()
                });
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(
                    error = &error as &dyn std::error::Error,
                    "the stored seasons could not be read; using the ones of this window"
                );
            }
        }
    }
}

fn season_notice(key: &'static str, due: SeasonDue) -> Notice {
    Notice::new(Icon::new("", ""), key)
        .with_arg("season", t(due.season.name_key))
        .with_arg("last", last_day_text(due.season))
}
