//! Scrollbar drag/last-blocked scrolling, unavailable rows, and 80x24 / 100x30 locale fit for
//! dependent rows.

use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use super::super::dependencies::is_blocked;
use super::super::list::{first_shown, nearest_visible, repair_focus, step_reachable};
use super::super::options::{Field, SoundField};
use super::super::tab_fields::Section;
use super::super::tab_lines::TabLines;
use super::super::tabs::{Tab, tab_keys};
use super::super::view::{ListView, draw_list};
use super::{is_focused_row, tabs_in_walk_order};
use crate::action::{Nav, SettingsInput};
use crate::app::FontFacts;
use crate::audio::{AudioStatus, MusicGenre, StyleInfo};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::screens::settings::SettingsScreen;
use crate::settings::{AuraStyle, Settings};
use crate::test_support::{PLAIN, TRUE_COLOR, sound_styles};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::slider::TRACK_WIDTH;
use crate::widgets::sound_row::SoundRow;

const SHORT_HEIGHT: u16 = 16;

fn buffer_lines(terminal: &Terminal<TestBackend>) -> Vec<String> {
    crate::test_support::buffer_lines(terminal.backend().buffer())
}

fn draw_screen(screen: &mut SettingsScreen, ctx: &ViewCtx<'_>, w: u16, h: u16) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap_or_else(|never| match never {});
    term.draw(|frame| screen.draw(frame, frame.area(), ctx))
        .unwrap_or_else(|never| match never {});
    buffer_lines(&term)
}

pub(super) fn make_ctx<'a>(
    theme: &'a Theme,
    glyphs: &'a Glyphs,
    settings: &'a Settings,
    audio_status: AudioStatus,
    sound_styles: &'a [StyleInfo],
) -> ViewCtx<'a> {
    ViewCtx {
        theme,
        glyphs,
        settings,
        caps: &TRUE_COLOR,
        audio_status,
        sound_styles,
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    }
}

pub(super) fn tab_screen(tab: Tab, ctx: &ViewCtx<'_>) -> SettingsScreen {
    let mut screen = SettingsScreen::new();
    let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    for _ in tab_keys(Tab::default().index(), tab.index()) {
        screen.handle(&null, Some(SettingsInput::Nav(Nav::FocusNext)), ctx);
    }
    screen
}

fn check_description(
    locale: Locale,
    tab: Tab,
    field: Field,
    styles: &[StyleInfo],
    (columns, rows): (u16, u16),
) {
    let mut settings = Settings {
        locale,
        ..Settings::default()
    };
    settings.audio.enabled = true;
    settings.audio.game_music.enabled = true;
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = make_ctx(&theme, &glyphs, &settings, AudioStatus::Ready, styles);
    let mut screen = tab_screen(tab, &ctx);
    let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    let steps = tab
        .fields()
        .iter()
        .position(|candidate| *candidate == field)
        .expect("field in tab");
    for _ in 0..steps {
        screen.handle(&null, Some(SettingsInput::Nav(Nav::Down)), &ctx);
    }
    let lines = draw_screen(&mut screen, &ctx, columns, rows);
    assert!(
        lines.iter().any(|l| is_focused_row(l, field)),
        "{locale:?} {field:?} not focused"
    );
    let expected = field.describe(ctx.font);
    let joined: String = lines.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
    assert!(
        crate::test_support::contains_wrapped(&joined, &expected),
        "{locale:?} {field:?} missing {expected:?} at {columns}x{rows}"
    );
}

fn check_blocked_fit_100x30(locale: Locale, caps: TerminalCaps, styles: &[StyleInfo]) {
    let mut settings = Settings {
        locale,
        aura_style: AuraStyle::MarksOnly,
        ..Settings::for_caps(&caps)
    };
    settings.audio.enabled = false;
    let theme = Theme::new(settings.theme, caps.color);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &caps,
        audio_status: AudioStatus::Ready,
        sound_styles: styles,
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut screen = SettingsScreen::new();
    let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    for tab in tabs_in_walk_order() {
        let lines = draw_screen(&mut screen, &ctx, 100, 30);
        assert!(lines.len() <= 30, "{locale:?} {tab:?}");
        assert!(
            lines.iter().all(|l| crate::text::width(l) <= 100),
            "{locale:?} {tab:?}"
        );
        screen.handle(&null, Some(SettingsInput::Nav(Nav::FocusNext)), &ctx);
    }
}

