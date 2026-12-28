//! The Seasons tab: its controls by key and by mouse, the row for all seasons, the days in every
//! language, and a list of twenty-five seasons in the smallest window.

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SeasonField, SoundField};
use super::super::season_rows::made_up;
use super::super::season_text::days_text;
use super::super::tabs::Tab;
use super::{focus_in_tab, goto_settings, is_focused_row, open_settings, switch_to_tab};
use crate::app::FontFacts;
use crate::audio::MusicGenre;
use crate::caps::TerminalCaps;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::Settings;
use crate::settings::seasons::{Day, SEASONS, Season, SeasonScope, SeasonStart, SeasonsAsked};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, contains_wrapped, in_ascii_mode};
use crate::text::width;
use crate::theme::ThemeId;

const WINTER: &Season = &SEASONS[0];
const WINTER_ROW: Field = Field::Season(SeasonField::One(WINTER));
const MADE_UP: usize = 25;
/// Columns kept free for the name of a season in the note on a setting that it holds.
const LONGEST_NAME: usize = 26;
const INTERNATIONAL: usize = 12;
const NAMES: [&str; MADE_UP] = [
    "Season 01",
    "Season 02",
    "Season 03",
    "Season 04",
    "Season 05",
    "Season 06",
    "Season 07",
    "Season 08",
    "Season 09",
    "Season 10",
    "Season 11",
    "Season 12",
    "Season 13",
    "Season 14",
    "Season 15",
    "Season 16",
    "Season 17",
    "Season 18",
    "Season 19",
    "Season 20",
    "Season 21",
    "Season 22",
    "Season 23",
    "Season 24",
    "A season with a long name",
];

fn stored(h: &Harness) -> Settings {
    let storage = h.storage.borrow();
    storage.settings.clone().expect("the settings are stored")
}

/// Twelve international seasons and one or more of each language, on days all over the year.
fn made_up_list() -> Vec<Season> {
    NAMES
        .iter()
        .zip(1_i64..)
        .map(|(name, number)| {
            let index = usize::try_from(number - 1).expect("a small number");
            let scope = index
                .checked_sub(INTERNATIONAL)
                .map_or(SeasonScope::International, |language| {
                    SeasonScope::Language(Locale::ALL[language % Locale::ALL.len()])
                });
            Season {
                id: name,
                name_key: name,
                first: Day {
                    month: (number - 1) % 12 + 1,
                    day: number,
                },
                last: Day {
                    month: number % 12 + 1,
                    day: 1 + number % 2 * 27,
                },
                scope,
                ..*WINTER
            }
        })
        .collect()
}

fn row_of(h: &mut Harness, field: Field) -> String {
    h.lines()
        .into_iter()
        .find(|line| is_focused_row(line, field))
        .unwrap_or_default()
}

#[test]
fn a_season_goes_on_and_off_by_enter_and_the_arrows_step_its_beginning() {
    let mut h = open_settings();
    h.resize(100, 30);
    focus_in_tab(&mut h, Tab::Seasons, WINTER_ROW);
    let row = row_of(&mut h, WINTER_ROW);
    assert!(row.contains("December 7 – January 6"), "{row}");
    assert!(row.contains("[Off]") && row.contains("◄ Ask ►"), "{row}");

    h.press(KeyCode::Enter);
    assert!(stored(&h).seasons.is_on(WINTER));
    assert_eq!(h.app.settings().theme, ThemeId::FireworksEve);
    assert!(row_of(&mut h, WINTER_ROW).contains("[On]"));
    for expected in [SeasonStart::Automatic, SeasonStart::Off, SeasonStart::Ask] {
        h.press(KeyCode::Right);
        assert_eq!(stored(&h).seasons.start(WINTER), expected);
        assert!(stored(&h).seasons.is_on(WINTER), "the switch stays");
    }
    h.press(KeyCode::Left);
    assert_eq!(stored(&h).seasons.start(WINTER), SeasonStart::Off);

    h.press(KeyCode::Backspace);
    assert_eq!(stored(&h).seasons.start(WINTER), SeasonStart::Ask);
    assert!(!stored(&h).seasons.is_on(WINTER));
    assert_eq!(h.app.settings().theme, ThemeId::Dark);
}

#[test]
fn a_click_works_the_button_and_the_choice_and_only_focuses_on_the_name() {
    let mut h = open_settings();
    h.resize(100, 30);
    switch_to_tab(&mut h, Tab::Seasons);
    let before = h.app.settings().clone();
    let name = h.find("Winter Holidays").expect("the name");
    h.click(name.0, name.1);
    assert_eq!(h.app.settings(), &before);
    let days = h.find("December 7").expect("the days");
    h.click(days.0, days.1);
    assert_eq!(h.app.settings(), &before);

    let button = h.find("[Off]").expect("the button");
    h.click(button.0, button.1);
    assert!(h.app.settings().seasons.is_on(WINTER));
    let button = h.find("[On]").expect("the button");
    h.click(button.0 + 3, button.1);
    assert!(!h.app.settings().seasons.is_on(WINTER));

    let (column, row) = h.find("◄ Ask ►").expect("the choice");
    h.click(column + 2, row);
    let start = |h: &Harness| h.app.settings().seasons.start(WINTER);
    assert_eq!(start(&h), SeasonStart::Automatic);
    let (column, row) = h.find("◄ Automatic ►").expect("the arrows");
    h.click(column, row);
    assert_eq!(start(&h), SeasonStart::Ask);
    let (column, row) = h.find("◄ Ask ►").expect("the arrows");
    h.click(column + 6, row);
    assert_eq!(start(&h), SeasonStart::Automatic);
    assert!(!h.app.settings().seasons.is_on(WINTER));
}

