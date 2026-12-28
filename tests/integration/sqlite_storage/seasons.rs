//! The switch of a season in the database: what two open windows and a reset leave in the row.

use oxysol_tui::Storage;
use oxysol_tui::caps::{ColorDepth, TerminalCaps};
use oxysol_tui::settings::Settings;
use oxysol_tui::settings::seasons::{SEASONS, Season, SeasonStart, SeasonsAsked};
use oxysol_tui::theme::ThemeId;

use crate::support::home::TempHome;

const WINTER: &Season = &SEASONS[0];

fn loaded(home: &TempHome) -> Settings {
    let stored = home.open().load_settings().expect("the settings load");
    stored.expect("the settings are stored")
}

fn home_with(settings: &Settings) -> TempHome {
    let home = TempHome::new();
    home.open().save_settings(settings).expect("the first save");
    home
}

#[test]
fn a_window_that_knows_no_season_leaves_it_on() {
    let own = Settings::default();
    let home = home_with(&own);
    let (mut first, mut second) = (home.open(), home.open());
    for window in [&first, &second] {
        assert_eq!(window.load_settings().expect("load"), Some(own.clone()));
    }
    let on = own.with_season(WINTER, true);
    first.save_settings(&on).expect("the season goes on");
    let other = Settings {
        theme: ThemeId::Nord,
        ..own
    };
    second.save_settings(&other).expect("another change");

    let both = loaded(&home);
    assert!(both.seasons.is_on(WINTER));
    assert_eq!(both.theme, ThemeId::Nord);
}

#[test]
fn a_season_turned_off_in_one_window_stays_off_when_the_other_one_saves() {
    let on = Settings::default().with_season(WINTER, true);
    let home = home_with(&on);
    let (mut first, mut second) = (home.open(), home.open());
    for window in [&first, &second] {
        assert_eq!(window.load_settings().expect("load"), Some(on.clone()));
    }
    let off = on.with_season(WINTER, false);
    first.save_settings(&off).expect("the season goes off");
    let other = Settings {
        guide_panel: false,
        ..on
    };
    second.save_settings(&other).expect("another change");

    let both = loaded(&home);
    assert!(!both.seasons.is_on(WINTER));
    assert!(!both.guide_panel);
}

#[test]
fn a_reset_is_stored_as_a_season_that_is_off() {
    let on = Settings::default().with_season(WINTER, true);
    let home = home_with(&on);
    let mut window = home.open();
    assert_eq!(window.load_settings().expect("load"), Some(on.clone()));
    let caps = TerminalCaps {
        color: ColorDepth::TrueColor,
        unicode: true,
        remote: false,
    };
    window.save_settings(&on.reset(&caps)).expect("the reset");
    assert!(!loaded(&home).seasons.is_on(WINTER));
}

#[test]
fn two_windows_change_the_switch_and_the_beginning_of_one_season() {
    let own = Settings::default();
    let home = home_with(&own);
    let (mut first, mut second) = (home.open(), home.open());
    for window in [&first, &second] {
        assert_eq!(window.load_settings().expect("load"), Some(own.clone()));
    }
    let on = own.with_season(WINTER, true);
    first.save_settings(&on).expect("the season goes on");
    let mut automatic = own.with_season_start(SEASONS, SeasonStart::Automatic);
    automatic.seasons_asked = SeasonsAsked::All;
    second.save_settings(&automatic).expect("the choices");

    let both = loaded(&home);
    assert!(both.seasons.is_on(WINTER));
    assert_eq!(both.seasons.start(WINTER), SeasonStart::Automatic);
    assert_eq!(both.seasons_asked, SeasonsAsked::All);
}

#[test]
fn the_default_beginning_replaces_the_stored_one() {
    let off = Settings::default().with_season_start(SEASONS, SeasonStart::Off);
    let home = home_with(&off);
    let mut window = home.open();
    assert_eq!(window.load_settings().expect("load"), Some(off.clone()));
    let back = off.with_season_start(SEASONS, SeasonStart::Ask);
    window.save_settings(&back).expect("the defaults");
    assert_eq!(loaded(&home).seasons.start(WINTER), SeasonStart::Ask);
}

#[test]
fn a_window_takes_over_the_seasons_of_another_one_and_nothing_else() {
    let own = Settings::default();
    let home = home_with(&own);
    let (mut first, mut second) = (home.open(), home.open());
    for window in [&first, &second] {
        assert_eq!(window.load_settings().expect("load"), Some(own.clone()));
    }
    let on = Settings {
        theme: ThemeId::Nord,
        ..own.with_season(WINTER, true)
    };
    first.save_settings(&on).expect("the season goes on");
    let seasons = second.stored_seasons().expect("read").expect("stored");
    assert!(seasons.is_on(WINTER));

    let off = on.with_season(WINTER, false);
    first.save_settings(&off).expect("the season goes off");
    let late = Settings {
        guide_panel: false,
        seasons,
        ..own
    };
    second.save_settings(&late).expect("another change");
    let both = loaded(&home);
    assert!(!both.seasons.is_on(WINTER), "the later answer stays");
    assert_eq!(both.theme, ThemeId::Nord);
    assert!(!both.guide_panel);
}
