use super::*;
use crate::settings::Settings;

const WINTER: &Season = &SEASONS[0];
/// Lies inside one year and begins and ends on the days of the winter season.
const FRENCH: Season = Season {
    id: "french",
    first: Day { month: 1, day: 7 },
    last: Day { month: 12, day: 6 },
    scope: SeasonScope::Language(Locale::FrFr),
    ..SEASONS[0]
};
const TWIN: Season = Season {
    id: "twin",
    ..SEASONS[0]
};
const LEAP: Season = Season {
    id: "leap",
    first: Day { month: 2, day: 28 },
    last: Day { month: 2, day: 29 },
    ..SEASONS[0]
};
const ONE: &[Season] = &[SEASONS[0]];
const TWINS: &[Season] = &[SEASONS[0], TWIN];
const TURNOVER: &[Season] = &[FRENCH, SEASONS[0]];
const LEAPS: &[Season] = &[LEAP];

fn day(text: &str) -> Date {
    Date::parse(text).expect("a day of the calendar")
}

/// The moment of the question at `date`, when there is one.
fn asked(settings: &Settings, date: &str) -> Option<SeasonMoment> {
    let question = settings.season_question(ONE, day(date));
    question.map(|due| due.moment)
}

fn answer(settings: &Settings, list: &'static [Season], date: &str, agreed: bool) -> Settings {
    let question = settings.season_question(list, day(date));
    settings.with_season_answer(question.expect("a question"), agreed)
}

/// The settings after the player switched the season by hand at `date`.
fn switched(settings: &Settings, on: bool, date: &str) -> Settings {
    let mut next = settings.with_season(WINTER, on);
    next.note_season_switches(&settings.seasons, ONE, day(date));
    next
}

/// The settings as the next start reads them.
fn restarted(settings: &Settings) -> Settings {
    toml::from_str(&toml::to_string(settings).expect("written")).expect("read")
}

#[test]
fn the_beginning_is_asked_from_the_first_to_the_last_day_and_over_the_new_year() {
    let fresh = Settings::default();
    for (date, expected) in [
        ("2026-12-06", None),
        ("2026-12-07", Some(SeasonMoment::Begins)),
        ("2026-12-31", Some(SeasonMoment::Begins)),
        ("2027-01-01", Some(SeasonMoment::Begins)),
        ("2027-01-06", Some(SeasonMoment::Begins)),
        ("2027-01-07", None),
    ] {
        assert_eq!(asked(&fresh, date), expected, "{date}");
    }
}

#[test]
fn the_end_is_asked_after_the_last_day_until_it_is_answered() {
    let on = answer(&Settings::default(), ONE, "2026-12-07", true);
    assert!(on.seasons.is_on(WINTER));
    for (date, expected) in [
        ("2026-12-07", None),
        ("2027-01-06", None),
        ("2027-01-07", Some(SeasonMoment::Ends)),
        ("2027-06-01", Some(SeasonMoment::Ends)),
        ("2027-12-10", None),
        ("2028-01-07", Some(SeasonMoment::Ends)),
    ] {
        assert_eq!(asked(&restarted(&on), date), expected, "{date}");
    }
    let off = answer(&on, ONE, "2027-01-07", true);
    assert!(!off.seasons.is_on(WINTER));
    assert_eq!(asked(&off, "2027-01-07"), None);
    assert_eq!(asked(&off, "2027-12-07"), Some(SeasonMoment::Begins));
}

#[test]
fn not_now_holds_until_the_next_time_the_season_comes() {
    let later = answer(&Settings::default(), ONE, "2026-12-31", false);
    let later = restarted(&later);
    assert!(!later.seasons.is_on(WINTER));
    for date in ["2026-12-31", "2027-01-01", "2027-01-06", "2027-12-06"] {
        assert_eq!(asked(&later, date), None, "{date}");
    }
    assert_eq!(asked(&later, "2027-12-07"), Some(SeasonMoment::Begins));
}

