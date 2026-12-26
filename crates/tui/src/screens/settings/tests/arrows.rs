use super::super::options::{Field, Step};
use super::super::tabs::Tab;
use super::super::values::line;
use super::{changed, focus_in_tab, goto_settings, open_settings, value};
use crate::app::FontFacts;
use crate::i18n::{Locale, set_locale};
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, sound_styles};

fn strip_mark(line: &str) -> &str {
    let trimmed = line.trim_start();
    trimmed
        .strip_prefix("• ")
        .or_else(|| trimmed.strip_prefix("* "))
        .unwrap_or(trimmed)
}

/// The cells of the two arrows of the focused row: the first `◄` and the last `►` on a row line.
fn arrow_cells(h: &mut Harness) -> Option<((u16, u16), (u16, u16))> {
    let lines = h.lines();
    let row = lines
        .iter()
        .position(|line| strip_mark(line).starts_with('►') && line.contains('◄'))?;
    let chars: Vec<char> = lines.get(row)?.chars().collect();
    let left = chars.iter().position(|c| *c == '◄')?;
    let right = chars.iter().rposition(|c| *c == '►')?;
    Some((
        (u16::try_from(left).ok()?, u16::try_from(row).ok()?),
        (u16::try_from(right).ok()?, u16::try_from(row).ok()?),
    ))
}

/// The `◄` arrows in the rows list (excluding the tab bar and footer).
fn arrows_in_list(h: &mut Harness) -> usize {
    h.lines_without_pane()
        .iter()
        .filter(|line| strip_mark(line).starts_with('►') && line.contains('◄'))
        .count()
}

#[test]
fn only_the_focused_row_shows_its_value_between_arrows() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Language);
    let language = format!("◄ {} ►", value(Field::Language, h.app.settings()));
    assert!(h.text().contains(&language), "{}", h.text());
    assert_eq!(arrows_in_list(&mut h), 1);
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    let theme = format!("◄ {} ►", value(Field::Theme, h.app.settings()));
    assert!(h.text().contains(&theme), "{}", h.text());
    assert_eq!(arrows_in_list(&mut h), 1);
}

#[test]
fn the_values_line_up_with_and_without_arrows() {
    let settings = Settings::default();
    let sounds = sound_styles();
    let facts = (200, FontFacts::default());
    let plain = line(Field::Theme, &settings, true, &sounds, facts, None);
    let framed = line(
        Field::Theme,
        &settings,
        true,
        &sounds,
        facts,
        Some(("◄", "►")),
    );
    let shown = value(Field::Theme, &settings);
    let column = |text: &str| text.find(&shown).map(|at| text[..at].chars().count());
    assert_eq!(column(&plain), column(&framed), "{plain:?} / {framed:?}");
    assert!(framed.ends_with(&format!("{shown} ►")), "{framed}");
    assert!(!plain.contains('◄'));
}

#[test]
fn a_click_on_the_left_arrow_steps_back_and_one_on_the_right_arrow_forward() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);

    let before = h.app.settings().clone();
    let (left, _) = arrow_cells(&mut h).unwrap_or_default();
    h.click(left.0, left.1);
    assert_eq!(
        h.app.settings().theme,
        changed(Field::Theme, &before, Step::Previous).theme
    );

    let before = h.app.settings().clone();
    let (_, right) = arrow_cells(&mut h).unwrap_or_default();
    h.click(right.0, right.1);
    assert_eq!(
        h.app.settings().theme,
        changed(Field::Theme, &before, Step::Next).theme
    );
}

#[test]
fn a_click_on_an_arrow_of_an_indented_row_steps_that_row() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(130, 40);
    focus_in_tab(&mut h, Tab::Cards, Field::AuraColour);
    let lines = h.lines();
    let focused = lines
        .iter()
        .find(|line| line.trim_start().starts_with("► "))
        .expect("focused row");
    assert!(
        focused.trim_start().starts_with("►   "),
        "two-column indent missing: {focused}"
    );
    let before = h.app.settings().clone();
    let (_, right) = arrow_cells(&mut h).expect("indented row arrows");
    h.click(right.0, right.1);
    assert_eq!(
        h.app.settings().aura_colour,
        changed(Field::AuraColour, &before, Step::Next).aura_colour
    );
}

#[test]
fn ascii_arrows_are_angle_brackets() {
    let mut h = Harness::with(MemoryStorage::new(), PLAIN, 120, 40);
    goto_settings(&mut h);
    let text = h.text();
    assert!(text.is_ascii());
    assert!(text.contains("< "), "{text}");
    assert!(text.contains(" >"), "{text}");
}
