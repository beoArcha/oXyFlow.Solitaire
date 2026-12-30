//! First-start low-vision banner on the main menu: shown once when not yet offered, both answers
//! saved, keyboard and mouse navigation, non-colour focus, and 9-locale fit at 100 x 30 / 130 x 40.

use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use crate::i18n::{Locale, set_locale, t};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR};
use crate::theme::ThemeId;
use crate::widgets::controls::keys::labelled;

fn keyed_word(key: &str, word_key: &str) -> String {
    labelled(key, &t(word_key))
}

fn button(key: &str, word_key: &str) -> String {
    format!("[ {} ]", keyed_word(key, word_key))
}

fn focused_button(key: &str, word_key: &str) -> String {
    format!("► {} ◄", keyed_word(key, word_key))
}

#[test]
fn banner_is_shown_once_with_no_modal_and_old_settings_show_it() {
    let mut fresh = Harness::new();
    assert!(fresh.app.modal().is_none());
    let prompt = t("menu.low_vision.prompt").into_owned();
    assert!(fresh.text().contains(&prompt));
    assert!(fresh.text().contains(&button("y", "menu.low_vision.yes")));
    assert!(
        fresh
            .text()
            .contains(&button("n", "menu.low_vision.not_now"))
    );

    let old: Settings = toml::from_str("volume = 40").unwrap_or_default();
    assert!(!old.low_vision_offered);
    let mut from_old = Harness::with(
        MemoryStorage {
            settings: Some(old),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        120,
        40,
    );
    assert!(from_old.app.modal().is_none());
    assert!(from_old.text().contains(&prompt));
}

#[test]
fn keyboard_focuses_banner_without_colour_and_yes_turns_low_vision_on_and_saves() {
    let mut h = Harness::new();
    h.press(KeyCode::Right);
    let yes_text = focused_button("y", "menu.low_vision.yes");
    let (col, row) = h.find(&yes_text).expect("focused Yes button has ►");
    let cell = &h.terminal.backend().buffer()[(col + 2, row)];
    assert!(cell.modifier.contains(Modifier::REVERSED));
    assert!(cell.modifier.contains(Modifier::BOLD));

    h.press(KeyCode::Right);
    let not_now_text = focused_button("n", "menu.low_vision.not_now");
    assert!(h.text().contains(&not_now_text));

    h.press(KeyCode::Left);
    assert!(h.text().contains(&yes_text));
    h.press(KeyCode::Enter);

    assert!(h.app.settings().low_vision);
    assert!(h.app.settings().low_vision_offered);
    assert_eq!(h.app.settings().theme, ThemeId::HighContrast);
    let saved = h.storage.borrow().settings.clone().expect("settings saved");
    assert!(saved.low_vision);
    assert!(saved.low_vision_offered);
    assert!(!h.text().contains(&*t("menu.low_vision.prompt")));
}

#[test]
fn keyboard_not_now_keeps_low_vision_off_and_saves() {
    let mut h = Harness::new();
    h.press(KeyCode::Right);
    h.press(KeyCode::Tab);
    h.type_char(' ');

    assert!(!h.app.settings().low_vision);
    assert!(h.app.settings().low_vision_offered);
    let saved = h.storage.borrow().settings.clone().expect("settings saved");
    assert!(!saved.low_vision);
    assert!(saved.low_vision_offered);
    assert!(!h.text().contains(&*t("menu.low_vision.prompt")));
}

#[test]
fn mouse_clicks_on_yes_and_not_now_save_and_dismiss_the_banner() {
    let mut yes = Harness::new();
    let (col, row) = yes
        .find(&button("y", "menu.low_vision.yes"))
        .expect("Yes button");
    yes.click(col + 1, row);
    assert!(yes.app.settings().low_vision);
    assert!(yes.app.settings().low_vision_offered);
    assert!(
        yes.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| s.low_vision && s.low_vision_offered)
    );
    assert!(!yes.text().contains(&*t("menu.low_vision.prompt")));

    let mut no = Harness::new();
    let (col, row) = no
        .find(&button("n", "menu.low_vision.not_now"))
        .expect("Not now button");
    no.click(col + 1, row);
    assert!(!no.app.settings().low_vision);
    assert!(no.app.settings().low_vision_offered);
    assert!(
        no.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|s| !s.low_vision && s.low_vision_offered)
    );
    assert!(!no.text().contains(&*t("menu.low_vision.prompt")));
}