#[test]
fn the_row_of_all_seasons_sets_each_beginning_and_no_switch() {
    let list = made_up::show(made_up_list());
    let every = Field::Season(SeasonField::AllStarts);
    let mut h = open_settings();
    focus_in_tab(
        &mut h,
        Tab::Seasons,
        Field::Season(SeasonField::One(&list[3])),
    );
    h.press(KeyCode::Enter);
    h.press(KeyCode::Right);

    focus_in_tab(&mut h, Tab::Seasons, every);
    assert!(row_of(&mut h, every).contains("Mixed"));
    for expected in SeasonStart::ALL {
        h.press(KeyCode::Right);
        let seasons = stored(&h).seasons;
        assert_eq!(seasons.common_start(list), Some(expected));
        for season in list {
            assert_eq!(seasons.is_on(season), season.id == list[3].id);
        }
    }
    h.press(KeyCode::Backspace);
    assert_eq!(
        stored(&h).seasons.common_start(list),
        Some(SeasonStart::Ask)
    );
}

#[test]
fn the_player_chooses_which_seasons_the_game_asks_about() {
    let asked = Field::Season(SeasonField::Asked);
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Seasons, asked);
    assert!(row_of(&mut h, asked).contains("Local"));
    h.press(KeyCode::Enter);
    assert_eq!(stored(&h).seasons_asked, SeasonsAsked::All);
    h.press(KeyCode::Backspace);
    assert_eq!(stored(&h).seasons_asked, SeasonsAsked::Local);
}

#[test]
fn a_setting_held_by_a_season_says_so_until_the_player_changes_it() {
    let mut h = open_settings();
    h.resize(100, 30);
    let note = tf("settings.seasons.held", &[("season", &t(WINTER.name_key))]);
    let rows = [
        (Tab::Popular, Field::Theme),
        (Tab::Display, Field::Theme),
        (Tab::Cards, Field::BackStyle),
        (Tab::Cards, Field::CardBack),
        (Tab::Display, Field::Language),
    ];
    for (tab, field) in rows {
        focus_in_tab(&mut h, tab, field);
        assert!(!h.text().contains(&note), "{field:?}");
    }
    h.app.apply(crate::screens::Effect::Apply(
        h.app.settings().with_season(WINTER, true),
    ));
    for (tab, field) in rows {
        focus_in_tab(&mut h, tab, field);
        let held = field != Field::Language;
        assert_eq!(h.text().contains(&note), held, "{field:?}");
    }
    focus_in_tab(&mut h, Tab::Display, Field::Theme);
    h.press(KeyCode::Right);
    assert!(!h.text().contains(&note));
    for field in [SoundField::Genre(MusicGenre::Jazz), SoundField::Celebration] {
        let text =
            super::super::season_text::held_note(Some(Field::Sound(field)), h.app.settings());
        assert_eq!(text.as_ref(), Some(&note), "{field:?}");
    }
}

#[test]
fn a_day_is_written_as_each_language_writes_it() {
    let on = |month, day| Season {
        first: Day { month, day },
        last: Day { month, day },
        ..*WINTER
    };
    for (locale, first_of_july, winter) in [
        (Locale::EnUs, "July 1", "December 7 – January 6"),
        (Locale::PlPl, "1 lipca", "7 grudnia – 6 stycznia"),
        (Locale::DeDe, "1. Juli", "7. Dezember – 6. Januar"),
        (Locale::FrFr, "1er juillet", "7 décembre – 6 janvier"),
        (Locale::EsEs, "1 de julio", "7 de diciembre – 6 de enero"),
        (Locale::JaJp, "7月1日", "12月7日 – 1月6日"),
    ] {
        set_locale(locale);
        assert_eq!(days_text(&on(7, 1)), first_of_july);
        assert_eq!(days_text(WINTER), winter);
    }
    for locale in Locale::ALL {
        set_locale(locale);
        let mut days: Vec<String> = (1..=12).map(|month| days_text(&on(month, 5))).collect();
        assert!(
            days.iter().all(|day| !day.contains("settings.")),
            "{days:?}"
        );
        days.sort();
        days.dedup();
        assert_eq!(days.len(), 12, "{locale:?}");
    }
    set_locale(Locale::EnUs);
}