#[test]
fn a_season_that_is_kept_is_asked_about_after_its_next_end() {
    let on = answer(&Settings::default(), ONE, "2026-12-07", true);
    let kept = restarted(&answer(&on, ONE, "2027-01-07", false));
    assert!(kept.seasons.is_on(WINTER));
    for date in ["2027-01-07", "2027-12-06", "2027-12-07", "2028-01-06"] {
        assert_eq!(asked(&kept, date), None, "{date}");
    }
    assert_eq!(asked(&kept, "2028-01-07"), Some(SeasonMoment::Ends));
}

#[test]
fn a_season_turned_on_outside_its_days_stays_until_its_next_last_day() {
    let on = switched(&Settings::default(), true, "2026-07-01");
    for date in ["2026-07-01", "2026-12-07", "2027-01-06"] {
        assert_eq!(asked(&on, date), None, "{date}");
    }
    assert_eq!(asked(&on, "2027-01-07"), Some(SeasonMoment::Ends));

    let after = switched(&Settings::default(), true, "2027-01-07");
    assert_eq!(asked(&after, "2027-01-07"), None);
    assert_eq!(asked(&after, "2028-01-07"), Some(SeasonMoment::Ends));
}

#[test]
fn a_season_switched_by_hand_during_its_days_is_not_asked_about_again() {
    let on = switched(&Settings::default(), true, "2026-12-20");
    let off = switched(&on, false, "2026-12-21");
    assert_eq!(asked(&off, "2026-12-21"), None);
    assert_eq!(asked(&off, "2027-12-07"), Some(SeasonMoment::Begins));

    let off_before = switched(&switched(&off, true, "2027-07-01"), false, "2027-07-02");
    assert_eq!(asked(&off_before, "2027-12-07"), Some(SeasonMoment::Begins));
}

#[test]
fn automatic_is_never_a_question_and_a_season_turned_off_by_hand_stays_off() {
    let automatic = Settings::default().with_season_start(ONE, SeasonStart::Automatic);
    for (date, expected) in [
        ("2026-12-06", None),
        ("2026-12-07", Some(SeasonMoment::Begins)),
        ("2027-01-06", Some(SeasonMoment::Begins)),
        ("2027-01-07", None),
    ] {
        let due = automatic.automatic_seasons(ONE, day(date));
        assert_eq!(due.first().map(|due| due.moment), expected, "{date}");
        assert_eq!(asked(&automatic, date), None, "{date}");
    }
    let due = automatic.automatic_seasons(ONE, day("2026-12-09"));
    let on = automatic.with_season_answer(due[0], true);
    assert!(on.automatic_seasons(ONE, day("2027-01-06")).is_empty());
    let off = restarted(&switched(&on, false, "2026-12-10"));
    assert!(off.automatic_seasons(ONE, day("2027-01-06")).is_empty());
    assert_eq!(off.automatic_seasons(ONE, day("2027-12-07")).len(), 1);

    let over = on.automatic_seasons(ONE, day("2027-01-07"));
    assert_eq!(over[0].moment, SeasonMoment::Ends);
    let done = on.with_season_answer(over[0], true);
    assert!(!done.seasons.is_on(WINTER));
    assert!(done.automatic_seasons(ONE, day("2027-01-07")).is_empty());
}

#[test]
fn off_asks_about_no_beginning_but_still_about_the_end() {
    let off = Settings::default().with_season_start(ONE, SeasonStart::Off);
    assert_eq!(asked(&off, "2026-12-07"), None);
    assert!(off.automatic_seasons(ONE, day("2026-12-07")).is_empty());
    let on = switched(&off, true, "2026-12-08");
    assert_eq!(asked(&on, "2027-01-07"), Some(SeasonMoment::Ends));
}

#[test]
fn the_language_decides_about_the_beginning_and_never_about_the_end() {
    let spring = day("2027-03-01");
    let mut settings = Settings::default();
    assert_eq!(settings.season_question(TURNOVER, spring), None);
    let automatic = settings.with_season_start(TURNOVER, SeasonStart::Automatic);
    assert!(automatic.automatic_seasons(TURNOVER, spring).is_empty());

    settings.seasons_asked = SeasonsAsked::All;
    assert!(settings.season_question(TURNOVER, spring).is_some());
    settings.seasons_asked = SeasonsAsked::Local;
    settings.locale = Locale::FrFr;
    assert!(settings.season_question(TURNOVER, spring).is_some());

    let mut on = answer(&settings, TURNOVER, "2027-03-01", true);
    on.locale = Locale::PlPl;
    let question = on.season_question(TURNOVER, day("2027-12-06"));
    assert_eq!(question, None);
    let question = on.season_question(&[FRENCH], day("2027-12-07"));
    assert_eq!(question.map(|due| due.moment), Some(SeasonMoment::Ends));
}

