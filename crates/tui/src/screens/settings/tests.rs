use ratatui::crossterm::event::KeyCode;

mod arrows;
mod card_back;
mod card_face;
mod card_size;
mod carry_navigation;
mod clear_history;
mod console_font;
mod cues;
mod custom_theme;
mod dependent_rows;
mod dependent_rows_fit;
mod dependent_rows_quick;
mod export;
mod families;
mod focus;
mod font_rows;
mod footer;
mod game_options;
mod groups;
mod guide;
mod hint_knowledge;
mod hints;
mod interface;
mod key_line_fit;
mod language;
mod list_stays;
mod low_vision;
mod preview;
mod reset;
mod rules_tab;
mod screen;
mod scrollbar;
mod seasons;
mod sections;
mod sound;
mod sound_options;
mod sound_rows;
mod sound_values;
mod styles;
mod table;
mod tabs;
mod timbre_key;
mod unavailable;
mod waste_key;
mod window_size;
mod winnable;
mod wrong_drop;

use super::options::{Field, FontField, SoundField, Step};
use super::tab_fields::{CANONICAL_TABS, canonical_fields};
use super::tabs::Tab;
use super::values::{line, value_text};
use crate::Modal;
use crate::action::Screen;
use crate::app::FontFacts;
use crate::effect::Effect;
use crate::i18n::{Locale, locale, set_locale, t};
use crate::settings::{AuraMode, ColorMode, FullScreen, GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, sound_styles};
use crate::theme::ThemeId;

fn changed(field: Field, settings: &Settings, step: Step) -> Settings {
    super::values::changed(field, settings, step, &sound_styles())
}

fn row(field: Field, settings: &Settings, audio_available: bool) -> String {
    line(
        field,
        settings,
        audio_available,
        &sound_styles(),
        (200, FontFacts::default()),
        None,
    )
}

fn value(field: Field, settings: &Settings) -> String {
    value_text(field, settings, &sound_styles())
}

pub(super) fn line_of(h: &mut Harness, label: &str) -> String {
    h.lines_without_pane()
        .into_iter()
        .find(|line| line.contains(label))
        .map(|line| line.trim_end().to_owned())
        .unwrap_or_default()
}

/// A row's text without the scroll bar or the arrows that frame the value of the focused row, so
/// that its end is the value.
pub(super) fn bare(line: &str) -> &str {
    let line = line
        .trim_end()
        .trim_end_matches(['█', '░', '#', ':'])
        .trim_end();
    let line = ["[♪]", "[■]", "[p]", "[#]"]
        .iter()
        .find_map(|icon| line.strip_suffix(icon))
        .unwrap_or(line)
        .trim_end();
    line.trim_end_matches(['►', '>']).trim_end()
}

/// A window 130 columns wide and as high as the tallest tab needs with its chrome, so every row
/// of any tab is drawn.
pub(super) fn fitting_size() -> (u16, u16) {
    let rows = Tab::ALL
        .into_iter()
        .map(|tab| tab.lines().lines().len())
        .max()
        .unwrap_or_default();
    let lines = u16::try_from(rows).unwrap_or(u16::MAX);
    let height = (lines + super::CHROME_ROWS).max(crate::widgets::too_small::MIN_HEIGHT);
    (130, height)
}

pub(super) fn canonical_tab(field: Field) -> Tab {
    CANONICAL_TABS
        .into_iter()
        .find(|tab| tab.fields().contains(&field))
        .unwrap_or_default()
}

/// Whether `line` draws `field` as the focused row. A nested row carries a two-column indent in
/// its label, so the focus marker need not sit directly against the name.
pub(super) fn is_focused_row(line: &str, field: Field) -> bool {
    let trimmed = line.trim_start();
    let name = t(field.label_key());
    let trimmed = trimmed
        .strip_prefix("• ")
        .or_else(|| trimmed.strip_prefix("* "))
        .unwrap_or(trimmed);
    (trimmed.starts_with("► ") || trimmed.starts_with("> "))
        && trimmed.contains(&format!("{name} ."))
}

/// Every tab in the order in which `Tab` opens them from the first one shown.
pub(super) fn tabs_in_walk_order() -> impl Iterator<Item = Tab> {
    std::iter::successors(Some(Tab::default()), |tab| Some(tab.next())).take(Tab::ALL.len())
}

pub(super) fn switch_to_tab(h: &mut Harness, target: Tab) {
    h.open_settings_tab(target.id());
}

pub(super) fn focus_in_tab(h: &mut Harness, tab: Tab, field: Field) {
    switch_to_tab(h, tab);
    let target = tab
        .fields()
        .iter()
        .position(|candidate| *candidate == field)
        .unwrap_or_default();
    for _ in 0..tab.fields().len() {
        if h.app.settings_focus() == (tab.index(), target) {
            return;
        }
        h.press(KeyCode::Down);
    }
}

