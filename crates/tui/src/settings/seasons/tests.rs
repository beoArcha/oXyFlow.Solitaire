use super::*;
use crate::caps::ColorDepth;
use crate::card_style::CardStyles;
use crate::celebration::CelebrationFamilies;
use crate::clock::Zone;
use crate::i18n::t;
use crate::settings::{CardBack, Settings};
use crate::theme::Theme;

const MILLIS_PER_HOUR: i64 = 3_600_000;
const MILLIS_PER_DAY: i64 = 24 * MILLIS_PER_HOUR;
/// 2027-12-06 00:00 UTC, the day before the Winter Holidays; 2028 is a leap year.
const DEC_6_2027: i64 = 1_828_051_200_000;
/// 2028-02-28 00:00 UTC.
const FEB_28_2028: i64 = 1_835_308_800_000;

const WINTER: &Season = &SEASONS[0];

const DRUMS: Season = Season {
    id: "drums",
    name_key: "",
    first: Day { month: 2, day: 15 },
    last: Day { month: 2, day: 28 },
    scope: SeasonScope::Language(Locale::PlPl),
    pictures: &[],
    changes: &[
        SeasonChange::Theme {
            light: ThemeId::MiamiDay,
            dark: ThemeId::Nord,
        },
        SeasonChange::CardBack("ornament"),
        SeasonChange::Music(MusicGenre::Jazz),
        SeasonChange::Win(CelebrationFamily::DrumRoll),
    ],
};
const TWO: &[Season] = &[SEASONS[0], DRUMS];

fn date(unix_ms: i64) -> Date {
    Date::at(unix_ms, Zone::Utc)
}

/// The settings of a player who changed everything that a season changes.
fn player() -> Settings {
    let mut settings = Settings {
        theme: ThemeId::Dracula,
        back_style: "ornament".to_owned(),
        card_back: CardBack::Monokai,
        celebrations: CelebrationFamilies::only(CelebrationFamily::Trumpets),
        ..Settings::default()
    };
    settings.audio.genres.set(MusicGenre::Pop, false);
    settings
}

/// What the application does with a change of the settings.
fn change(shown: &(Settings, Option<Look>), next: Settings) -> (Settings, Option<Look>) {
    let own = match &shown.1 {
        Some(look) => follow(&shown.0, look, next),
        None => next,
    };
    lay_over(own, TWO)
}

/// What the application stores.
fn stored(shown: &(Settings, Option<Look>)) -> Settings {
    let mut saved = shown.0.clone();
    if let Some(own) = &shown.1 {
        own.put_into(&mut saved);
    }
    let text = serde_text(&saved);
    toml::from_str(&text).expect("the stored settings are read")
}

fn serde_text(settings: &Settings) -> String {
    toml::to_string(settings).expect("the settings are written")
}

fn switch(shown: &(Settings, Option<Look>), season: &Season, on: bool) -> (Settings, Option<Look>) {
    change(shown, shown.0.with_season_in(season, on, TWO))
}

fn without_seasons(settings: &Settings) -> Settings {
    Settings {
        seasons: Seasons::default(),
        ..settings.clone()
    }
}

fn genres(settings: &Settings) -> Vec<MusicGenre> {
    MusicGenre::ALL
        .into_iter()
        .filter(|genre| settings.audio.genres.contains(*genre))
        .collect()
}

#[test]
fn carnival_lasts_two_weeks_and_ends_the_day_after_shrove_tuesday_of_2027() {
    let carnival = SEASONS.iter().find(|season| season.id == "carnival");
    let carnival = carnival.expect("Carnival is in the list");
    let on = |month, day| {
        carnival.contains(Date {
            year: 2027,
            month,
            day,
        })
    };
    assert!(!on(1, 27));
    assert!(on(1, 28) && on(2, 9) && on(2, 10));
    assert!(!on(2, 11));
}

#[test]
fn the_winter_holidays_go_over_the_new_year_in_a_leap_year_and_in_any_other() {
    for (year_start, days_to_jan_6) in [(DEC_6_2027, 31), (DEC_6_2027 + 366 * MILLIS_PER_DAY, 31)] {
        let day = |offset: i64| date(year_start + offset * MILLIS_PER_DAY);
        assert_eq!((day(0).month, day(0).day), (12, 6));
        assert!(!WINTER.contains(day(0)), "the day before");
        assert!(WINTER.contains(day(1)), "the first day");
        assert!(WINTER.contains(day(25)), "31 December");
        assert!(WINTER.contains(day(26)), "1 January");
        assert_eq!(day(26).year, day(0).year + 1);
        let last = day(days_to_jan_6);
        assert_eq!((last.month, last.day), (1, 6));
        assert!(WINTER.contains(last), "the last day");
        assert!(!WINTER.contains(day(days_to_jan_6 + 1)), "the day after");
    }
}

