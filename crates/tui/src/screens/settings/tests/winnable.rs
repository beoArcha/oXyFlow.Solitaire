use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, goto_settings, line_of, open_settings, switch_to_tab};
use crate::app::Screen;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::screens::Effect;
use crate::settings::Settings;

fn switch_line(on: bool) -> String {
    let on_word = t("settings.value.on").into_owned();
    let off_word = t("settings.value.off").into_owned();
    let (on_shown, off_shown) = if on {
        (format!("[{on_word}]"), format!(" {off_word} "))
    } else {
        (format!(" {on_word} "), format!("[{off_word}]"))
    };
    let label = tf(
        "menu.switch_label",
        &[("label", &t("settings.row.winnable_only")), ("key", "w")],
    );
    format!("{label} {on_shown}  {off_shown}").trim().to_owned()
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_winnable_row_steps_by_key_and_click_and_saves_at_once() {
    let mut h = open_settings();
    h.resize(140, 46);
    switch_to_tab(&mut h, Tab::Gameplay);
    let label = t("settings.row.winnable_only").into_owned();
    assert!(bare(&line_of(&mut h, &label)).ends_with(&*t("settings.value.off")));
    focus_in_tab(&mut h, Tab::Gameplay, Field::WinnableOnly);
    h.press(KeyCode::Enter);
    assert!(h.app.settings().winnable_only);
    assert!(bare(&line_of(&mut h, &label)).ends_with(&*t("settings.value.on")));
    assert!(
        h.storage
            .borrow()
            .settings
            .as_ref()
            .is_some_and(|settings| settings.winnable_only),
        "saved at once, without a preview"
    );
    h.press(KeyCode::Left);
    assert!(!h.app.settings().winnable_only);
    let (column, row) = h
        .lines_without_pane()
        .iter()
        .position(|line| line.contains(&label))
        .map(|row| {
            let line = &h.lines_without_pane()[row];
            (
                u16::try_from(line.find(&label).unwrap_or_default()).unwrap_or_default(),
                u16::try_from(row).unwrap_or_default(),
            )
        })
        .unwrap_or_default();
    h.click(column + 1, row);
    assert!(h.app.settings().winnable_only, "click on the row steps it");
}

#[test]
fn the_winnable_row_is_explained_in_the_description_in_every_locale_at_100_by_30() {
    let mut h = open_settings();
    h.resize(100, 30);
    for locale in Locale::offered() {
        let settings = Settings {
            locale,
            ..h.app.settings().clone()
        };
        h.app.apply(Effect::Apply(settings));
        focus_in_tab(&mut h, Tab::Gameplay, Field::WinnableOnly);
        let description = normalized(&t("settings.desc.winnable_only"));
        assert!(
            normalized(&h.text()).contains(&description),
            "{locale:?} at 100x30: {}",
            h.text()
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_winnable_texts_cover_every_rule_option_and_default_curated_deals() {
    set_locale(Locale::EnUs);
    for key in [
        "settings.desc.klondike_passes",
        "settings.desc.klondike_empty_column",
        "settings.desc.spider_deal",
        "settings.desc.freecell_cells",
        "settings.desc.golf_wrap",
        "settings.desc.golf_king_stops",
        "settings.desc.tripeaks_wrap",
    ] {
        let text = t(key);
        assert!(
            text.contains("winnable search works with every rule option"),
            "{key}: {text}"
        );
        assert!(!text.contains("has the winnable search"), "{key}: {text}");
    }
    let winnable = t("settings.desc.winnable_only");
    assert!(
        winnable.contains("every rule option")
            && winnable.contains("curated deals keep the default rules"),
        "{winnable}"
    );
    assert!(
        !winnable.contains("changed rules") && !winnable.contains("none has it"),
        "{winnable}"
    );
    let hint = t("menu.winnable.options_hint");
    assert!(hint.contains("every rule option"), "{hint}");
    assert!(!hint.contains("changed rules"), "{hint}");
    set_locale(Locale::EnUs);
}

#[test]
fn the_winnable_value_is_shared_between_settings_and_the_game_selection() {
    let mut h = open_settings();
    h.resize(140, 46);
    focus_in_tab(&mut h, Tab::Gameplay, Field::WinnableOnly);
    h.press(KeyCode::Enter);
    assert!(h.app.settings().winnable_only);
    h.app.apply(Effect::Goto(Screen::GameSelect));
    assert_eq!(h.app.screen(), Screen::GameSelect);
    let shown = switch_line(true);
    assert!(h.text().contains(&shown), "{shown:?} in {}", h.text());
    h.type_char('w');
    assert!(!h.app.settings().winnable_only);
    goto_settings(&mut h);
    switch_to_tab(&mut h, Tab::Gameplay);
    let label = t("settings.row.winnable_only").into_owned();
    assert!(
        bare(&line_of(&mut h, &label)).ends_with(&*t("settings.value.off")),
        "{}",
        h.text()
    );
}
