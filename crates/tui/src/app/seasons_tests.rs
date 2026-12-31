//! A season in the running application: what is shown, what is stored, and what a restart, a reset
//! and a season that goes off give back.

use super::*;
use crate::audio::{MusicGenre, MusicGenres};
use crate::celebration::{CelebrationFamilies, CelebrationFamily};
use crate::settings::seasons::{SEASONS, Season, Seasons};
use crate::storage::memory::MemoryStorage;
use crate::test_support::Harness;
use crate::theme::{CardBack, ThemeId};

const WINTER: &Season = &SEASONS[0];

pub(super) fn player() -> Settings {
    Settings {
        theme: ThemeId::Dracula,
        back_style: "ornament".to_owned(),
        card_back: CardBack::Monokai,
        celebrations: CelebrationFamilies::only(CelebrationFamily::Trumpets),
        low_vision_offered: true,
        ..Settings::default()
    }
}

fn start(settings: Settings) -> Harness {
    Harness::with(
        MemoryStorage {
            settings: Some(settings),
            ..MemoryStorage::new()
        },
        crate::test_support::TRUE_COLOR,
        120,
        40,
    )
}

fn switch(h: &mut Harness, on: bool) {
    let next = h.app.settings().with_season(WINTER, on);
    h.app.apply(Effect::Apply(next));
}

fn stored(h: &Harness) -> Settings {
    let storage = h.storage.borrow();
    storage.settings.clone().expect("the settings are stored")
}

pub(super) fn without_seasons(settings: &Settings) -> Settings {
    Settings {
        seasons: Seasons::default(),
        ..settings.clone()
    }
}

#[test]
fn on_a_restart_and_off_give_back_every_value() {
    let mut h = start(player());
    switch(&mut h, true);
    assert_eq!(h.app.settings().theme, ThemeId::FireworksEve);
    assert_eq!(h.app.theme().id(), ThemeId::FireworksEve);
    assert_eq!(without_seasons(&stored(&h)), player());

    let mut h = start(stored(&h));
    assert_eq!(h.app.theme().id(), ThemeId::FireworksEve);
    assert_eq!(h.app.settings().back_style, "snowman");
    let genres = h.app.settings().audio.genres;
    assert!(genres.contains(MusicGenre::Holiday) && !genres.contains(MusicGenre::Jazz));

    switch(&mut h, false);
    assert_eq!(h.app.theme().id(), ThemeId::Dracula);
    assert_eq!(without_seasons(h.app.settings()), player());
    assert_eq!(&stored(&h), h.app.settings());
}

#[test]
fn a_change_of_another_setting_stores_no_value_of_the_season() {
    let mut h = start(player());
    switch(&mut h, true);
    let next = Settings {
        guide_panel: false,
        ..h.app.settings().clone()
    };
    h.app.apply(Effect::Apply(next));
    let expected = Settings {
        guide_panel: false,
        ..player()
    };
    assert_eq!(without_seasons(&stored(&h)), expected);
    assert_eq!(h.app.settings().theme, ThemeId::FireworksEve);
}

#[test]
fn a_reset_turns_the_season_off_and_leaves_nothing_of_it_or_of_the_older_look() {
    let mut h = start(player());
    switch(&mut h, true);
    h.app.apply(Effect::ResetSettings);
    let first = Settings {
        low_vision_offered: true,
        ..Settings::for_caps(&h.caps)
    };
    assert_eq!(without_seasons(h.app.settings()), first);
    assert_eq!(h.app.settings().audio.genres, MusicGenres::CLASSIC);
    assert!(!h.app.settings().seasons.is_on(WINTER));

    let h = start(stored(&h));
    assert_eq!(without_seasons(h.app.settings()), first);
}