fn index_of(field: Field) -> usize {
    canonical_tab(field)
        .fields()
        .iter()
        .position(|row| *row == field)
        .unwrap_or_default()
}

fn open_settings() -> Harness {
    let mut h = Harness::new();
    h.app.apply(Effect::Goto(Screen::Settings));
    assert_eq!(h.app.screen(), Screen::Settings);
    h
}

pub(super) fn goto_settings(h: &mut Harness) {
    h.app.apply(Effect::Goto(Screen::Settings));
    assert_eq!(h.app.screen(), Screen::Settings);
}

/// The rows that only an owned classic Windows console lets the game change; the default test
/// terminal is not one.
pub(super) fn is_console_font_row(field: Field) -> bool {
    matches!(
        field,
        Field::ConsoleFont | Field::Font(FontField::Face | FontField::Size) | Field::WindowSize
    )
}

fn is_style(field: Field) -> bool {
    matches!(
        field,
        Field::FrontStyle | Field::BackStyle | Field::Sound(SoundField::Style)
    )
}

#[test]
fn every_row_with_several_choices_changes_the_settings_when_stepped() {
    let base = Settings::default();
    for field in canonical_fields().filter(|field| !is_style(*field) && !field.is_action()) {
        let step = if field.is_sound_row() {
            Step::Previous
        } else {
            Step::Next
        };
        assert_ne!(changed(field, &base, step), base, "{field:?}");
    }
}

#[test]
fn themes_and_languages_cycle_both_ways() {
    let base = Settings::default();
    let light = changed(Field::Theme, &base, Step::Next);
    assert_eq!(light.theme, ThemeId::Light);
    let high = changed(Field::Theme, &light, Step::Next);
    assert_eq!(high.theme, ThemeId::HighContrast);
    let monokai = changed(Field::Theme, &high, Step::Next);
    assert_eq!(monokai.theme, ThemeId::Monokai);
    let dracula = changed(Field::Theme, &monokai, Step::Next);
    assert_eq!(dracula.theme, ThemeId::Dracula);
    let nord = changed(Field::Theme, &dracula, Step::Next);
    assert_eq!(nord.theme, ThemeId::Nord);
    let gruvbox = changed(Field::Theme, &nord, Step::Next);
    assert_eq!(gruvbox.theme, ThemeId::Gruvbox);
    let snowy = changed(Field::Theme, &gruvbox, Step::Next);
    assert_eq!(snowy.theme, ThemeId::SnowyHolidays);
    let fireworks = changed(Field::Theme, &snowy, Step::Next);
    assert_eq!(fireworks.theme, ThemeId::FireworksEve);
    let tokyo = changed(Field::Theme, &fireworks, Step::Next);
    assert_eq!(tokyo.theme, ThemeId::TokyoNight);
    let miami = changed(Field::Theme, &tokyo, Step::Next);
    assert_eq!(miami.theme, ThemeId::MiamiDay);
    let rio = changed(Field::Theme, &miami, Step::Next);
    assert_eq!(rio.theme, ThemeId::RioByDay);
    let venice = changed(Field::Theme, &rio, Step::Next);
    assert_eq!(venice.theme, ThemeId::VeniceByNight);
    let rose = changed(Field::Theme, &venice, Step::Next);
    assert_eq!(rose.theme, ThemeId::RoseGarden);
    let chocolate = changed(Field::Theme, &rose, Step::Next);
    assert_eq!(chocolate.theme, ThemeId::ChocolateBox);
    assert_eq!(
        changed(Field::Theme, &chocolate, Step::Next).theme,
        ThemeId::Dark
    );
    assert_eq!(
        changed(Field::Theme, &base, Step::Previous).theme,
        ThemeId::ChocolateBox
    );
    let polish = changed(Field::Language, &base, Step::Next);
    assert_eq!(polish.locale, Locale::PlPl);
    assert_eq!(
        changed(Field::Language, &polish, Step::Previous).locale,
        Locale::EnUs
    );
    assert_eq!(
        Some(changed(Field::Language, &base, Step::Previous).locale),
        Locale::offered().last().copied()
    );
}

