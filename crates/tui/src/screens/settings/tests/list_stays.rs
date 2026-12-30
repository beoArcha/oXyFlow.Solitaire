//! The settings list stays in place (O-148): the label column follows the active tab, the list
//! width is the widest value every row can take, the low-contrast note lives on the reason line
//! within 100 columns, and the preview stands beside the Cards list at 100 by 30 where it fits.

use std::time::Instant;

use ratatui::crossterm::event::KeyCode;

use super::super::options::{Field, SoundField, Step};
use super::super::tabs::Tab;
use super::super::view::list_width;
use super::{changed, focus_in_tab, open_settings, switch_to_tab};
use crate::audio::AudioStatus;
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t, tf};
use crate::settings::{Settings, TableColour};
use crate::test_support::{Harness, TRUE_COLOR, sound_styles};
use crate::theme::table::{felt_in, hex};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;

fn width_for(settings: &Settings, tab: Tab) -> u16 {
    let theme = Theme::new(settings.theme, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let styles = sound_styles();
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings,
        caps: &TRUE_COLOR,
        audio_status: AudioStatus::Ready,
        sound_styles: &styles,
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    list_width(tab, tab.lines(), 100, None, None, &ctx)
}

#[test]
fn list_width_stays_the_same_along_every_rows_orbit() {
    set_locale(Locale::EnUs);

    let base = Settings::default();
    for tab in Tab::ALL {
        let expected = width_for(&base, tab);
        for field in tab.fields().iter().copied() {
            let mut seen = vec![base.clone()];
            let mut current = base.clone();
            loop {
                let next = changed(field, &current, Step::Next);
                if seen.contains(&next) {
                    break;
                }
                assert_eq!(
                    width_for(&next, tab),
                    expected,
                    "{tab:?} after stepping {field:?}"
                );
                seen.push(next.clone());
                current = next;
            }
        }
    }
}

fn enabled_settings() -> Settings {
    let mut settings = Settings::default();
    settings.audio.game_music.enabled = true;
    settings
}

fn list_rows(h: &mut crate::test_support::Harness) -> Vec<String> {
    h.lines_without_pane()
        .into_iter()
        .filter(|line| line.contains(" .."))
        .collect()
}

fn list_left(h: &mut crate::test_support::Harness) -> usize {
    list_rows(h)
        .iter()
        .map(|line| {
            line.chars()
                .take_while(|ch| matches!(*ch, ' ' | '•' | '*'))
                .count()
        })
        .min()
        .unwrap_or_default()
}

fn pane_title_column(h: &mut crate::test_support::Harness) -> Option<usize> {
    let title = t("settings.pane.title").into_owned();
    h.lines().iter().find_map(|line| {
        let byte = line.find(&title)?;
        Some(line[..byte].chars().count())
    })
}

#[test]
fn stepping_every_row_by_keyboard_leaves_the_list_where_it_was() {
    let mut h = open_settings();
    h.app
        .apply(crate::effect::Effect::Apply(enabled_settings()));
    h.resize(100, 30);

    for tab in Tab::ALL {
        switch_to_tab(&mut h, tab);
        for field in tab
            .fields()
            .iter()
            .copied()
            .filter(|f| !f.is_action() && *f != Field::Language)
        {
            focus_in_tab(&mut h, tab, field);
            let before = (list_left(&mut h), pane_title_column(&mut h));
            let mut previous = h.app.settings().clone();
            for _ in 0..16 {
                h.press(KeyCode::Right);
                let now = (list_left(&mut h), pane_title_column(&mut h));
                assert_eq!(now, before, "{tab:?} {field:?} moved the list");
                let current = h.app.settings().clone();
                if current == previous {
                    break;
                }
                previous = current;
            }
            answer_graphics_check(&mut h);
        }
    }
}

/// Answers the graphics check that the glyph row opens, so the walk reaches the next tab.
fn answer_graphics_check(h: &mut Harness) {
    if h.app.modal().is_some() {
        h.press(KeyCode::Enter);
    }
}

#[test]
fn blocking_the_rows_below_leaves_the_list_where_it_was() {
    let mut h = open_settings();
    h.app
        .apply(crate::effect::Effect::Apply(enabled_settings()));
    h.resize(100, 30);
    switch_to_tab(&mut h, Tab::Sound);
    focus_in_tab(&mut h, Tab::Sound, Field::Sound(SoundField::GAME_MUSIC));

    let before = list_left(&mut h);
    h.press(KeyCode::Enter);
    assert_eq!(
        list_left(&mut h),
        before,
        "turning Music off moved the list"
    );
    h.press(KeyCode::Enter);
    assert_eq!(list_left(&mut h), before, "turning Music on moved the list");
}

#[test]
fn the_value_column_is_the_longest_label_of_the_active_tab() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(130, 40);

    for tab in Tab::ALL {
        switch_to_tab(&mut h, tab);
        let widest_label = tab
            .fields()
            .iter()
            .map(|field| t(field.label_key()).chars().count() + field.indent())
            .max()
            .unwrap_or_default();
        let rows = list_rows(&mut h);
        assert!(!rows.is_empty(), "{tab:?} drew no list rows");
        let left = rows
            .iter()
            .map(|line| line.chars().take_while(|ch| *ch == ' ').count())
            .min()
            .unwrap_or_default();
        for row in &rows {
            let chars: Vec<char> = row.chars().collect();
            let dot_start = chars.iter().position(|ch| *ch == '.').unwrap_or_default();
            let dots = chars[dot_start..]
                .iter()
                .take_while(|ch| **ch == '.')
                .count();
            let framed_start = dot_start + dots + 1;
            assert_eq!(framed_start, left + widest_label + 6, "{tab:?} row {row:?}");
        }
    }
}

