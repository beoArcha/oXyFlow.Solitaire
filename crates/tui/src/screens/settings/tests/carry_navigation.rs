//! The While carrying row of Gameplay: both values by keyboard and mouse, saved at once, reset to
//! default, and its texts at 100 x 30 in every language.

use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::{CarryNavigation, Settings};

fn without_space(text: &str) -> String {
    text.split_whitespace().collect()
}

#[test]
fn the_carry_navigation_row_steps_by_key_and_mouse_and_is_saved() {
    let mut h = open_settings();
    h.resize(130, 40);
    switch_to_tab(&mut h, Tab::Gameplay);
    let label = t("settings.row.carry_navigation").into_owned();
    assert!(
        bare(&line_of(&mut h, &label)).ends_with(&*t("settings.carry_navigation.targets_only"))
    );

    focus_in_tab(&mut h, Tab::Gameplay, Field::CarryNavigation);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::TargetsOnly
    );
    h.press(KeyCode::Enter);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::EveryPile
    );
    assert_eq!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .map(|s| s.carry_navigation),
        Some(CarryNavigation::EveryPile),
        "saved at once"
    );
    assert!(bare(&line_of(&mut h, &label)).ends_with(&*t("settings.carry_navigation.every_pile")));
    h.press(KeyCode::Left);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::TargetsOnly
    );
    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::EveryPile
    );

    let (column, row) = h.find(&label).expect("the carry navigation row is drawn");
    h.click(column + 1, row);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::EveryPile,
        "a click on the name only focuses"
    );
    let line = h.lines_without_pane()[usize::from(row)].clone();
    let value_col = u16::try_from(
        line[..line
            .rfind(&*t("settings.carry_navigation.every_pile"))
            .expect("value")]
            .chars()
            .count(),
    )
    .expect("column fits u16");
    h.click(value_col, row);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::TargetsOnly,
        "a click on the value steps it forward"
    );

    h.press(KeyCode::Right);
    assert_eq!(
        h.app.settings().carry_navigation,
        CarryNavigation::EveryPile
    );
    let reset = h.app.settings().reset(&crate::test_support::TRUE_COLOR);
    assert_eq!(reset.carry_navigation, CarryNavigation::TargetsOnly);
}

#[test]
fn the_carry_navigation_texts_exist_and_fit_at_100_by_30_in_every_language() {
    let mut h = open_settings();
    h.resize(100, 30);
    for locale in Locale::ALL {
        set_locale(locale);
        for key in [
            "settings.row.carry_navigation",
            "settings.desc.carry_navigation",
            "settings.carry_navigation.targets_only",
            "settings.carry_navigation.every_pile",
        ] {
            assert_ne!(t(key), key, "{locale:?} {key}");
        }
        let settings = Settings {
            locale,
            ..h.app.settings().clone()
        };
        h.app.apply(Effect::Apply(settings));
        focus_in_tab(&mut h, Tab::Gameplay, Field::CarryNavigation);
        let description = without_space(&t("settings.desc.carry_navigation"));
        assert!(
            without_space(&h.text()).contains(&description),
            "{locale:?} at 100x30: {}",
            h.text()
        );
        assert!(
            h.text().contains(&*t("settings.row.carry_navigation")),
            "{locale:?} row missing: {}",
            h.text()
        );
        assert!(
            h.text()
                .contains(&*t("settings.carry_navigation.targets_only")),
            "{locale:?} value missing: {}",
            h.text()
        );
    }
    set_locale(Locale::EnUs);
}