#[test]
fn a_season_inside_a_year_ends_before_the_day_of_a_leap_year() {
    let day = |offset: i64| date(FEB_28_2028 + offset * MILLIS_PER_DAY);
    assert!(!DRUMS.contains(day(-14)));
    assert!(DRUMS.contains(day(-13)));
    assert!(DRUMS.contains(day(0)));
    assert_eq!((day(1).month, day(1).day), (2, 29));
    assert!(!DRUMS.contains(day(1)));
    assert!(!DRUMS.contains(day(2)));
}

#[test]
fn the_day_begins_at_midnight_of_the_player() {
    let first_day_utc = DEC_6_2027 + MILLIS_PER_DAY;
    let hour_before = first_day_utc - MILLIS_PER_HOUR;
    assert!(!WINTER.contains(date(hour_before)));
    let east = Zone::Local { minutes: 60 };
    assert!(WINTER.contains(Date::at(hour_before, east)));
    let west = Zone::Local { minutes: -60 };
    assert!(!WINTER.contains(Date::at(first_day_utc, west)));
}

#[test]
fn every_season_has_a_name_an_id_of_its_own_and_values_that_exist() {
    for (index, season) in SEASONS.iter().enumerate() {
        assert_ne!(t(season.name_key), season.name_key);
        assert!(SEASONS[..index].iter().all(|other| other.id != season.id));
        for change in season.changes {
            match change {
                SeasonChange::Theme { light, dark } => {
                    assert!(light.is_light() && !dark.is_light(), "{}", season.id);
                }
                SeasonChange::CardBack(style) => {
                    assert!(CardStyles::embedded().has_back(style), "{style}");
                }
                SeasonChange::Music(_) | SeasonChange::Win(_) => {}
            }
        }
    }
}

#[test]
fn a_season_changes_the_whole_look_and_gives_back_every_value() {
    let own = player();
    let start = lay_over(own.clone(), TWO);
    assert_eq!(start, (own.clone(), None));

    let on = switch(&start, WINTER, true);
    assert_eq!(on.0.theme, ThemeId::FireworksEve);
    assert_eq!(on.0.back_style, "snowman");
    assert_eq!(on.0.card_back, CardBack::Theme);
    assert_eq!(genres(&on.0), [MusicGenre::Holiday]);
    assert_eq!(
        on.0.win_families(),
        CelebrationFamilies::only(CelebrationFamily::WinterHolidays)
    );
    assert_eq!(without_seasons(&stored(&on)), own);

    let restarted = lay_over(stored(&on), TWO);
    assert_eq!(restarted, on);
    let off = switch(&restarted, WINTER, false);
    assert_eq!(without_seasons(&off.0), own);
    assert_eq!(off.1, None);
}

#[test]
fn a_light_theme_gets_the_light_theme_of_the_season() {
    let own = Settings {
        theme: ThemeId::Light,
        ..player()
    };
    let on = switch(&(own, None), WINTER, true);
    assert_eq!(on.0.theme, ThemeId::SnowyHolidays);
}

#[test]
fn what_the_player_changes_meanwhile_stays_changed() {
    let on = switch(&(player(), None), WINTER, true);
    let mut next = on.0.clone();
    next.theme = ThemeId::Gruvbox;
    next.audio.genres.set(MusicGenre::Pop, true);
    next.guide_panel = false;
    let changed = change(&on, next);
    assert_eq!(changed.0.theme, ThemeId::Gruvbox);
    assert_eq!(genres(&changed.0), [MusicGenre::Pop, MusicGenre::Holiday]);
    assert_eq!(changed.0.back_style, "snowman");

    let restarted = lay_over(stored(&changed), TWO);
    assert_eq!(restarted, changed);

    let mut expected = player();
    expected.theme = ThemeId::Gruvbox;
    expected.audio.genres.set(MusicGenre::Pop, true);
    expected.guide_panel = false;
    let off = switch(&restarted, WINTER, false);
    assert_eq!(without_seasons(&off.0), expected);
}

