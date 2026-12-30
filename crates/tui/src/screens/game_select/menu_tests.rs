use oxysol_core::{Catalog, DrawCount, GameFamily, Variant};
use ratatui::crossterm::event::KeyCode;

use super::rows::{self, Heading, Row, items};
use crate::action::Screen;
use crate::caps::TerminalCaps;
use crate::game_ui::{family_title_key, family_ui, variant_label_key};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::widgets::focus::marked_text;

fn label_of(variant: Variant) -> String {
    t(&variant_label_key(variant)).into_owned()
}

fn select_with(favourites: Vec<Variant>, caps: TerminalCaps) -> Harness {
    let storage = MemoryStorage {
        settings: Some(Settings {
            favourites,
            ..Settings::for_caps(&caps)
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, caps, 120, 40);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    h
}

fn focused_label(h: &mut Harness) -> Option<String> {
    marked_text(&h.lines(), "►").and_then(|text| {
        text.splitn(4, ' ').nth(3).map(|label| {
            let trimmed = label.trim();
            trimmed
                .strip_suffix(['█', '░', '#', ':'])
                .map_or(trimmed, str::trim_end)
                .to_owned()
        })
    })
}

fn line_index(lines: &[String], needle: &str) -> Option<usize> {
    lines.iter().position(|line| line.contains(needle))
}

#[test]
fn the_groups_follow_the_fixed_family_order() {
    let rows = rows::build(Catalog::STANDARD, &[], &[], "");
    let headings: Vec<GameFamily> = rows
        .iter()
        .filter_map(|row| match row {
            Row::Heading {
                heading: Heading::Family(family),
                ..
            } => Some(*family),
            _ => None,
        })
        .collect();
    let expected: Vec<GameFamily> = GameFamily::ALL
        .into_iter()
        .filter(|family| Variant::ALL.iter().any(|v| v.family() == *family))
        .collect();
    assert_eq!(headings, expected);
    assert_eq!(items(&rows), Variant::ALL.to_vec());
}

#[test]
fn every_variant_sits_under_the_heading_of_its_family() {
    let rows = rows::build(Catalog::STANDARD, &[], &[], "");
    let mut current = None;
    for row in rows {
        match row {
            Row::Heading {
                heading: Heading::Family(family),
                ..
            } => current = Some(family),
            Row::Heading {
                heading: Heading::Favourites,
                ..
            } => panic!("no favourites were set"),
            Row::Item(variant) => assert_eq!(current, Some(variant.family())),
            Row::Gap => {}
        }
    }
}

#[test]
fn favourites_form_the_first_group_and_leave_their_family() {
    let last = Variant::ALL[Variant::ALL.len() - 1];
    let rows = rows::build(Catalog::STANDARD, &[last], &[], "");
    assert_eq!(
        rows[0],
        Row::Heading {
            heading: Heading::Favourites,
            folded: false,
            count: 1,
        }
    );
    assert_eq!(rows[1], Row::Item(last));
    assert_eq!(items(&rows).len(), Variant::ALL.len());
    assert_eq!(items(&rows).iter().filter(|v| **v == last).count(), 1);
}

#[test]
fn a_catalog_of_two_families_gives_only_them_in_catalog_order() {
    let catalog = Catalog::new(&[GameFamily::TriPeaks, GameFamily::Klondike]);
    let rows = rows::build(catalog, &[], &[], "");
    let headings: Vec<GameFamily> = rows
        .iter()
        .filter_map(|row| match row {
            Row::Heading {
                heading: Heading::Family(family),
                ..
            } => Some(*family),
            _ => None,
        })
        .collect();
    assert_eq!(headings, [GameFamily::TriPeaks, GameFamily::Klondike]);
    assert_eq!(
        items(&rows),
        [
            Variant::TriPeaks,
            Variant::Klondike(DrawCount::One),
            Variant::Klondike(DrawCount::Three),
        ]
    );
}

#[test]
fn popular_games_carry_the_star_in_unicode_and_ascii() {
    for (caps, mode) in [(TRUE_COLOR, GlyphMode::Unicode), (PLAIN, GlyphMode::Ascii)] {
        let star = Glyphs::new(mode).star;
        let mut h = select_with(Vec::new(), caps);
        let text = h.text();
        for variant in Variant::ALL {
            let starred = text.contains(&format!("{star}   {}", label_of(variant)));
            assert_eq!(
                starred,
                family_ui(variant.family()).popular,
                "{variant:?} {mode:?}"
            );
        }
    }
}

#[test]
fn the_f_key_toggles_the_favourite_and_saves_it() {
    let mut h = select_with(Vec::new(), TRUE_COLOR);
    h.press(KeyCode::Down);
    let second = Variant::ALL[1];
    h.type_char('f');
    assert_eq!(h.app.settings().favourites, vec![second]);
    let saved = h.storage.borrow().settings.clone();
    assert!(saved.is_some_and(|s| s.favourites == vec![second]));
    let lines = h.lines();
    let heading = line_index(&lines, &t("menu.favourites"));
    let entry = line_index(&lines, &label_of(second));
    assert!(heading.is_some() && heading < entry);
    assert_eq!(focused_label(&mut h), Some(label_of(second)));
    h.type_char('f');
    assert!(h.app.settings().favourites.is_empty());
    assert!(!h.text().contains(&t("menu.favourites").into_owned()));
}

#[test]
fn a_favourite_is_still_there_after_a_restart() {
    let target = Variant::ALL[Variant::ALL.len() - 1];
    let mut h = select_with(vec![target], TRUE_COLOR);
    assert_eq!(focused_label(&mut h), Some(label_of(target)));
    let lines = h.lines();
    assert!(line_index(&lines, &t("menu.favourites")).is_some());
}

#[test]
fn a_favourite_is_marked_without_colour_and_the_other_games_carry_no_favourite_mark() {
    let mut h = select_with(vec![Variant::ALL[0]], PLAIN);
    let glyphs = Glyphs::new(GlyphMode::Ascii);
    let lines = h.lines();
    let text = lines.join("\n");
    assert!(text.contains(&format!("{} ", glyphs.favourite)));
    let other = label_of(Variant::ALL[1]);
    let line = lines
        .iter()
        .find(|line| line.contains(&other))
        .expect("the game row is drawn");
    assert!(!line.contains(glyphs.favourite), "{line}");
}

#[test]
fn a_click_on_the_marks_toggles_the_favourite_without_starting_the_game() {
    let mut h = select_with(Vec::new(), TRUE_COLOR);
    let variant = Variant::ALL[2];
    let (column, row) = h
        .find(&format!("*   {}", label_of(variant)))
        .unwrap_or_default();
    h.click(column, row);
    assert_eq!(h.app.screen(), Screen::GameSelect);
    assert_eq!(h.app.settings().favourites, vec![variant]);
    let (column, row) = h
        .find(&format!("*   {}", label_of(variant)))
        .unwrap_or_default();
    h.click(column, row);
    assert!(h.app.settings().favourites.is_empty());
}

#[test]
fn a_click_on_the_name_starts_the_game() {
    let mut h = select_with(Vec::new(), TRUE_COLOR);
    let variant = Variant::ALL[2];
    let (column, row) = h
        .find(&format!("*   {}", label_of(variant)))
        .unwrap_or_default();
    h.click(column + 4, row);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.variant()), Some(variant));
}

