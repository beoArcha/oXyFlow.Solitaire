use super::*;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::settings::Settings;
use crate::theme::ThemeId;

const WINTER: &Season = &SEASONS[0];
const KITES: Season = Season {
    id: "kites",
    ..SEASONS[0]
};
const TWO: &[Season] = &[SEASONS[0], KITES];
const CAPS: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};

fn read(text: &str) -> Settings {
    toml::from_str(text).expect("the settings are read")
}

#[test]
fn an_old_save_and_one_that_knows_only_the_switch_get_the_defaults() {
    let old = read("theme = \"nord\"");
    let switch_only = read("[seasons.winter_holidays]\non = true\nturn = 3\n");
    for settings in [&old, &switch_only, &Settings::default()] {
        assert_eq!(settings.seasons.start(WINTER), SeasonStart::Ask);
        assert_eq!(settings.seasons_asked, SeasonsAsked::Local);
    }
    assert!(switch_only.seasons.is_on(WINTER));
}

#[test]
fn both_choices_are_read_as_they_were_written() {
    for start in SeasonStart::ALL {
        for asked in SeasonsAsked::ALL {
            let mut settings = Settings::default().with_season_start(TWO, start);
            settings.seasons_asked = asked;
            let text = toml::to_string(&settings).expect("the settings are written");
            assert_eq!(read(&text), settings);
        }
    }
}

#[test]
fn the_choice_of_all_seasons_leaves_every_switch_alone() {
    let on = Settings::default().with_season(WINTER, true);
    for start in SeasonStart::ALL {
        let next = on.with_season_start(TWO, start);
        assert_eq!(next.seasons.common_start(TWO), Some(start));
        assert!(next.seasons.is_on(WINTER));
        assert!(!next.seasons.is_on(&KITES));
        let mixed = next.with_season_start(&[KITES], SeasonStart::Automatic);
        let shared = (start == SeasonStart::Automatic).then_some(start);
        assert_eq!(mixed.seasons.common_start(TWO), shared);
    }
}

#[test]
fn the_default_is_written_over_another_choice_because_a_merge_removes_no_key() {
    let off = Settings::default().with_season_start(TWO, SeasonStart::Off);
    let reset = Settings {
        seasons_asked: SeasonsAsked::All,
        ..off.clone()
    }
    .reset(&CAPS);
    assert_eq!(reset.seasons_asked, SeasonsAsked::Local);
    for settings in [reset, off.with_season_start(TWO, SeasonStart::Ask)] {
        let text = toml::to_string(&settings).expect("the settings are written");
        assert_eq!(text.matches("start = \"ask\"").count(), 2, "{text}");
    }
}

#[test]
fn a_season_holds_what_it_changes_until_the_player_changes_it() {
    let held = |settings: &Settings, part| holder(settings, part, TWO).map(|season| season.id);
    let every = [
        Part::Theme,
        Part::BackStyle,
        Part::BackColour,
        Part::Genre(MusicGenre::Jazz),
    ];
    let own = Settings::default();
    let on = own.with_season(&KITES, true).with_season(WINTER, true);
    for part in every {
        assert_eq!(held(&own, part), None);
        assert_eq!(held(&on, part), Some(WINTER.id), "the one turned on last");
    }
    assert_eq!(own.seasons.win_holder(TWO).map(|s| s.id), None);
    assert_eq!(on.seasons.win_holder(TWO).map(|s| s.id), Some(WINTER.id));
    let (shown, look) = lay_over(on.clone(), TWO);
    let next = Settings {
        theme: ThemeId::Nord,
        ..shown.clone()
    };
    let changed = follow(&shown, &look.expect("a season is on"), next);
    assert_eq!(held(&changed, Part::Theme), None);
    assert_eq!(
        changed.seasons.win_holder(TWO).map(|s| s.id),
        Some(WINTER.id)
    );
    assert_eq!(held(&on.with_low_vision(true, false), Part::Theme), None);
}
