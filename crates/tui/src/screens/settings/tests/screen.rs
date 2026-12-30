use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::{bare, changed, fitting_size};
use crate::action::{Nav, SettingsInput};
use crate::audio::{AudioStatus, StyleInfo};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::effect::Effect;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::screens::settings::SettingsScreen;
use crate::screens::settings::options::{Field, SoundField, Step};
use crate::screens::settings::tab_fields::{CANONICAL_TABS, canonical_fields};
use crate::screens::settings::tabs::Tab;
use crate::settings::{Aid, Settings};
use crate::test_support::{TRUE_COLOR, lines_without_pane, music_off, sound_styles};
use crate::theme::Theme;
use crate::view::ViewCtx;

struct Fixture {
    theme: Theme,
    glyphs: Glyphs,
    settings: Settings,
    caps: TerminalCaps,
    sound_styles: Vec<StyleInfo>,
}

impl Fixture {
    fn new(settings: Settings, caps: TerminalCaps) -> Self {
        Self {
            theme: Theme::new(settings.theme, ColorDepth::TrueColor),
            glyphs: Glyphs::new(settings.glyph_mode),
            settings,
            caps,
            sound_styles: sound_styles(),
        }
    }

    fn ctx(&self, audio_status: AudioStatus) -> ViewCtx<'_> {
        ViewCtx {
            theme: &self.theme,
            glyphs: &self.glyphs,
            settings: &self.settings,
            caps: &self.caps,
            audio_status,
            sound_styles: &self.sound_styles,
            saved: None,
            waiting_games: &[],
            pointer: None,
            now: Instant::now(),
            font: crate::app::FontFacts::default(),
            notice: None,
            latest_achievement: None,
            playing_sample: None,
            keys_covered: false,
        }
    }
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn click(column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

fn act(screen: &mut SettingsScreen, ctx: &ViewCtx<'_>, action: Nav) -> Effect {
    screen.handle(&key(KeyCode::Null), Some(SettingsInput::Nav(action)), ctx)
}

fn switch_screen_tab(screen: &mut SettingsScreen, ctx: &ViewCtx<'_>, target: Tab) {
    for _ in 0..Tab::ALL.len() {
        if screen.focus_place().0 == target.index() {
            return;
        }
        act(screen, ctx, Nav::FocusNext);
    }
}

/// Draws the screen in a window wide enough for the preview pane beside the list and high enough for
/// the tallest tab.
fn render(screen: &mut SettingsScreen, ctx: &ViewCtx<'_>) -> Vec<String> {
    let (width, height) = fitting_size();
    let mut terminal =
        Terminal::new(TestBackend::new(width, height)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| screen.draw(frame, frame.area(), ctx))
        .unwrap_or_else(|never| match never {});
    lines_without_pane(terminal.backend().buffer(), ctx.theme)
}

fn position_of(lines: &[String], needle: &str) -> Option<(u16, u16)> {
    lines.iter().enumerate().find_map(|(row, text)| {
        let byte = text.find(needle)?;
        let column = text[..byte].chars().count();
        Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
    })
}

fn row_label(field: Field) -> String {
    format!("{} .", t(field.label_key()))
}

fn row_at(lines: &[String], field: Field) -> (u16, u16) {
    let found = position_of(lines, &row_label(field));
    assert!(found.is_some(), "row {field:?} is not drawn");
    found.unwrap_or_default()
}

fn row_at_in_tab(lines: &[String], tab: Tab, field: Field) -> (u16, u16) {
    let needle = row_label(field);
    let occurrence = tab
        .fields()
        .iter()
        .take_while(|candidate| **candidate != field)
        .filter(|candidate| row_label(**candidate) == needle)
        .count();
    let found = lines
        .iter()
        .enumerate()
        .filter_map(|(row, text)| {
            let byte = text.find(&needle)?;
            let column = text[..byte].chars().count();
            Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
        })
        .nth(occurrence);
    assert!(found.is_some(), "row {field:?} is not drawn");
    found.unwrap_or_default()
}

#[test]
fn a_click_on_the_name_only_focuses_and_on_the_value_changes_forward() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::Ready);
    let mut screen = SettingsScreen::new();
    let lines = render(&mut screen, &ctx);
    let (name_col, row) = row_at(&lines, Field::Theme);
    assert_eq!(
        screen.handle_mouse(&click(name_col, row), &ctx),
        Effect::None
    );
    let value_col = row_value_column(&lines, row);
    let effect = screen.handle_mouse(&click(value_col, row), &ctx);
    assert_eq!(
        effect,
        Effect::Apply(changed(Field::Theme, &fixture.settings, Step::Next))
    );
}