fn check_long_list(locale: Locale, caps: TerminalCaps) {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            low_vision_offered: true,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, caps, 100, 30);
    set_locale(locale);
    goto_settings(&mut h);
    switch_to_tab(&mut h, Tab::Seasons);
    let fields = Tab::Seasons.fields();
    assert_eq!(fields.len(), MADE_UP + 2);
    let drawn = |text: &str| {
        if caps.unicode {
            text.to_owned()
        } else {
            in_ascii_mode(text)
        }
    };
    let button = format!("[{}]", t("settings.value.off"));
    for field in fields {
        let lines = h.lines();
        let text = lines.join("\n");
        assert!(lines.iter().all(|line| width(line) <= 100), "{text}");
        let row = lines.iter().find(|line| is_focused_row(line, *field));
        let row = row.unwrap_or_else(|| panic!("{locale:?} {field:?}:\n{text}"));
        assert!(
            contains_wrapped(&text, &drawn(&field.describe(FontFacts::default()))),
            "{text}"
        );
        if let Field::Season(SeasonField::One(season)) = field {
            let ask = t(SeasonStart::Ask.label_key());
            let days = drawn(&days_text(season));
            for part in [days.as_str(), &button, &ask] {
                assert!(row.contains(part), "{locale:?} {part}: {row}");
            }
        }
        h.press(KeyCode::Down);
    }
    assert_eq!(h.app.settings_focus().1, 0, "the focus goes round");
}

#[test]
fn twenty_five_seasons_work_in_the_smallest_window_in_every_language() {
    made_up::show(made_up_list());
    for locale in Locale::ALL {
        for caps in [TRUE_COLOR, PLAIN] {
            check_long_list(locale, caps);
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn seasons_of_a_language_stand_under_its_own_name() {
    made_up::show(made_up_list());
    let mut h = open_settings();
    h.resize(100, 80);
    switch_to_tab(&mut h, Tab::Seasons);
    let lines = h.lines();
    let line_of = |text: &str| {
        let found = lines.iter().position(|line| line.contains(text));
        found.unwrap_or_else(|| panic!("{text}:\n{}", lines.join("\n")))
    };
    let international = line_of("INTERNATIONAL");
    assert_eq!(line_of("Season 01"), international + 1);
    assert_eq!(line_of("Season 12"), international + INTERNATIONAL);
    assert_eq!(line_of("Season 13"), line_of("ENGLISH (US)") + 1);
    assert_eq!(line_of("Season 14"), line_of("POLSKI") + 1);
    assert_eq!(line_of("Season 15"), line_of("DEUTSCH") + 1);
    assert!(lines[international].contains("When it begins"));
}

#[test]
fn the_whole_tab_bar_fits_in_every_language() {
    for locale in Locale::ALL {
        let storage = MemoryStorage {
            settings: Some(Settings {
                locale,
                low_vision_offered: true,
                ..Settings::default()
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
        set_locale(locale);
        goto_settings(&mut h);
        let lines = h.lines();
        let open = format!("[{}]", t(Tab::Popular.label_key()));
        let bar = lines.iter().find(|line| line.contains(&open));
        let bar = bar.expect("the tab bar").trim();
        assert!(bar.starts_with('◄') && bar.ends_with('►'), "{bar}");
        for tab in Tab::ALL {
            assert!(bar.contains(&*t(tab.label_key())), "{tab:?}: {bar}");
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_note_on_a_held_setting_fits_one_line_in_every_language() {
    let name = "x".repeat(LONGEST_NAME);
    for locale in Locale::ALL {
        set_locale(locale);
        let note = tf("settings.seasons.held", &[("season", &name)]);
        assert!(width(&note) <= 100, "{locale:?}: {note}");
        assert!(width(&t(WINTER.name_key)) <= LONGEST_NAME, "{locale:?}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn each_season_row_shows_its_lead_picture_in_font_unicode_and_ascii() {
    use crate::card_style::SeasonPictures;
    use crate::glyphs::GlyphMode;

    let lead = WINTER.lead_picture().expect("lead picture");
    let pictures = SeasonPictures::embedded();
    for (mode, caps) in [
        (GlyphMode::Font, TRUE_COLOR),
        (GlyphMode::Unicode, TRUE_COLOR),
        (GlyphMode::Ascii, PLAIN),
    ] {
        let storage = MemoryStorage {
            settings: Some(Settings {
                glyph_mode: mode,
                font_confirmed: mode == GlyphMode::Font,
                low_vision_offered: true,
                ..Settings::for_caps(&caps)
            }),
            ..MemoryStorage::new()
        };
        let mut h = Harness::with(storage, caps, 100, 30);
        goto_settings(&mut h);
        focus_in_tab(&mut h, Tab::Seasons, WINTER_ROW);
        let row = row_of(&mut h, WINTER_ROW);
        let expected = format!(
            "{} {}",
            pictures.get(lead, mode).expect("drawn"),
            t(WINTER.name_key)
        );
        assert!(row.contains(&expected), "{mode:?}: {row}");
    }
}