#[test]
fn waiting_games_carry_the_saved_mark_in_unicode_and_ascii_and_the_legend_names_it() {
    use crate::storage::SavedGame;

    let first = Variant::ALL[0];
    let second = Variant::ALL[2];
    for (caps, mode) in [(TRUE_COLOR, GlyphMode::Unicode), (PLAIN, GlyphMode::Ascii)] {
        let glyphs = Glyphs::new(mode);
        let mut storage = MemoryStorage::new();
        storage.saved.save(&SavedGame {
            id: crate::storage::GameId(1),
            record: oxysol_core::Session::new(first, 5).record(),
            elapsed_ms: 1_000,
            undo_allowed: true,
        });
        storage.saved.save(&SavedGame {
            id: crate::storage::GameId(2),
            record: oxysol_core::Session::new(second, 9).record(),
            elapsed_ms: 2_000,
            undo_allowed: true,
        });
        let mut h = Harness::with(storage, caps, 100, 30);
        h.open_menu_entry("new_game");
        let text = h.text();
        assert!(text.contains(glyphs.saved), "{mode:?}: legend missing mark");
        assert!(
            text.contains(&format!("{} {}", glyphs.saved, label_of(first))),
            "{mode:?}: first waiting game unmarked\n{text}"
        );
        assert!(
            text.contains(&format!("{} {}", glyphs.saved, label_of(second))),
            "{mode:?}: second waiting game unmarked\n{text}"
        );
        let other = label_of(Variant::ALL[1]);
        let other_line = text
            .lines()
            .find(|line| line.contains(&other))
            .expect("unstarted game row");
        assert!(
            !other_line.contains(&format!("{} {other}", glyphs.saved)),
            "{mode:?}: unstarted game marked: {other_line}"
        );
    }
}