#[test]
fn every_row_changes_by_clicking_its_value() {
    for tab in CANONICAL_TABS {
        for field in tab.fields().iter().copied().filter(|field| {
            !super::is_console_font_row(*field) && !field.is_action() && !field.has_switch()
        }) {
            let mut settings = Settings::default();
            if matches!(
                field,
                Field::Sound(SoundField::Genre(..) | SoundField::FadesOnWin)
            ) {
                settings.audio.game_music.enabled = true;
            }
            let local_fixture = Fixture::new(settings.clone(), TRUE_COLOR);
            let local_ctx = local_fixture.ctx(AudioStatus::Ready);
            let mut screen = SettingsScreen::new();
            switch_screen_tab(&mut screen, &local_ctx, tab);
            let lines = render(&mut screen, &local_ctx);
            let (_, row) = row_at_in_tab(&lines, tab, field);
            let column = row_value_column(&lines, row);
            let effect = screen.handle_mouse(&click(column, row), &local_ctx);
            let next = changed(field, &settings, Step::Next);
            assert_eq!(effect, Effect::Apply(next), "{tab:?} {field:?}");
        }
    }
}

fn row_value_column(lines: &[String], row: u16) -> u16 {
    let line = &lines[usize::from(row)];
    let leader = line.find(" .").expect("row has dot leaders");
    let after = line[leader + 1..]
        .trim_start_matches('.')
        .trim_start()
        .trim_start_matches(['◄', '<'])
        .trim_start();
    let offset = line.len() - after.len();
    u16::try_from(line[..offset].chars().count()).expect("row fits u16")
}

#[test]
fn sound_rows_do_nothing_without_audio() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::NoDevice);
    let mut screen = SettingsScreen::new();
    switch_screen_tab(&mut screen, &ctx, Tab::Sound);
    let lines = render(&mut screen, &ctx);
    assert!(
        lines
            .iter()
            .any(|text| text.contains("no working audio device"))
    );
    let mut clicked = SettingsScreen::new();
    switch_screen_tab(&mut clicked, &ctx, Tab::Sound);
    let click_lines = render(&mut clicked, &ctx);
    let (column, row) = row_at(&click_lines, Field::Sound(SoundField::GAME_MUSIC));
    assert_eq!(
        clicked.handle_mouse(&click(column, row), &ctx),
        Effect::None
    );
    let sound_style = Tab::Sound
        .fields()
        .iter()
        .position(|field| *field == Field::Sound(SoundField::Style))
        .unwrap_or_default();
    for _ in 0..sound_style {
        act(&mut screen, &ctx, Nav::Down);
    }
    assert_eq!(act(&mut screen, &ctx, Nav::Select), Effect::None);
    assert_eq!(act(&mut screen, &ctx, Nav::Right), Effect::None);
    switch_screen_tab(&mut screen, &ctx, Tab::Gameplay);
    assert_eq!(
        act(&mut screen, &ctx, Nav::Select),
        Effect::Apply(changed(
            Field::Aid(Aid::AutoFinish),
            &fixture.settings,
            Step::Next
        ))
    );
}

fn focus_popular_sound_row(screen: &mut SettingsScreen, ctx: &ViewCtx<'_>) {
    let sound_index = Tab::Popular
        .fields()
        .iter()
        .position(|field| *field == Field::Sound(SoundField::MASTER))
        .unwrap_or_default();
    for _ in 0..sound_index {
        act(screen, ctx, Nav::Down);
    }
}

#[test]
fn the_reason_names_a_remote_session() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::RemoteSession);
    let mut screen = SettingsScreen::new();
    focus_popular_sound_row(&mut screen, &ctx);
    let lines = render(&mut screen, &ctx);
    assert!(lines.iter().any(|text| text.contains("remote session")));
}

#[test]
fn a_build_without_sound_says_sound_is_not_included() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::NotBuilt);
    let mut screen = SettingsScreen::new();
    focus_popular_sound_row(&mut screen, &ctx);
    let lines = render(&mut screen, &ctx);
    assert!(
        lines
            .iter()
            .any(|text| text.contains("Sound is not included in this build."))
    );
    assert!(!lines.iter().any(|text| text.contains("audio device")));
}