#[test]
fn scrollbar_drag_and_last_blocked_rows_keep_reachable_focus_and_show_tail() {
    assert_eq!(step_reachable(5, 1, true, |i| i < 2), 0);
    assert_eq!(step_reachable(5, 0, false, |i| i < 2), 1);
    assert_eq!(repair_focus(5, 4, |i| i < 2), 1);
    assert_eq!(first_shown(10, (4, 4), 5, 0, 4), 4);
    assert_eq!(nearest_visible(15, 4, 6, 14, |i| i == 0 || i >= 12), 0);

    let mut sound_off = Settings::default();
    sound_off.audio.enabled = false;
    let lines = TabLines::new(vec![Section {
        heading: None,
        fields: vec![
            Field::Sound(SoundField::MASTER),
            Field::Sound(SoundField::Style),
            Field::Sound(SoundField::GAME_MUSIC),
            Field::Sound(SoundField::MENU_MUSIC),
            Field::Sound(SoundField::Genre(MusicGenre::Jazz)),
        ],
    }]);
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(sound_off.glyph_mode);
    let styles = sound_styles();
    let ctx = make_ctx(&theme, &glyphs, &sound_off, AudioStatus::Ready, &styles);
    let offset = first_shown(lines.lines().len(), (0, 0), 3, 0, 0);
    let mut sound_rows: [SoundRow; 5] = Default::default();
    let mut term = Terminal::new(TestBackend::new(80, 3)).unwrap_or_else(|never| match never {});
    term.draw(|frame| {
        draw_list(
            frame,
            Rect::new(0, 0, 80, 3),
            ListView {
                lines: &lines,
                focus: 0,
                first_shown: offset,
                columns: 80,
                track_width: TRACK_WIDTH,
                typed: None,
                on_sound_tab: false,
                other_pane_focused: false,
                board_scale: None,
            },
            &mut sound_rows,
            &ctx,
        );
    })
    .unwrap_or_else(|never| match never {});
    let tail_text = buffer_lines(&term).join("\n");
    assert!(tail_text.contains(&*t(Field::Sound(SoundField::MASTER).label_key())));
    assert!(tail_text.contains(&*t(Field::Sound(SoundField::Style).label_key())));
    assert!(tail_text.contains(&*t(Field::Sound(SoundField::GAME_MUSIC).label_key())));

    let mut screen = tab_screen(Tab::Sound, &ctx);
    let lines = draw_screen(&mut screen, &ctx, 100, SHORT_HEIGHT);
    let bar_x = lines
        .iter()
        .find_map(|line| line.find('█').map(|b| line[..b].chars().count()))
        .and_then(|c| u16::try_from(c).ok())
        .expect("scrollbar");
    let thumb_y = lines
        .iter()
        .position(|line| line.contains('█'))
        .and_then(|r| u16::try_from(r).ok())
        .expect("thumb");
    for (kind, row) in [
        (MouseEventKind::Down(MouseButton::Left), thumb_y),
        (MouseEventKind::Drag(MouseButton::Left), thumb_y + 2),
    ] {
        screen.handle_mouse(
            &MouseEvent {
                kind,
                column: bar_x,
                row,
                modifiers: KeyModifiers::NONE,
            },
            &ctx,
        );
    }
    let after_lines = draw_screen(&mut screen, &ctx, 100, SHORT_HEIGHT);
    let focused_row = Tab::Sound
        .fields()
        .iter()
        .copied()
        .find(|f| after_lines.iter().any(|l| is_focused_row(l, *f)))
        .expect("reachable focused row");
    assert!(!is_blocked(focused_row, &ctx));
}

#[test]
fn unavailable_rows_and_sound_rows_without_device_stay_reachable_and_omit_edit_footer() {
    let mut sound_off = Settings::default();
    sound_off.audio.enabled = false;
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(sound_off.glyph_mode);
    let styles = sound_styles();
    let ctx = make_ctx(&theme, &glyphs, &sound_off, AudioStatus::NoDevice, &styles);
    let mut screen = tab_screen(Tab::Sound, &ctx);
    let down = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    for field in Tab::Sound.fields() {
        let lines = draw_screen(&mut screen, &ctx, 100, 30);
        assert!(
            lines.iter().any(|l| is_focused_row(l, *field)),
            "unreachable without device: {field:?}"
        );
        let footer = lines.last().cloned().unwrap_or_default();
        if field.is_audio() {
            assert!(!footer.contains("Left/Right"), "{field:?}: {footer}");
            assert!(!footer.contains("Enter"), "{field:?}: {footer}");
        }
        screen.handle(&down, Some(SettingsInput::Nav(Nav::Down)), &ctx);
    }
}

#[test]
fn changed_descriptions_and_settings_fit_80x24_and_100x30_in_every_locale() {
    let styles = sound_styles();
    for locale in Locale::ALL {
        set_locale(locale);
        for (tab, field) in [
            (Tab::Sound, Field::Sound(SoundField::MASTER)),
            (Tab::Sound, Field::Sound(SoundField::GAME_MUSIC)),
            (Tab::Cards, Field::AuraStyle),
        ] {
            check_description(locale, tab, field, &styles, (80, 24));
        }
        let celebration = Field::Sound(SoundField::Celebration);
        check_description(locale, Tab::Sound, celebration, &styles, (100, 30));
        for caps in [TRUE_COLOR, PLAIN] {
            check_blocked_fit_100x30(locale, caps, &styles);
        }
    }
    set_locale(Locale::EnUs);
}
