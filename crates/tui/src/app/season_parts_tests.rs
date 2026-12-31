//! Every part of a season comes with its switch and goes with it.

use ratatui::crossterm::event::KeyCode;

use super::seasons_tests::{player, without_seasons};
use super::*;
use crate::audio::MusicGenre;
use crate::card_style::SeasonPictures;
use crate::celebration::{CelebrationFamilies, CelebrationFamily, CelebrationId};
use crate::glyphs::GlyphMode;
use crate::settings::seasons::{CARNIVAL_PICTURES, SEASONS, Season, WINTER_HOLIDAYS_PICTURES};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::{CardBack, ThemeId};

/// What a player must meet while the season is on, and only then.
struct Parts {
    season: &'static str,
    light: ThemeId,
    dark: ThemeId,
    back: &'static str,
    genre: MusicGenre,
    family: CelebrationFamily,
    wins: [CelebrationId; 4],
    pictures: &'static [&'static str],
}

fn main_menu(settings: Settings) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::new()
    };
    Harness::with(storage, TRUE_COLOR, 100, 30)
}

fn switch(h: &mut Harness, season: &Season, on: bool) {
    let next = h.app.settings().with_season(season, on);
    h.app.apply(Effect::Apply(next));
}

fn drawn_wins(h: &mut Harness, count: usize) -> Vec<CelebrationId> {
    (0..count)
        .map(|_| {
            h.app.apply(Effect::Open(crate::dialog::DialogRequest::Win));
            match h.app.modal() {
                Some(Modal::Win(dialog)) => dialog.celebration,
                other => panic!("expected win modal, got {other:?}"),
            }
        })
        .collect()
}

impl Parts {
    fn season(&self) -> &'static Season {
        let found = SEASONS.iter().find(|season| season.id == self.season);
        found.expect("the season is in the list")
    }

    /// The pictures on the left and on the right of the logo.
    fn strips(&self) -> [String; 2] {
        let (left, right) = self.pictures.split_at(self.pictures.len() / 2);
        let art = SeasonPictures::embedded();
        [left, right].map(|half| art.strip(half, GlyphMode::Unicode, "  "))
    }

    fn assert_hidden(&self, h: &mut Harness) {
        let menu = h.text();
        assert!(self.strips().iter().all(|strip| !menu.contains(strip)));
        assert!(!h.app.settings().audio.genres.contains(self.genre));
        let wins = drawn_wins(h, 40);
        assert!(wins.iter().all(|id| !self.wins.contains(id)), "{wins:?}");
    }

    fn assert_shown(&self, h: &mut Harness) {
        let settings = h.app.settings().clone();
        assert_eq!(settings.theme, self.dark);
        assert_eq!(settings.back_style, self.back);
        assert_eq!(settings.card_back, CardBack::Theme);
        assert!(settings.audio.genres.contains(self.genre));
        assert_eq!(
            settings.win_families(),
            CelebrationFamilies::only(self.family)
        );
        let menu = h.text();
        for strip in self.strips() {
            assert!(menu.contains(&strip), "{menu}");
        }
        let wins = drawn_wins(h, 60);
        assert!(wins.iter().all(|id| self.wins.contains(id)), "{wins:?}");
        for win in self.wins {
            assert!(wins.contains(&win), "missing {win:?} in {wins:?}");
        }
    }

    fn assert_all_come_and_go(&self) {
        let season = self.season();
        assert_eq!(season.pictures, self.pictures);

        let mut never_on = main_menu(player());
        assert_eq!(without_seasons(never_on.app.settings()), player());
        self.assert_hidden(&mut never_on);

        let mut h = main_menu(player());
        switch(&mut h, season, true);
        self.assert_shown(&mut h);

        switch(&mut h, season, false);
        h.press(KeyCode::Esc);
        h.press(KeyCode::Esc);
        h.app.apply(Effect::Goto(crate::action::Screen::MainMenu));
        assert_eq!(without_seasons(h.app.settings()), player());
        self.assert_hidden(&mut h);

        let mut light = main_menu(Settings {
            theme: ThemeId::Light,
            ..player()
        });
        switch(&mut light, season, true);
        assert_eq!(light.app.settings().theme, self.light);
        switch(&mut light, season, false);
        assert_eq!(light.app.settings().theme, ThemeId::Light);
    }
}

#[test]
fn winter_holidays_turns_on_every_part_including_all_four_wins_and_hides_them_when_never_on() {
    Parts {
        season: "winter_holidays",
        light: ThemeId::SnowyHolidays,
        dark: ThemeId::FireworksEve,
        back: "snowman",
        genre: MusicGenre::Holiday,
        family: CelebrationFamily::WinterHolidays,
        wins: [
            CelebrationId::FireworksEve,
            CelebrationId::EveOfYule,
            CelebrationId::SnowmanBow,
            CelebrationId::SkatersPond,
        ],
        pictures: WINTER_HOLIDAYS_PICTURES,
    }
    .assert_all_come_and_go();
}

#[test]
fn carnival_turns_on_every_part_including_all_four_wins_and_hides_them_when_never_on() {
    Parts {
        season: "carnival",
        light: ThemeId::RioByDay,
        dark: ThemeId::VeniceByNight,
        back: "carnival",
        genre: MusicGenre::Carnival,
        family: CelebrationFamily::Carnival,
        wins: [
            CelebrationId::MarigoldAvenue,
            CelebrationId::MakeRoom,
            CelebrationId::PaperLanterns,
            CelebrationId::MasksOff,
        ],
        pictures: CARNIVAL_PICTURES,
    }
    .assert_all_come_and_go();
}
