//! The Wrong drop row of Gameplay: both values by keyboard and mouse, saved at once, and its texts
//! at 100 x 30 in every language.

use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, line_of, open_settings, switch_to_tab};
use crate::i18n::{Locale, set_locale, t};
use crate::screens::Effect;
use crate::settings::{Settings, WrongDrop};

fn without_space(text: &str) -> String {
    text.split_whitespace().collect()
}

#[test]
fn the_wrong_drop_row_steps_by_key_and_mouse_and_is_saved() {
    let mut h = open_settings();
    h.resize(130, 40);
    switch_to_tab(&mut h, Tab::Gameplay);
    let label = t("settings.row.wrong_drop").into_owned();
    assert!(bare(&line_of(&mut h, &label)).ends_with(&*t("settings.wrong_drop.back")));

    focus_in_tab(&mut h, Tab::Gameplay, Field::WrongDrop);
    assert_eq!(h.app.settings().wrong_drop, WrongDrop::Back);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().wrong_drop, WrongDrop::StayInHand);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.wrong_drop),
        Some(WrongDrop::StayInHand),
        "saved at once"
    );
    assert!(bare(&line_of(&mut h, &label)).ends_with(&*t("settings.wrong_drop.stay_in_hand")));
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().wrong_drop, WrongDrop::Back);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().wrong_drop, WrongDrop::StayInHand);

    let (column, row) = h.find(&label).expect("the wrong drop row is drawn");
    h.click(column + 1, row);
    assert_eq!(
        h.app.settings().wrong_drop,
        WrongDrop::StayInHand,
        "a click on the name only focuses"
    );
    let line = h.lines_without_pane()[usize::from(row)].clone();
    let value_col = u16::try_from(
        line[..line
            .rfind(&*t("settings.wrong_drop.stay_in_hand"))
            .expect("value")]
            .chars()
            .count(),
    )
    .expect("column fits u16");
    h.click(value_col, row);
    assert_eq!(
        h.app.settings().wrong_drop,
        WrongDrop::Back,
        "a click on the value steps it forward"
    );
}

#[test]
fn the_wrong_drop_texts_exist_and_fit_at_100_by_30_in_every_language() {
    let mut h = open_settings();
    h.resize(100, 30);
    for locale in Locale::ALL {
        set_locale(locale);
        for key in [
            "settings.row.wrong_drop",
            "settings.desc.wrong_drop",
            "settings.wrong_drop.back",
            "settings.wrong_drop.stay_in_hand",
        ] {
            assert_ne!(t(key), key, "{locale:?} {key}");
        }
        let settings = Settings {
            locale,
            ..h.app.settings().clone()
        };
        h.app.apply(Effect::Apply(settings));
        focus_in_tab(&mut h, Tab::Gameplay, Field::WrongDrop);
        let description = without_space(&t("settings.desc.wrong_drop"));
        assert!(
            without_space(&h.text()).contains(&description),
            "{locale:?} at 100x30: {}",
            h.text()
        );
        assert!(
            h.text().contains(&*t("settings.row.wrong_drop")),
            "{locale:?} row missing: {}",
            h.text()
        );
        assert!(
            h.text().contains(&*t("settings.wrong_drop.back")),
            "{locale:?} value missing: {}",
            h.text()
        );
    }
    set_locale(Locale::EnUs);
}