#[test]
fn an_end_is_asked_before_a_beginning_and_then_the_list_decides() {
    let mut settings = Settings::default().with_season(WINTER, true);
    settings.seasons_asked = SeasonsAsked::All;
    let first = settings.season_question(TURNOVER, day("2027-01-07"));
    let first = first.expect("the first question");
    assert_eq!(
        (first.season.id, first.moment),
        (WINTER.id, SeasonMoment::Ends)
    );
    let next = settings.with_season_answer(first, false);
    let second = next.season_question(TURNOVER, day("2027-01-07"));
    let second = second.expect("the second question");
    assert_eq!(
        (second.season.id, second.moment),
        ("french", SeasonMoment::Begins)
    );
    let done = next.with_season_answer(second, true);
    assert_eq!(done.season_question(TURNOVER, day("2027-01-07")), None);

    let mut settings = Settings::default();
    for id in [WINTER.id, TWIN.id] {
        let question = settings.season_question(TWINS, day("2026-12-07"));
        let question = question.expect("one question after the other");
        assert_eq!(question.season.id, id);
        settings = settings.with_season_answer(question, true);
    }
    assert_eq!(settings.season_question(TWINS, day("2026-12-07")), None);
}

#[test]
fn a_leap_day_is_the_last_day_only_in_a_leap_year() {
    let on = answer(&Settings::default(), LEAPS, "2027-02-28", true);
    let ends = |settings: &Settings, date| settings.season_question(LEAPS, day(date)).is_some();
    assert!(!ends(&on, "2027-02-28"));
    assert!(ends(&on, "2027-03-01"));
    let on = answer(&Settings::default(), LEAPS, "2028-02-28", true);
    assert!(!ends(&on, "2028-02-29"));
    assert!(ends(&on, "2028-03-01"));
    assert!(ends(&Settings::default(), "2028-02-29"));
    let winter = answer(&Settings::default(), ONE, "2027-12-07", true);
    assert_eq!(asked(&winter, "2028-01-06"), None);
    assert_eq!(asked(&winter, "2028-01-07"), Some(SeasonMoment::Ends));
}

#[test]
fn a_clock_that_goes_back_repeats_no_question() {
    let on = answer(&Settings::default(), ONE, "2026-12-07", true);
    let later = answer(&Settings::default(), ONE, "2026-12-07", false);
    let off = answer(&on, ONE, "2027-01-07", true);
    for date in [
        "2026-12-06",
        "2026-12-07",
        "2025-12-20",
        "2000-01-01",
        "1970-01-01",
    ] {
        for (name, settings) in [("on", &on), ("later", &later), ("off", &off)] {
            assert_eq!(asked(settings, date), None, "{name} {date}");
        }
    }
    assert_eq!(asked(&on, "2027-01-07"), Some(SeasonMoment::Ends));
    assert_eq!(asked(&later, "2027-12-07"), Some(SeasonMoment::Begins));
}

#[test]
fn a_save_of_the_switch_alone_is_asked_about_when_the_season_is_over() {
    let read = |text: &str| -> Settings { toml::from_str(text).expect("the settings are read") };
    let switch_only = read("[seasons.winter_holidays]\non = true\nturn = 3\n");
    assert_eq!(asked(&switch_only, "2026-12-28"), None);
    assert_eq!(asked(&switch_only, "2027-01-07"), Some(SeasonMoment::Ends));
    let old = read("theme = \"nord\"");
    assert_eq!(asked(&old, "2026-12-28"), Some(SeasonMoment::Begins));
    assert!(!toml::to_string(&old).expect("written").contains("answered"));
}