#[test]
fn choosing_the_own_or_the_season_value_again_counts_as_a_choice() {
    let on = switch(&(player(), None), WINTER, true);
    let own_theme = change(
        &on,
        Settings {
            theme: ThemeId::Dracula,
            ..on.0.clone()
        },
    );
    assert_eq!(own_theme.0.theme, ThemeId::Dracula);
    let season_theme = change(
        &own_theme,
        Settings {
            theme: ThemeId::FireworksEve,
            ..own_theme.0.clone()
        },
    );
    let off = switch(&season_theme, WINTER, false);
    assert_eq!(off.0.theme, ThemeId::FireworksEve);
}

#[test]
fn a_season_turned_on_again_covers_what_was_changed_last_time() {
    let on = switch(&(player(), None), WINTER, true);
    let changed = change(
        &on,
        Settings {
            theme: ThemeId::Gruvbox,
            ..on.0.clone()
        },
    );
    let off = switch(&changed, WINTER, false);
    let again = switch(&off, WINTER, true);
    assert_eq!(again.0.theme, ThemeId::FireworksEve);
    let off = switch(&again, WINTER, false);
    assert_eq!(off.0.theme, ThemeId::Gruvbox);
}

#[test]
fn two_seasons_share_music_and_wins_and_the_last_one_gives_the_look() {
    for (first, second, theme, back) in [
        (WINTER, &DRUMS, ThemeId::Nord, "ornament"),
        (&DRUMS, WINTER, ThemeId::FireworksEve, "snowman"),
    ] {
        let one = switch(&(player(), None), first, true);
        let both = switch(&one, second, true);
        assert_eq!(both.0.theme, theme);
        assert_eq!(both.0.back_style, back);
        assert_eq!(genres(&both.0), [MusicGenre::Jazz, MusicGenre::Holiday]);
        let wins = both.0.seasons.win_families(TWO);
        assert!(wins.contains(CelebrationFamily::DrumRoll));
        assert!(wins.contains(CelebrationFamily::WinterHolidays));
        assert!(!wins.contains(CelebrationFamily::Trumpets));

        let restarted = lay_over(stored(&both), TWO);
        assert_eq!(restarted, both);
        let only_second = switch(&restarted, first, false);
        assert_eq!(only_second.0.theme, theme);
        let only_first = switch(&restarted, second, false);
        assert_eq!(without_seasons(&only_first.0), without_seasons(&one.0));
        for last in [(only_first, first), (only_second, second)] {
            let off = switch(&last.0, last.1, false);
            assert_eq!(without_seasons(&off.0), player());
        }
    }
}

#[test]
fn low_vision_keeps_its_theme_and_gives_back_the_own_one() {
    let on = switch(&(player(), None), WINTER, true);
    let low = change(&on, on.0.with_low_vision(true, false));
    assert_eq!(low.0.theme, ThemeId::HighContrast);
    assert_eq!(low.0.back_style, "snowman");
    let restarted = lay_over(stored(&low), TWO);

    let season_off = switch(&restarted, WINTER, false);
    let plain = change(&season_off, season_off.0.with_low_vision(false, false));
    assert_eq!(without_seasons(&plain.0), player());

    let low_off = change(&restarted, restarted.0.with_low_vision(false, false));
    assert_eq!(low_off.0.theme, ThemeId::FireworksEve);
    let plain = switch(&low_off, WINTER, false);
    assert_eq!(without_seasons(&plain.0), player());
}

#[test]
fn some_genre_always_plays() {
    let mut shown = switch(&(player(), None), WINTER, true);
    for genre in [
        MusicGenre::Jazz,
        MusicGenre::Pop,
        MusicGenre::Electro,
        MusicGenre::Calm,
    ] {
        for _ in 0..2 {
            let mut next = shown.0.clone();
            next.audio.genres = next.audio.genres.toggled(genre);
            shown = change(&shown, next);
        }
    }
    assert_eq!(genres(&shown.0), [MusicGenre::Holiday]);
    let off = switch(&shown, WINTER, false);
    assert_eq!(genres(&off.0), [MusicGenre::Calm]);
}

#[test]
fn a_theme_is_light_when_its_background_is_lighter_than_its_text() {
    for id in ThemeId::ALL {
        let (text, background) = Theme::new(id, ColorDepth::TrueColor).default_rgb();
        let sum = |rgb: [u8; 3]| rgb.into_iter().map(u32::from).sum::<u32>();
        assert_eq!(id.is_light(), sum(background) > sum(text), "{id:?}");
    }
}

