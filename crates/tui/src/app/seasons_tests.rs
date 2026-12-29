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

fn player() -> Settings {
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

fn without_seasons(settings: &Settings) -> Settings {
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

#[test]
fn winter_holidays_turns_on_every_part_including_all_four_wins_and_hides_them_when_never_on() {
    use crate::card_style::SeasonPictures;
    use crate::celebration::CelebrationId;
    use crate::glyphs::GlyphMode;
    use crate::settings::seasons::WINTER_HOLIDAYS_PICTURES;
    use crate::test_support::TRUE_COLOR;

    const WINTER_WINS: [CelebrationId; 4] = [
        CelebrationId::FireworksEve,
        CelebrationId::EveOfYule,
        CelebrationId::SnowmanBow,
        CelebrationId::SkatersPond,
    ];
    let pictures = SeasonPictures::embedded();
    let left_strip = pictures.strip(&WINTER_HOLIDAYS_PICTURES[..3], GlyphMode::Unicode, "  ");
    let right_strip = pictures.strip(&WINTER_HOLIDAYS_PICTURES[3..], GlyphMode::Unicode, "  ");
    let draw_wins = |h: &mut Harness, count: usize| -> Vec<CelebrationId> {
        (0..count)
            .map(|_| {
                h.app.apply(Effect::Open(crate::dialog::DialogRequest::Win));
                match h.app.modal() {
                    Some(Modal::Win(dialog)) => dialog.celebration,
                    other => panic!("expected win modal, got {other:?}"),
                }
            })
            .collect()
    };

    let mut never_on = Harness::with(
        MemoryStorage {
            settings: Some(player()),
            ..MemoryStorage::new()
        },
        TRUE_COLOR,
        100,
        30,
    );
    assert_eq!(never_on.app.settings().theme, ThemeId::Dracula);
    assert_eq!(never_on.app.settings().back_style, "ornament");
    assert!(
        !never_on
            .app
            .settings()
            .audio
            .genres
            .contains(MusicGenre::Holiday)
    );
    let off_menu = never_on.text();
    assert!(!off_menu.contains(&left_strip));
    assert!(!off_menu.contains(&right_strip));
    let off_wins = draw_wins(&mut never_on, 40);
    assert!(off_wins.iter().all(|id| !WINTER_WINS.contains(id)));

    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(player()),
            ..MemoryStorage::new()
        },
        TRUE_COLOR,
        100,
        30,
    );
    switch(&mut h, true);
    assert_eq!(h.app.settings().theme, ThemeId::FireworksEve);
    assert_eq!(h.app.settings().back_style, "snowman");
    assert_eq!(h.app.settings().card_back, CardBack::Theme);
    assert!(h.app.settings().audio.genres.contains(MusicGenre::Holiday));
    assert_eq!(
        h.app.settings().win_families(),
        CelebrationFamilies::only(CelebrationFamily::WinterHolidays)
    );
    let on_menu = h.text();
    assert!(on_menu.contains(&left_strip), "{on_menu}");
    assert!(on_menu.contains(&right_strip), "{on_menu}");
    let on_wins = draw_wins(&mut h, 60);
    assert!(on_wins.iter().all(|id| WINTER_WINS.contains(id)));
    for win in WINTER_WINS {
        assert!(on_wins.contains(&win), "missing {win:?} in {on_wins:?}");
    }

    switch(&mut h, false);
    h.press(ratatui::crossterm::event::KeyCode::Esc);
    h.press(ratatui::crossterm::event::KeyCode::Esc);
    h.app.apply(Effect::Goto(crate::action::Screen::MainMenu));
    assert_eq!(without_seasons(h.app.settings()), player());
    let restored_menu = h.text();
    assert!(!restored_menu.contains(&left_strip));
    assert!(!restored_menu.contains(&right_strip));
    let restored_wins = draw_wins(&mut h, 40);
    assert!(restored_wins.iter().all(|id| !WINTER_WINS.contains(id)));

    let mut light = start(Settings {
        theme: ThemeId::Light,
        ..player()
    });
    switch(&mut light, true);
    assert_eq!(light.app.settings().theme, ThemeId::SnowyHolidays);
    switch(&mut light, false);
    assert_eq!(light.app.settings().theme, ThemeId::Light);
}