#[test]
fn sound_unavailable_line_shows_on_tabs_with_sound_rows_only() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::NoDevice);
    let mut screen = SettingsScreen::new();
    let reason = t("settings.audio.no_device").into_owned();
    let popular = render(&mut screen, &ctx);
    assert_eq!(
        popular.iter().filter(|text| text.contains(&reason)).count(),
        1,
        "Popular shows the sound reason once even on Theme: {popular:?}"
    );
    for tab in [
        Tab::Display,
        Tab::Cards,
        Tab::Gameplay,
        Tab::Rules,
        Tab::System,
    ] {
        switch_screen_tab(&mut screen, &ctx, tab);
        let lines = render(&mut screen, &ctx);
        assert!(
            !lines.iter().any(|text| text.contains(&reason)),
            "{tab:?} shows the sound reason: {lines:?}"
        );
    }
}

#[test]
fn the_sound_unavailable_line_shows_on_a_sound_row() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::NoDevice);
    let mut screen = SettingsScreen::new();
    focus_popular_sound_row(&mut screen, &ctx);
    let lines = render(&mut screen, &ctx);
    let reason = t("settings.audio.no_device").into_owned();
    assert!(
        lines.iter().any(|text| text.contains(&reason)),
        "Sound row hides the sound reason: {lines:?}"
    );
}

#[test]
fn the_reason_is_not_drawn_while_sound_is_available() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let mut screen = SettingsScreen::new();
    let lines = render(&mut screen, &fixture.ctx(AudioStatus::Ready));
    assert!(!lines.iter().any(|text| text.contains("Sound is")));
}

#[test]
fn unavailable_rows_state_the_reason_once_without_repeating_the_tag() {
    let fixture = Fixture::new(music_off(), TRUE_COLOR);
    let mut screen = SettingsScreen::new();
    let ctx = fixture.ctx(AudioStatus::NoDevice);
    switch_screen_tab(&mut screen, &ctx, Tab::Sound);
    let lines = render(&mut screen, &ctx);
    let reason = t("settings.audio.no_device").into_owned();
    assert_eq!(
        lines.iter().filter(|text| text.contains(&reason)).count(),
        1
    );
    assert!(
        !lines.iter().any(|text| text.contains("(unavailable)")),
        "unavailable tag should not be repeated on every Sound row: {lines:?}"
    );
    switch_screen_tab(&mut screen, &ctx, Tab::Popular);
    let lines = render(&mut screen, &ctx);
    assert!(
        lines
            .iter()
            .any(|text| { text.contains("Language") && bare(text).ends_with("English (US)") })
    );
    assert!(
        !lines
            .iter()
            .any(|text| text.contains("Language") && text.contains("(unavailable)"))
    );
}

#[test]
fn every_row_is_drawn_in_both_locales() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::Ready);
    let mut seen = Vec::new();
    for tab in CANONICAL_TABS {
        let mut screen = SettingsScreen::new();
        switch_screen_tab(&mut screen, &ctx, tab);
        let lines = render(&mut screen, &ctx);
        for field in tab.fields() {
            row_at(&lines, *field);
            seen.push(*field);
        }
    }
    assert_eq!(seen.len(), canonical_fields().count());
    set_locale(Locale::PlPl);
    let polish = Settings {
        locale: Locale::PlPl,
        ..Settings::default()
    };
    let fixture = Fixture::new(polish, TRUE_COLOR);
    let mut screen = SettingsScreen::new();
    let lines = render(&mut screen, &fixture.ctx(AudioStatus::Ready));
    let label = t("settings.row.language").into_owned();
    let value = Locale::PlPl.own_name();
    assert!(
        lines
            .iter()
            .any(|text| { text.contains(&label) && bare(text).ends_with(value) })
    );
    set_locale(Locale::EnUs);
}

fn value_column(line: &str) -> Option<usize> {
    let chars: Vec<char> = line.chars().collect();
    let dots = chars.iter().position(|c| *c == '.')?;
    let run_end = dots + chars[dots..].iter().position(|c| *c != '.')?;
    Some(run_end + 1)
}

#[test]
fn the_values_start_in_one_column_across_all_tabs() {
    let fixture = Fixture::new(Settings::default(), TRUE_COLOR);
    let ctx = fixture.ctx(AudioStatus::Ready);
    for tab in Tab::ALL {
        let mut screen = SettingsScreen::new();
        switch_screen_tab(&mut screen, &ctx, tab);
        let lines = render(&mut screen, &ctx);
        let columns: Vec<Option<usize>> = tab
            .fields()
            .iter()
            .filter(|field| !field.is_action())
            .map(|field| value_column(&lines[usize::from(row_at(&lines, *field).1)]))
            .collect();
        assert!(columns.iter().all(Option::is_some), "{tab:?}: {columns:?}");
        let first = columns.first().copied().flatten();
        assert!(
            columns.iter().all(|column| *column == first),
            "{tab:?}: {columns:?}"
        );
    }
}