#[test]
fn banner_fits_at_both_reference_sizes_across_all_nine_locales_and_ascii() {
    for locale in Locale::ALL {
        set_locale(locale);
        for (caps, width, height) in [
            (TRUE_COLOR, 100, 30),
            (TRUE_COLOR, 130, 40),
            (PLAIN, 100, 30),
        ] {
            let mut h = Harness::with(
                MemoryStorage {
                    settings: Some(Settings {
                        locale,
                        ..Settings::for_caps(&caps)
                    }),
                    ..MemoryStorage::default()
                },
                caps,
                width,
                height,
            );
            let text = h.text();
            if !caps.unicode {
                assert!(
                    caps.unicode || locale != Locale::EnUs || text.is_ascii(),
                    "{locale:?} ASCII"
                );
                assert!(
                    text.chars().all(|ch| !matches!(
                        ch,
                        '┌' | '─'
                            | '┐'
                            | '│'
                            | '└'
                            | '┘'
                            | '►'
                            | '◄'
                            | '▼'
                            | '▲'
                            | '▀'
                            | '▄'
                            | '█'
                    )),
                    "{locale:?} box-drawing in ASCII mode"
                );
            }
            assert!(
                text.contains(&*t("menu.low_vision.prompt")),
                "{locale:?} {width}x{height}: missing prompt"
            );
            assert!(
                text.contains(&*t("menu.low_vision.yes")),
                "{locale:?} {width}x{height}: missing yes"
            );
            assert!(
                text.contains(&*t("menu.low_vision.not_now")),
                "{locale:?} {width}x{height}: missing not_now"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn banner_is_reachable_by_down_tab_and_shift_tab_and_esc_leaves_it() {
    let mut h = Harness::new();
    let yes_focused = focused_button("y", "menu.low_vision.yes");
    let not_now_focused = focused_button("n", "menu.low_vision.not_now");

    for _ in 0..7 {
        h.press(KeyCode::Down);
    }
    h.press(KeyCode::Down);
    assert!(h.text().contains(&yes_focused));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(!h.text().contains(&yes_focused));
    assert!(!h.text().contains(&not_now_focused));

    h.press(KeyCode::Tab);
    assert!(h.text().contains(&yes_focused));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&not_now_focused));
    h.press(KeyCode::Tab);
    assert!(!h.text().contains(&yes_focused));
    assert!(!h.text().contains(&not_now_focused));

    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&not_now_focused));
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&yes_focused));
    h.press(KeyCode::BackTab);
    assert!(!h.text().contains(&yes_focused));
    assert!(h.text().contains("► Quit"));
}

#[test]
fn answering_the_banner_shows_the_whole_notice_and_the_keys_in_every_locale() {
    for locale in Locale::ALL {
        set_locale(locale);
        for (key, word_key, notice_key) in [
            (
                "y",
                "menu.low_vision.yes",
                "menu.low_vision.accepted_notice",
            ),
            (
                "n",
                "menu.low_vision.not_now",
                "menu.low_vision.declined_notice",
            ),
        ] {
            let mut h = Harness::with(
                MemoryStorage {
                    settings: Some(Settings {
                        locale,
                        ..Settings::for_caps(&TRUE_COLOR)
                    }),
                    ..MemoryStorage::default()
                },
                TRUE_COLOR,
                100,
                30,
            );
            let (col, row) = h
                .find(&button(key, word_key))
                .unwrap_or_else(|| panic!("{locale:?}: missing {word_key}"));
            h.click(col + 1, row);
            let notice = t(notice_key).into_owned();
            assert!(
                h.text().contains(&notice),
                "{locale:?}: expected notice {notice:?} in {}",
                h.text()
            );
            let keys = h.lines().last().cloned().unwrap_or_default();
            assert!(keys.contains(t("help.action.quit").as_ref()), "{keys}");
        }
    }
    set_locale(Locale::EnUs);
}

fn banner_at(locale: Locale, not_now: bool) -> Harness {
    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(Settings {
                locale,
                ..Settings::for_caps(&TRUE_COLOR)
            }),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        100,
        30,
    );
    h.press(KeyCode::Tab);
    if not_now {
        h.press(KeyCode::Tab);
    }
    h
}

fn observed(h: &mut Harness) -> String {
    let text = h.text();
    format!(
        "{:?}|{:?}|{}|{}|{text}",
        h.app.screen(),
        h.app.modal(),
        h.app.settings().low_vision,
        h.app.settings().low_vision_offered,
    )
}