#[test]
fn a_click_on_the_waiting_mark_resumes_the_waiting_deal() {
    use crate::storage::SavedGame;

    let first = Variant::ALL[0];
    let mut storage = MemoryStorage::new();
    storage.saved.save(&SavedGame {
        id: crate::storage::GameId(1),
        record: oxysol_core::Session::new(first, 5).record(),
        elapsed_ms: 12_000,
        undo_allowed: true,
    });
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.open_menu_entry("new_game");
    let mark = Glyphs::new(GlyphMode::Unicode).saved;
    let (column, row) = h
        .find(&format!("{mark} {}", label_of(first)))
        .expect("waiting mark on first game");
    h.click(column, row);
    assert_eq!(h.app.screen(), Screen::Board);
    assert_eq!(h.app.board().session().map(|s| s.seed()), Some(5));
}

#[test]
fn footer_shows_resume_for_waiting_games_and_fits_at_100_by_30_in_every_locale() {
    use crate::storage::SavedGame;

    let first = Variant::ALL[0];
    let second = Variant::ALL[1];
    for locale in Locale::offered() {
        set_locale(locale);
        let mut storage = MemoryStorage::new();
        storage.settings = Some(Settings {
            locale,
            ..Settings::for_caps(&TRUE_COLOR)
        });
        storage.saved.save(&SavedGame {
            id: crate::storage::GameId(1),
            record: oxysol_core::Session::new(first, 5).record(),
            elapsed_ms: 12_000,
            undo_allowed: true,
        });
        let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
        h.open_menu_entry("new_game");
        let resume_hint = crate::widgets::controls::keys::labelled("Enter", &t("menu.resume"));
        let play_hint = crate::widgets::controls::keys::labelled("Enter", &t("menu.footer.play"));
        let waiting_line = h.lines().last().cloned().unwrap_or_default();
        assert!(
            waiting_line.contains(&resume_hint),
            "{locale:?}: waiting footer missing {resume_hint:?}: {waiting_line:?}"
        );
        assert!(
            crate::text::columns_of(&waiting_line) <= 100,
            "{locale:?}: footer overflows 100 cols: {waiting_line:?}"
        );

        h.type_char('/');
        for c in label_of(first).chars() {
            h.type_char(c);
        }
        let search_line = h.lines().last().cloned().unwrap_or_default();
        assert!(
            search_line.contains(&resume_hint),
            "{locale:?}: search footer missing {resume_hint:?}: {search_line:?}"
        );
        assert!(
            crate::text::columns_of(&search_line) <= 100,
            "{locale:?}: search footer overflows 100 cols: {search_line:?}"
        );
        h.press(KeyCode::Esc);

        h.press(KeyCode::Down);
        assert_eq!(focused_label(&mut h), Some(label_of(second)));
        let fresh_line = h.lines().last().cloned().unwrap_or_default();
        assert!(
            fresh_line.contains(&play_hint),
            "{locale:?}: non-waiting footer missing {play_hint:?}: {fresh_line:?}"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn every_favourite_round_trips_through_the_settings_file() {
    let settings = Settings {
        favourites: Variant::ALL.to_vec(),
        ..Settings::default()
    };
    let text = toml::to_string(&settings);
    assert!(text.is_ok());
    let back = text.map(|text| toml::from_str::<Settings>(&text));
    assert!(matches!(back, Ok(Ok(ref s)) if *s == settings));
    let old = toml::from_str::<Settings>("volume = 10");
    assert!(matches!(old, Ok(ref s) if s.favourites.is_empty()));
}

#[test]
fn the_menu_fits_at_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        for (caps, mode) in [(TRUE_COLOR, GlyphMode::Unicode), (PLAIN, GlyphMode::Ascii)] {
            let storage = MemoryStorage {
                settings: Some(Settings {
                    locale,
                    favourites: vec![Variant::ALL[0]],
                    ..Settings::for_caps(&caps)
                }),
                ..MemoryStorage::new()
            };
            let mut h = Harness::with(storage, caps, 100, 30);
            set_locale(locale);
            h.press(KeyCode::Enter);
            let text = h.text();
            let glyphs = Glyphs::new(mode);
            let context = format!("{locale:?} {mode:?}");
            assert!(
                text.contains(&t("menu.favourites").into_owned()),
                "{context}"
            );
            let mut seen = text.clone();
            for _ in 0..5 {
                h.press(KeyCode::PageDown);
                seen.push_str(&h.text());
            }
            for family in GameFamily::ALL {
                let key = family_title_key(family);
                assert!(
                    seen.contains(&t(&key).into_owned()),
                    "{context}: {key} is not reachable"
                );
            }
            assert!(
                text.contains(&super::search_tests::closed_search_field()),
                "{context}"
            );
            assert!(text.contains(glyphs.star), "{context}");
            assert!(
                text.contains(&t("menu.footer.play").into_owned()),
                "{context}"
            );
            assert!(
                text.contains(&t("help.action.back").into_owned()),
                "{context}"
            );
        }
    }
    set_locale(Locale::EnUs);
}