#[test]
fn the_new_themes_are_remembered_and_an_old_settings_file_still_reads() {
    for (theme, name) in [
        (ThemeId::Nord, "nord"),
        (ThemeId::Gruvbox, "gruvbox"),
        (ThemeId::SnowyHolidays, "snowy_holidays"),
        (ThemeId::FireworksEve, "fireworks_eve"),
        (ThemeId::TokyoNight, "tokyo_night"),
        (ThemeId::MiamiDay, "miami_day"),
        (ThemeId::RioByDay, "rio_by_day"),
        (ThemeId::VeniceByNight, "venice_by_night"),
        (ThemeId::RoseGarden, "rose_garden"),
        (ThemeId::ChocolateBox, "chocolate_box"),
    ] {
        let settings = Settings {
            theme,
            ..Settings::default()
        };
        let text = toml::to_string(&settings).unwrap_or_default();
        assert!(text.contains(&format!("theme = \"{name}\"")), "{text}");
        let read = toml::from_str::<Settings>(&text);
        assert!(matches!(read, Ok(ref back) if *back == settings), "{text}");
    }
    let old = toml::from_str::<Settings>("theme = \"dracula\"\nvolume = 10");
    assert!(
        matches!(old, Ok(ref s) if s.theme == ThemeId::Dracula && s.audio.master == 10),
        "{old:?}"
    );
}

#[test]
fn glyph_and_color_modes_cycle() {
    let base = Settings::default();
    assert_eq!(base.glyph_mode, GlyphMode::Unicode);
    assert_eq!(
        changed(Field::Glyphs, &base, Step::Next).glyph_mode,
        GlyphMode::Ascii
    );
    assert_eq!(
        changed(Field::Glyphs, &base, Step::Previous).glyph_mode,
        GlyphMode::Font
    );
    let ascii = changed(Field::Glyphs, &base, Step::Next);
    assert_eq!(
        changed(Field::Glyphs, &ascii, Step::Next).glyph_mode,
        GlyphMode::Font
    );
    let font = changed(Field::Glyphs, &ascii, Step::Next);
    assert_eq!(
        changed(Field::Glyphs, &font, Step::Next).glyph_mode,
        GlyphMode::Unicode
    );
    assert_eq!(base.color_mode, ColorMode::Auto);
    assert_eq!(
        changed(Field::Colors, &base, Step::Next).color_mode,
        ColorMode::Ansi16
    );
    assert_eq!(
        changed(Field::Colors, &base, Step::Previous).color_mode,
        ColorMode::TrueColor
    );
}

#[test]
fn the_full_screen_row_cycles_auto_on_off_in_the_display_group() {
    let base = Settings::default();
    assert_eq!(base.full_screen, FullScreen::Auto);
    let on = changed(Field::FullScreen, &base, Step::Next);
    assert_eq!(on.full_screen, FullScreen::On);
    let off = changed(Field::FullScreen, &on, Step::Next);
    assert_eq!(off.full_screen, FullScreen::Off);
    assert_eq!(
        changed(Field::FullScreen, &off, Step::Next).full_screen,
        FullScreen::Auto
    );
    assert_eq!(
        changed(Field::FullScreen, &base, Step::Previous).full_screen,
        FullScreen::Off
    );
    assert_eq!(value(Field::FullScreen, &base), "Auto");
    assert_eq!(value(Field::FullScreen, &on), "On");
    assert!(row(Field::FullScreen, &off, true).starts_with("Full screen"));
    assert!(Tab::Display.fields().contains(&Field::FullScreen));
}

#[test]
fn the_aura_row_cycles_between_full_and_focus_only() {
    let base = Settings::default();
    let aura = Field::Aid(crate::settings::Aid::Aura);
    let focus = changed(aura, &base, Step::Next);
    assert_eq!(focus.aura, AuraMode::FocusOnly);
    assert_eq!(changed(aura, &focus, Step::Next).aura, AuraMode::Full);
    assert_eq!(value(aura, &focus), "Focus only");
    assert_eq!(value(aura, &base), "Everything");
}

#[test]
fn every_row_changes_by_keyboard_and_reaches_storage() {
    for tab in CANONICAL_TABS {
        for (index, field) in tab
            .fields()
            .iter()
            .enumerate()
            .filter(|(_, field)| !is_console_font_row(**field) && !field.is_action())
        {
            let mut storage = MemoryStorage::new();
            if tab == Tab::Sound && *field != Field::Sound(SoundField::GAME_MUSIC) {
                let mut settings = Settings::default();
                settings.audio.game_music.enabled = true;
                storage.settings = Some(settings);
            }
            let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
            goto_settings(&mut h);
            switch_to_tab(&mut h, tab);
            for _ in 0..index {
                h.press(KeyCode::Down);
            }
            let before = h.app.settings().clone();
            let step = if field.has_switch() {
                h.press(KeyCode::Left);
                Step::Previous
            } else {
                h.press(KeyCode::Enter);
                Step::Next
            };
            let expected = changed(*field, &before, step);
            assert_eq!(h.app.settings(), &expected, "{tab:?} {field:?}");
            let saved = h.storage.borrow().settings.clone();
            assert_eq!(saved, Some(expected), "{tab:?} {field:?}");
        }
    }
}

#[test]
fn left_and_right_step_the_focused_row() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Language);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().locale, Locale::PlPl);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.locale),
        Some(Locale::PlPl)
    );
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().locale, Locale::EnUs);
}