#[test]
fn the_reason_line_shows_the_low_contrast_note_and_the_passing_shade() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(100, 30);
    h.app.apply(crate::effect::Effect::Apply(Settings {
        theme: ThemeId::Light,
        ..Settings::default()
    }));
    switch_to_tab(&mut h, Tab::Cards);
    focus_in_tab(&mut h, Tab::Cards, Field::TableColour);

    let mut found = false;
    for _ in 0..TableColour::ALL.len() {
        let settings = h.app.settings().clone();
        let choice = felt_in(settings.theme, None, settings.table_colour);
        if choice.shifted {
            let expected = tf(
                "settings.table.reason",
                &[("shade", &hex(choice.swatch.rgb))],
            );
            let text = h.text();
            assert!(
                text.contains(&*expected),
                "reason line misses {expected:?}:\n{text}"
            );
            found = true;
            break;
        }
        h.press(KeyCode::Right);
    }
    assert!(found, "no shifted table colour in the cycle");
}

#[test]
fn the_table_reason_fits_100_columns_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let text = tf("settings.table.reason", &[("shade", "#000000")]);
        assert!(
            text.chars().count() <= 100,
            "{}: {} columns: {text}",
            locale.id(),
            text.chars().count()
        );
    }
    set_locale(Locale::EnUs);
}

fn cards_preview_place(h: &mut crate::test_support::Harness) -> (bool, bool) {
    let lines = h.lines();
    let list_rows: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.contains(" .."))
        .map(|(index, _)| index)
        .collect();
    let title = t("settings.pane.title").into_owned();
    let hidden = t("settings.pane.hidden").into_owned();
    let last = list_rows.last().copied().unwrap_or_default();
    let beside = lines
        .iter()
        .enumerate()
        .any(|(index, line)| line.contains(&title) && index <= last);
    let declared_hidden = lines.iter().any(|line| line.contains(&hidden));
    (beside, declared_hidden)
}

#[test]
fn the_preview_stands_beside_the_cards_list_at_100_by_30_in_en_us() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    h.resize(100, 30);
    switch_to_tab(&mut h, Tab::Cards);

    let (beside, declared_hidden) = cards_preview_place(&mut h);
    assert!(beside, "no side preview at 100 by 30 in en-US");
    assert!(!declared_hidden, "hidden note shows beside a drawn preview");
}

fn preview_beside_at_100_by_30(settings: &Settings) -> bool {
    let list = width_for(settings, Tab::Cards);
    let plan = super::super::plan::plan(
        100,
        30 - super::super::CHROME_ROWS,
        list,
        Tab::Cards.lines().lines().len(),
    );
    matches!(plan.pane, super::super::plan::Pane::Side { .. })
}

#[test]
fn at_100_by_30_the_cards_preview_stands_beside_where_it_fits_in_every_locale() {
    let mut h = open_settings();
    h.resize(100, 30);
    for locale in Locale::offered() {
        set_locale(locale);
        let settings = Settings {
            locale,
            ..Settings::default()
        };
        h.app.apply(crate::effect::Effect::Apply(settings.clone()));
        switch_to_tab(&mut h, Tab::Cards);

        let (beside, declared_hidden) = cards_preview_place(&mut h);
        assert_eq!(
            beside,
            preview_beside_at_100_by_30(&settings),
            "{}: beside={beside} hidden={declared_hidden}",
            locale.id()
        );
        assert_eq!(
            declared_hidden,
            !beside,
            "{}: beside={beside} hidden={declared_hidden}",
            locale.id()
        );
        let last = Tab::Cards
            .fields()
            .last()
            .copied()
            .unwrap_or(Field::ClearHistory);
        let label = t(last.label_key()).into_owned();
        assert!(
            h.lines().iter().any(|line| line.contains(&label)),
            "{}: last Cards row is cut",
            locale.id()
        );
    }
    set_locale(Locale::EnUs);
}
