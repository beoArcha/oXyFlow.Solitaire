use std::time::Instant;

use oxysol_core::achievements::ids;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::*;
use crate::action::{Nav, Screen};
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::effect::Effect;
use crate::events::{achievement_condition_key, achievement_name_key};
use crate::glyphs::{Glyphs, is_wgl4};
use crate::i18n::{Locale, set_locale, t};
use crate::input::primary_key;
use crate::settings::{GlyphMode, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::controls::keys::{CHOOSE_KEY, keyed, labelled};

const CAPS_UNICODE: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};
const CAPS_ASCII: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: false,
};

fn draw_screen(
    screen: &mut AchievementsScreen,
    width: u16,
    height: u16,
    theme: &Theme,
    glyphs: &Glyphs,
    settings: &Settings,
) -> Buffer {
    let mut terminal =
        Terminal::new(TestBackend::new(width, height)).expect("create test terminal");
    let caps = if glyphs.unicode {
        &CAPS_UNICODE
    } else {
        &CAPS_ASCII
    };
    let ctx = ViewCtx {
        theme,
        glyphs,
        settings,
        caps,
        audio_status: AudioStatus::NoDevice,
        sound_styles: &[],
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
    terminal
        .draw(|frame| screen.draw(frame, frame.area(), &ctx))
        .expect("draw achievements screen");
    terminal.backend().buffer().clone()
}

fn buffer_lines(buf: &Buffer) -> Vec<String> {
    crate::test_support::buffer_lines(buf)
        .into_iter()
        .map(|line| line.trim_end().to_owned())
        .collect()
}

fn find_row_with(lines: &[String], needle: &str) -> Option<(u16, u16)> {
    lines.iter().enumerate().find_map(|(y, line)| {
        let byte = line.find(needle)?;
        Some((
            u16::try_from(crate::text::width(&line[..byte])).ok()?,
            u16::try_from(y).ok()?,
        ))
    })
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn mouse(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn renders_earned_and_unearned_with_sign_colour_and_words_across_themes_and_modes() {
    let mut screen = AchievementsScreen::new(Zone::Utc);
    screen.show(vec![EarnedAchievement {
        id: ids::FIRST_GAME.to_owned(),
        earned_at_ms: 1_700_000_000_000,
    }]);
    let settings = Settings::default();
    for theme_id in ThemeId::ALL {
        let theme = Theme::new(theme_id, ColorDepth::TrueColor);
        for mode in [GlyphMode::Unicode, GlyphMode::Ascii] {
            let glyphs = Glyphs::new(mode);
            let buf = draw_screen(&mut screen, 100, 30, &theme, &glyphs, &settings);
            let lines = buffer_lines(&buf);
            let text = lines.join("\n");
            let earned_sign = if mode == GlyphMode::Unicode {
                "☺"
            } else {
                ":)"
            };
            let unearned_sign = if mode == GlyphMode::Unicode {
                "·"
            } else {
                "-"
            };
            assert!(
                text.contains(earned_sign) && text.contains("2023-11-14 22:13"),
                "{theme_id:?} {mode:?}"
            );
            assert!(
                text.contains(unearned_sign) && text.contains("Not yet"),
                "{theme_id:?} {mode:?}"
            );
            screen.handle(&key(KeyCode::Down), Some(Nav::Down));
            let buf = draw_screen(&mut screen, 100, 30, &theme, &glyphs, &settings);
            let lines = buffer_lines(&buf);
            let (first_x, first_y) = find_row_with(&lines, earned_sign).expect("earned row");
            let (third_x, third_y) = find_row_with(&lines, "First restart").expect("unearned row");
            assert_ne!(
                buf[(first_x, first_y)].fg,
                buf[(third_x.saturating_sub(3), third_y)].fg,
                "{theme_id:?} {mode:?}"
            );
            screen.handle(&key(KeyCode::Home), Some(Nav::Home));
            if mode == GlyphMode::Unicode {
                assert!(text.chars().all(is_wgl4), "{theme_id:?}");
            } else {
                assert!(text.is_ascii(), "{theme_id:?}: {text}");
            }
        }
    }
}

#[test]
fn keyboard_and_mouse_navigate_scroll_and_return_to_menu() {
    let mut screen = AchievementsScreen::new(Zone::Utc);
    screen.show(vec![EarnedAchievement {
        id: ids::FIRST_WIN.to_owned(),
        earned_at_ms: 0,
    }]);
    let (theme, glyphs, settings) = (
        Theme::new(ThemeId::Dark, ColorDepth::TrueColor),
        Glyphs::new(GlyphMode::Unicode),
        Settings::default(),
    );
    let lines = buffer_lines(&draw_screen(
        &mut screen,
        100,
        10,
        &theme,
        &glyphs,
        &settings,
    ));
    let top = lines.join("\n");
    assert!(
        top.contains("First game") && !top.contains("Ten wins") && !top.contains("Enter: Back")
    );

    screen.handle(&key(KeyCode::Enter), Some(Nav::Select));
    assert!(screen.take_refused());
    assert_eq!(screen.focus_place(), (0, 0));

    screen.handle(&key(KeyCode::End), Some(Nav::End));
    let bottom = buffer_lines(&draw_screen(
        &mut screen,
        100,
        10,
        &theme,
        &glyphs,
        &settings,
    ))
    .join("\n");
    assert!(bottom.contains("Win without help") && !bottom.contains("First game"));

    screen.handle(&key(KeyCode::Home), Some(Nav::Home));
    assert_eq!(screen.focus_place(), (0, 0));
    screen.handle_mouse(&mouse(MouseEventKind::ScrollDown, 10, 5));
    assert_eq!(screen.focus_place(), (0, 1));

    let mid_lines = buffer_lines(&draw_screen(
        &mut screen,
        100,
        10,
        &theme,
        &glyphs,
        &settings,
    ));
    let row_pos = find_row_with(&mid_lines, "First restart").expect("row visible");
    screen.handle_mouse(&mouse(
        MouseEventKind::Down(MouseButton::Left),
        row_pos.0,
        row_pos.1,
    ));
    assert_eq!(screen.focus_place(), (0, 2));

    screen.handle(&key(KeyCode::Tab), Some(Nav::FocusNext));
    assert_eq!(screen.focus_place(), (1, 0));
    let back_lines = buffer_lines(&draw_screen(
        &mut screen,
        100,
        10,
        &theme,
        &glyphs,
        &settings,
    ));
    assert!(back_lines.join("\n").contains("Enter: Back"));
    assert_eq!(
        screen.handle(&key(KeyCode::Enter), Some(Nav::Select)),
        Effect::Goto(Screen::MainMenu)
    );

    let back_pos = find_row_with(&back_lines, "► Esc: Back ◄").expect("back button");
    assert_eq!(
        screen.handle_mouse(&mouse(
            MouseEventKind::Down(MouseButton::Left),
            back_pos.0 + 1,
            back_pos.1
        )),
        Effect::Goto(Screen::MainMenu)
    );
    assert_eq!(
        screen.handle(&key(KeyCode::Esc), Some(Nav::Back)),
        Effect::Goto(Screen::MainMenu)
    );
}

#[test]
fn scrollbar_click_scrolls_when_viewport_is_shorter_than_list() {
    let mut screen = AchievementsScreen::new(Zone::Utc);
    screen.show(Vec::new());
    let (theme, glyphs, settings) = (
        Theme::new(ThemeId::Dark, ColorDepth::TrueColor),
        Glyphs::new(GlyphMode::Unicode),
        Settings::default(),
    );
    let buf = draw_screen(&mut screen, 100, 10, &theme, &glyphs, &settings);
    let lines = buffer_lines(&buf);
    assert!(lines.iter().any(|l| l.contains(glyphs.scroll_thumb)));
    assert!(lines.iter().any(|l| l.contains(glyphs.scroll_track)));

    let track_col = screen.track.x;
    let bottom_track_row = screen.track.bottom() - 1;
    screen.handle_mouse(&mouse(
        MouseEventKind::Down(MouseButton::Left),
        track_col,
        bottom_track_row,
    ));
    let after = buffer_lines(&draw_screen(
        &mut screen,
        100,
        10,
        &theme,
        &glyphs,
        &settings,
    ))
    .join("\n");
    assert!(!after.contains("First game"), "{after}");
}

#[test]
fn all_offered_locales_fit_at_100_by_30_without_clipping() {
    let mut screen = AchievementsScreen::new(Zone::Utc);
    screen.show(vec![EarnedAchievement {
        id: ids::WIN_AFTER_RESTART.to_owned(),
        earned_at_ms: 1_700_000_000_000,
    }]);
    let (theme, glyphs, settings) = (
        Theme::new(ThemeId::Dark, ColorDepth::TrueColor),
        Glyphs::new(GlyphMode::Unicode),
        Settings::default(),
    );
    for locale in Locale::offered() {
        set_locale(locale);
        screen.handle(&key(KeyCode::Home), Some(Nav::Home));
        let top = buffer_lines(&draw_screen(
            &mut screen,
            100,
            30,
            &theme,
            &glyphs,
            &settings,
        ))
        .join("\n");
        assert!(
            !top.contains("..."),
            "{locale:?} clipped at 100x30 (top):\n{top}"
        );
        screen.handle(&key(KeyCode::End), Some(Nav::End));
        let bottom = buffer_lines(&draw_screen(
            &mut screen,
            100,
            30,
            &theme,
            &glyphs,
            &settings,
        ))
        .join("\n");
        assert!(
            !bottom.contains("..."),
            "{locale:?} clipped at 100x30 (bottom):\n{bottom}"
        );
        let combined = format!("{top}\n{bottom}");
        for entry in REGISTRY {
            let name = achievement_name_key(entry.id())
                .map(|k| t(&k).into_owned())
                .unwrap_or_default();
            let cond = achievement_condition_key(entry.id())
                .map(|k| t(&k).into_owned())
                .unwrap_or_default();
            assert!(
                combined.contains(&name) && combined.contains(&cond),
                "{locale:?} missing {name} / {cond}"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_table_columns_do_not_move_when_dates_appear() {
    let (theme, glyphs, settings) = (
        Theme::new(ThemeId::Dark, ColorDepth::TrueColor),
        Glyphs::new(GlyphMode::Unicode),
        Settings::default(),
    );
    let earned_all: Vec<EarnedAchievement> = REGISTRY
        .iter()
        .map(|entry| EarnedAchievement {
            id: entry.id().to_owned(),
            earned_at_ms: 1_700_000_000_000,
        })
        .collect();
    for locale in Locale::offered() {
        set_locale(locale);
        let mut plain_screen = AchievementsScreen::new(Zone::Utc);
        plain_screen.show(Vec::new());
        let plain = buffer_lines(&draw_screen(
            &mut plain_screen,
            100,
            30,
            &theme,
            &glyphs,
            &settings,
        ));
        let mut dated_screen = AchievementsScreen::new(Zone::Utc);
        dated_screen.show(earned_all.clone());
        let dated = buffer_lines(&draw_screen(
            &mut dated_screen,
            100,
            30,
            &theme,
            &glyphs,
            &settings,
        ));

        let status_header = t("achievements.header.status_utc").into_owned();
        let at = |lines: &[String], needle: &str| {
            lines
                .iter()
                .find_map(|line| {
                    line.find(needle)
                        .map(|byte| crate::text::width(&line[..byte]))
                })
                .unwrap_or_else(|| panic!("{needle:?} missing in {lines:?}"))
        };
        assert_eq!(
            at(&plain, &status_header),
            at(&dated, &status_header),
            "{locale:?} status column moved"
        );
        let not_yet = t("achievements.status.not_yet").into_owned();
        assert_eq!(
            at(&plain, &not_yet),
            at(&dated, "2023-11-14 22:13"),
            "{locale:?} status values do not start in the same column"
        );
        let first_name = achievement_name_key(REGISTRY[0].id())
            .map(|key| t(&key).into_owned())
            .unwrap_or_default();
        assert_eq!(
            at(&plain, &first_name),
            at(&dated, &first_name),
            "{locale:?} achievement column moved"
        );
    }
    set_locale(Locale::EnUs);
}

#[test]
fn failure_state_displays_error_message() {
    let mut screen = AchievementsScreen::new(Zone::Utc);
    screen.show_failure();
    let text = buffer_lines(&draw_screen(
        &mut screen,
        100,
        30,
        &Theme::new(ThemeId::Dark, ColorDepth::TrueColor),
        &Glyphs::new(GlyphMode::Unicode),
        &Settings::default(),
    ))
    .join("\n");
    assert!(text.contains("could not be read"));
}

fn open_achievements(locale: Locale, width: u16, height: u16) -> Harness {
    set_locale(locale);
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            ..Settings::default()
        }),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, width, height);
    h.open_menu_entry("achievements");
    assert_eq!(h.app.screen(), Screen::Achievements);
    h
}

#[test]
fn every_offered_language_shows_the_footer_actions_uncut_at_100_by_30() {
    for locale in Locale::offered() {
        let mut h = open_achievements(locale, 100, 30);
        let footer = h.lines().last().cloned().unwrap_or_default();
        for expected in [
            keyed(Nav::FocusNext, &t("achievements.footer.button")),
            keyed(Nav::Help, &t("help.action.help")),
        ] {
            assert!(
                footer.contains(&expected),
                "{locale:?} 100x30: {expected:?} is not in the footer {footer:?}"
            );
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_wide_screen_shows_the_full_footer_in_every_offered_language() {
    for locale in Locale::offered() {
        let mut h = open_achievements(locale, 200, 60);
        let footer = h.lines().last().cloned().unwrap_or_default();
        let arrows = [Nav::Up, Nav::Down].map(|nav| primary_key(nav).unwrap_or_default());
        let expected = [
            labelled(&arrows.join("/"), &t(CHOOSE_KEY)),
            keyed(Nav::FocusNext, &t("achievements.footer.button")),
            keyed(Nav::Help, &t("help.action.help")),
        ];
        let mut end = 0;
        for text in &expected {
            let Some(offset) = footer[end..].find(text.as_str()) else {
                panic!("{locale:?} 200x60: {text:?} is not in the footer {footer:?}");
            };
            let start = end + offset;
            if end > 0 {
                let gap = &footer[end..start];
                assert!(
                    gap.contains(' ') && gap.trim().is_empty(),
                    "{locale:?} 200x60: no space between two entries in {footer:?}"
                );
            }
            end = start + text.len();
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn on_a_large_window_the_table_stands_in_the_middle_and_the_back_button_follows_it() {
    let mut screen = AchievementsScreen::new(Zone::Utc);
    screen.show(Vec::new());
    let (theme, glyphs, settings) = (
        Theme::new(ThemeId::Dark, ColorDepth::TrueColor),
        Glyphs::new(GlyphMode::Unicode),
        Settings::default(),
    );
    let lines = buffer_lines(&draw_screen(
        &mut screen,
        200,
        60,
        &theme,
        &glyphs,
        &settings,
    ));
    let text = lines.join("\n");
    assert!(lines[0].contains("Achievements"), "{text}");
    let first = find_row_with(&lines, "First game").expect("first row");
    assert!(first.1 > 10, "the table is not centred:\n{text}");
    let last_name_pos = lines
        .iter()
        .position(|line| line.contains("Win without help"))
        .expect("last row");
    let back_pos = find_row_with(&lines, "[ Esc: Back ]").expect("back button");
    assert_eq!(usize::from(back_pos.1), last_name_pos + 2, "{text}");
    screen.handle_mouse(&mouse(
        MouseEventKind::Down(MouseButton::Left),
        first.0 + 1,
        first.1 + 1,
    ));
    assert_eq!(screen.focus_place(), (0, 1));
    assert_eq!(
        screen.handle_mouse(&mouse(
            MouseEventKind::Down(MouseButton::Left),
            back_pos.0 + 1,
            back_pos.1
        )),
        Effect::Goto(Screen::MainMenu)
    );
}