#[test]
fn an_old_save_loads_without_a_season_and_an_unknown_season_is_kept() {
    let old = toml::from_str::<Settings>("theme = \"nord\"").expect("an old save is read");
    assert_eq!(old.seasons, Seasons::default());
    assert_eq!(lay_over(old.clone(), SEASONS), (old, None));

    let newer = "[seasons.kites]\non = true\nturn = 4\nanswer = \"later\"\n";
    let newer = toml::from_str::<Settings>(newer).expect("a newer save is read");
    let on = switch(&(newer, None), WINTER, true);
    assert!(serde_text(&stored(&on)).contains("[seasons.kites]"));
    assert!(on.0.seasons.is_on(WINTER));
}

#[test]
fn old_note_that_a_season_leaves_wins_alone_is_dropped_on_load() {
    let saved = "[seasons.winter_holidays]\non = true\nturn = 2\n[seasons.winter_holidays.changed]\ncelebrations = 2\ntheme = 2\n";
    let loaded = toml::from_str::<Settings>(saved).expect("old season save loads");
    assert!(loaded.seasons.is_on(WINTER));
    assert!(
        loaded.seasons.0["winter_holidays"].leaves_alone("theme"),
        "other changed notes remain"
    );
    assert!(!loaded.seasons.0["winter_holidays"].leaves_alone("celebrations"));
    assert_eq!(loaded.season_win, crate::settings::SeasonWin::Season);
    assert_eq!(
        loaded.win_families(),
        CelebrationFamilies::only(CelebrationFamily::WinterHolidays)
    );
}

#[test]
fn a_season_without_wins_does_not_count_and_last_win_season_forgets_the_choice() {
    let no_wins = Season {
        id: "no_wins",
        name_key: "",
        first: Day { month: 3, day: 1 },
        last: Day { month: 3, day: 7 },
        scope: SeasonScope::International,
        pictures: &[],
        changes: &[SeasonChange::Theme {
            light: ThemeId::MiamiDay,
            dark: ThemeId::Nord,
        }],
    };
    let list = [SEASONS[0], DRUMS, no_wins];
    let own = player();
    assert_eq!(
        own.win_families(),
        CelebrationFamilies::only(CelebrationFamily::Trumpets)
    );

    let only_no_wins = own.with_season_in(&no_wins, true, &list);
    assert!(!only_no_wins.has_win_season());
    assert_eq!(
        only_no_wins.win_families(),
        CelebrationFamilies::only(CelebrationFamily::Trumpets)
    );

    let mut with_winter = only_no_wins.with_season_in(WINTER, true, &list);
    assert!(with_winter.has_win_season());
    with_winter.season_win = crate::settings::SeasonWin::DrumRoll;
    assert_eq!(
        with_winter.win_families(),
        CelebrationFamilies::only(CelebrationFamily::DrumRoll)
    );

    let still_winter = with_winter.with_season_in(&no_wins, false, &list);
    assert_eq!(
        still_winter.season_win,
        crate::settings::SeasonWin::DrumRoll
    );

    let winter_off = with_winter.with_season_in(WINTER, false, &list);
    assert!(!winter_off.has_win_season());
    assert_eq!(winter_off.season_win, crate::settings::SeasonWin::Season);
    assert_eq!(
        winter_off.win_families(),
        CelebrationFamilies::only(CelebrationFamily::Trumpets)
    );
}

#[test]
fn season_win_survives_switching_between_two_win_seasons_until_the_last_goes_off() {
    let carnival = &SEASONS[1];
    let mut one = player().with_season(WINTER, true);
    one.season_win = crate::settings::SeasonWin::SeasonAndGeneral;
    let both = one.with_season(carnival, true);
    assert_eq!(
        both.season_win,
        crate::settings::SeasonWin::SeasonAndGeneral
    );
    let expected_both = CelebrationFamilies {
        drum_roll: true,
        trumpets: true,
        winter_holidays: true,
        carnival: true,
        valentines_day: false,
    };
    assert_eq!(both.win_families(), expected_both);

    let only_carnival = both.with_season(WINTER, false);
    assert_eq!(
        only_carnival.season_win,
        crate::settings::SeasonWin::SeasonAndGeneral
    );
    assert_eq!(
        only_carnival.win_families(),
        CelebrationFamilies {
            drum_roll: true,
            trumpets: true,
            winter_holidays: false,
            carnival: true,
            valentines_day: false,
        }
    );

    let none = only_carnival.with_season(carnival, false);
    assert_eq!(none.season_win, crate::settings::SeasonWin::Season);
    assert_eq!(
        none.win_families(),
        CelebrationFamilies::only(CelebrationFamily::Trumpets)
    );
    let again = none.with_season(WINTER, true);
    assert_eq!(
        again.win_families(),
        CelebrationFamilies::only(CelebrationFamily::WinterHolidays)
    );
}