#[test]
fn banner_footer_names_select_and_back_and_clicks_match_keys_on_both_buttons() {
    for locale in Locale::offered() {
        set_locale(locale);
        let yes = labelled("Enter", &t("menu.low_vision.yes"));
        let refuse = labelled("Enter", &t("menu.low_vision.not_now"));
        let tab = labelled("Tab", &t("menu.footer.language"));
        let back = labelled("Esc", &t("help.action.back"));
        let help = labelled("?", &t("help.action.help"));
        let quit = t("help.action.quit").into_owned();
        let open = t("menu.footer.open").into_owned();

        for (not_now, buttons) in [
            (
                false,
                vec![
                    (KeyCode::Enter, &yes),
                    (KeyCode::Esc, &back),
                    (KeyCode::Char('?'), &help),
                ],
            ),
            (
                true,
                vec![
                    (KeyCode::Enter, &refuse),
                    (KeyCode::Tab, &tab),
                    (KeyCode::Esc, &back),
                    (KeyCode::Char('?'), &help),
                ],
            ),
        ] {
            let mut probe = banner_at(locale, not_now);
            let footer = probe.lines().last().cloned().unwrap_or_default();
            assert!(!footer.contains(&quit), "{locale:?} {not_now}: {footer:?}");
            assert!(!footer.contains(&open), "{locale:?} {not_now}: {footer:?}");
            assert_eq!(
                footer.contains(&tab),
                not_now,
                "{locale:?} {not_now}: {footer:?}"
            );
            for (key, label) in buttons {
                assert!(
                    footer.contains(label.as_str()),
                    "{locale:?} {not_now}: missing {label:?} in {footer:?}"
                );
                let mut by_key = banner_at(locale, not_now);
                let mut by_click = banner_at(locale, not_now);
                let Some((col, row)) = by_click.find(label) else {
                    panic!("{locale:?} {not_now}: {label:?} not found");
                };
                by_key.press(key);
                by_click.click(col + 1, row);
                assert_eq!(
                    observed(&mut by_click),
                    observed(&mut by_key),
                    "{locale:?} {not_now}: clicking {label:?} differed from {key:?}"
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_y_and_n_keys_answer_the_low_vision_offer_from_the_items_and_the_banner() {
    set_locale(Locale::EnUs);
    for (key, on) in [('y', true), ('n', false)] {
        let mut h = Harness::new();
        h.type_char(key);
        assert_eq!(h.app.settings().low_vision, on);
        assert!(h.app.settings().low_vision_offered);
        assert!(!h.text().contains(&*t("menu.low_vision.prompt")));

        let mut focused = Harness::new();
        focused.press(KeyCode::Tab);
        focused.type_char(key);
        assert_eq!(focused.app.settings().low_vision, on);
        assert!(focused.app.settings().low_vision_offered);
        assert!(!focused.text().contains(&*t("menu.low_vision.prompt")));
    }
}

#[test]
fn every_locale_shows_the_key_of_both_low_vision_buttons() {
    for locale in Locale::offered() {
        set_locale(locale);
        let mut h = Harness::with(
            MemoryStorage {
                settings: Some(Settings {
                    locale,
                    ..Settings::for_caps(&TRUE_COLOR)
                }),
                ..MemoryStorage::default()
            },
            TRUE_COLOR,
            100,
            30,
        );
        let text = h.text();
        for (key, word_key) in [
            ("y", "menu.low_vision.yes"),
            ("n", "menu.low_vision.not_now"),
        ] {
            let expected = button(key, word_key);
            assert!(
                text.contains(&expected),
                "{locale:?}: {expected:?} in {text}"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_offer_is_not_made_when_the_theme_is_high_contrast_already() {
    set_locale(Locale::EnUs);
    let settings = Settings {
        theme: ThemeId::HighContrast,
        low_vision_offered: false,
        ..Settings::for_caps(&TRUE_COLOR)
    };
    let mut h = Harness::with(
        MemoryStorage {
            settings: Some(settings),
            ..MemoryStorage::default()
        },
        TRUE_COLOR,
        100,
        30,
    );
    assert!(!h.text().contains(&*t("menu.low_vision.prompt")));
    assert!(!h.app.settings().low_vision_offered);
    assert!(!h.app.settings().low_vision);
    assert!(h.text().contains("New game"));
}
