use ratatui::crossterm::event::KeyCode;

use super::super::options::Field;
use super::super::tabs::Tab;
use super::{bare, focus_in_tab, goto_settings, line_of, open_settings, switch_to_tab};
use crate::action::{GameSelectCommand, Screen};
use crate::effect::Effect;
use crate::i18n::{Locale, set_locale, t};
use crate::settings::Settings;
use crate::widgets::controls::keys::keyed;

fn switch_line(on: bool) -> String {
    let on_word = t("settings.value.on").into_owned();
    let off_word = t("settings.value.off").into_owned();
    let mark = crate::glyphs::Glyphs::new(crate::settings::GlyphMode::Unicode).selected;
    let (on_shown, off_shown) = if on {
        (format!("{mark} {on_word}"), format!("  {off_word}"))
    } else {
        (format!("  {on_word}"), format!("{mark} {off_word}"))
    };
    let label = keyed(
        GameSelectCommand::ToggleWinnable,
        &t("settings.row.winnable_only"),
    );
    format!("{label}  {on_shown}  {off_shown}")
        .trim_end()
        .to_owned()
}

fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_winnable_row_steps_by_key_and_click_and_saves_at_once() {
    let mut h = open_settings();
    h.resize(140, 46);
    switch_to_tab(&mut h, Tab::Rules);
    let label = t("settings.row.winnable_only").into_owned();
    assert!(bare(&line_of(&mut h, &label)).ends_with(&*t("settings.value.off")));
    focus_in_tab(&mut h, Tab::Rules, Field::WinnableOnly);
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
    assert!(
        !h.app.settings().winnable_only,
        "click on name only focuses"
    );
    let line = &h.lines_without_pane()[usize::from(row)];
    let right_col = u16::try_from(
        line[..line.rfind('►').expect("right arrow")]
            .chars()
            .count(),
    )
    .expect("right col");
    h.click(right_col, row);
    assert!(h.app.settings().winnable_only, "click on value steps it");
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
        focus_in_tab(&mut h, Tab::Rules, Field::WinnableOnly);
        let description =
            normalized(&Field::WinnableOnly.describe(crate::app::FontFacts::default()));
        assert!(
            crate::test_support::contains_wrapped(&h.text(), &description),
            "{locale:?} at 100x30: {}",
            h.text()
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_winnable_value_is_shared_between_settings_and_the_game_selection() {
    let mut h = open_settings();
    h.resize(140, 46);
    focus_in_tab(&mut h, Tab::Rules, Field::WinnableOnly);
    h.press(KeyCode::Enter);
    assert!(h.app.settings().winnable_only);
    h.app.apply(Effect::Goto(Screen::GameSelect));
    assert_eq!(h.app.screen(), Screen::GameSelect);
    let shown = switch_line(true);
    assert!(h.text().contains(&shown), "{shown:?} in {}", h.text());
    h.type_char('w');
    assert!(!h.app.settings().winnable_only);
    goto_settings(&mut h);
    switch_to_tab(&mut h, Tab::Rules);
    let label = t("settings.row.winnable_only").into_owned();
    assert!(
        bare(&line_of(&mut h, &label)).ends_with(&*t("settings.value.off")),
        "{}",
        h.text()
    );
}