#[test]
fn a_theme_change_is_shown_at_once() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    h.press(KeyCode::Right);
    assert_eq!(h.app.settings().theme, ThemeId::Light);
    assert!(bare(&line_of(&mut h, "Theme")).ends_with("Light"));
}

#[test]
fn a_language_change_switches_the_locale_at_once() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Language);
    h.press(KeyCode::Right);
    assert_eq!(locale(), Locale::PlPl);
    let expected = Locale::PlPl.own_name();
    assert!(bare(&line_of(&mut h, &t("settings.row.language"))).ends_with(expected));
    set_locale(Locale::EnUs);
}

#[cfg(feature = "dev")]
#[test]
fn the_dev_snapshot_reports_the_tab_ids() {
    let mut h = open_settings();
    let ids = [
        "display", "cards", "sound", "popular", "gameplay", "rules", "seasons", "system",
    ];
    for (tab, id) in Tab::ALL.into_iter().zip(ids) {
        switch_to_tab(&mut h, tab);
        assert_eq!(h.app.snapshot().mode.as_deref(), Some(id), "{tab:?}");
    }
}

#[test]
fn a_save_with_the_hidden_row_keeps_it_and_opens_the_five_tabs() {
    let mut storage = MemoryStorage::new();
    storage.settings = Some(Settings {
        reduced_motion: true,
        ..Settings::default()
    });
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    goto_settings(&mut h);
    assert!(h.app.settings().reduced_motion);
    for tab in Tab::ALL {
        switch_to_tab(&mut h, tab);
        assert!(
            h.text().contains(&format!("[{}]", t(tab.label_key()))),
            "{tab:?}"
        );
    }
}

#[test]
fn escape_returns_to_the_main_menu() {
    let mut h = Harness::new();
    h.open_menu_entry("settings");
    assert_eq!(h.app.screen(), Screen::Settings);
    h.press(KeyCode::Esc);
    assert_eq!(h.app.screen(), Screen::MainMenu);
}

#[test]
fn the_focused_row_is_marked_without_color() {
    let mut h = open_settings();
    assert!(h.text().contains("► Theme"));
    let mut ascii = Harness::with(MemoryStorage::new(), PLAIN, 120, 40);
    goto_settings(&mut ascii);
    let text = ascii.text();
    assert!(text.contains("> Theme"));
    assert!(text.is_ascii());
}

#[test]
fn a_storage_failure_alerts_and_the_setting_holds_for_the_session() {
    let failing = MemoryStorage {
        failing: true,
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(failing, TRUE_COLOR, 120, 40);
    assert_eq!(
        h.app.modal(),
        Some(&Modal::alert("common.error.settings_load"))
    );
    h.press(KeyCode::Enter);
    assert_eq!(h.app.modal(), Some(&Modal::alert("common.error.resume")));
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    goto_settings(&mut h);
    focus_in_tab(&mut h, Tab::Popular, Field::Language);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().locale, Locale::PlPl);
    assert_eq!(h.app.modal(), Some(&Modal::alert("common.error.storage")));
    assert_eq!(h.app.screen(), Screen::Settings);
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().theme, ThemeId::Light);
    assert!(h.app.modal().is_none());
}

#[test]
fn a_settings_write_failure_alerts_once_and_again_after_a_successful_write() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Language);
    h.storage.borrow_mut().failing = true;
    h.press(KeyCode::Enter);
    assert_eq!(h.app.modal(), Some(&Modal::alert("common.error.storage")));
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    h.storage.borrow_mut().failing = false;
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    h.storage.borrow_mut().failing = true;
    h.press(KeyCode::Enter);
    assert_eq!(h.app.modal(), Some(&Modal::alert("common.error.storage")));
}

#[test]
fn the_focused_row_is_explained_in_the_description_line() {
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Popular, Field::Language);
    assert!(h.text().contains(&*t("settings.desc.language")));
    focus_in_tab(&mut h, Tab::Popular, Field::Theme);
    assert!(h.text().contains(&*t("settings.desc.theme")));
    assert!(!h.text().contains(&*t("settings.desc.language")));
}

#[test]
fn a_click_on_a_row_reaches_the_settings_through_the_app() {
    let mut h = open_settings();
    let label = h.find("Theme").expect("Theme row");
    h.click(label.0, label.1);
    assert_eq!(h.app.settings().theme, ThemeId::Dark);
    let value = h.find(&t("settings.theme.dark")).expect("Dark value");
    h.click(value.0, value.1);
    assert_eq!(h.app.settings().theme, ThemeId::Light);
    assert_eq!(
        h.storage.borrow().settings.as_ref().map(|s| s.theme),
        Some(ThemeId::Light)
    );
}
