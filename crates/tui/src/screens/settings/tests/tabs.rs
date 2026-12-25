//! Tests for the five settings tabs (O-143): Popular active on open and leftmost, canonical tabs,
//! alias <-> canonical synchronization, Tab/Shift+Tab vs Left/Right, wrapping, mouse and keyboard
//! reachability, active-tab styling, no scrolling and 100 x 30 fit in all nine locales.

use std::collections::BTreeSet;

use ratatui::crossterm::event::KeyCode;
use ratatui::style::Modifier;

use super::super::options::{Field, SoundField};
use super::super::tab_fields::canonical_fields;
use super::super::tabs::Tab;
use super::{
    bare, canonical_tab, focus_in_tab, goto_settings, is_focused_row, line_of, open_settings,
    switch_to_tab,
};
use crate::action::{Nav, SettingsInput};
use crate::audio::AudioStatus;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::{Glyphs, is_wgl4};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::screens::settings::SettingsScreen;
use crate::settings::Settings;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, contains_wrapped, sound_styles};
use crate::theme::{Theme, ThemeId};

fn active_tab_label(tab: Tab) -> String {
    format!("[{}]", t(tab.label_key()))
}

fn tab_bar_arrows(h: &mut Harness) -> Option<((u16, u16), (u16, u16))> {
    let lines = h.lines();
    let row = lines.iter().position(|line| {
        Tab::ALL
            .iter()
            .any(|tab| line.contains(&active_tab_label(*tab)))
    })?;
    let chars: Vec<char> = lines.get(row)?.chars().collect();
    let left = chars.iter().position(|c| *c == '◄')?;
    let right = chars.iter().rposition(|c| *c == '►')?;
    Some((
        (u16::try_from(left).ok()?, u16::try_from(row).ok()?),
        (u16::try_from(right).ok()?, u16::try_from(row).ok()?),
    ))
}

#[test]
fn popular_is_active_on_open_and_the_five_tabs_are_in_left_to_right_order() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    let text = h.text();
    let line = text
        .lines()
        .find(|line| line.contains("[Popular]"))
        .expect("tab bar with [Popular]");
    let position = |needle: &str| line.find(needle).expect("tab label");
    assert!(position("[Popular]") < position("Cards"), "{line}");
    assert!(position("Cards") < position("Screen"), "{line}");
    assert!(position("Screen") < position("Sound"), "{line}");
    assert!(position("Sound") < position("Gameplay"), "{line}");
    assert!(line.trim_start().starts_with('◄'), "{line}");
    assert!(line.trim_end().ends_with('►'), "{line}");
}

#[test]
fn tab_and_shift_tab_switch_tabs_and_left_right_never_do() {
    set_locale(Locale::EnUs);
    let mut h = open_settings();
    assert!(h.text().contains(&active_tab_label(Tab::Popular)));

    h.press(KeyCode::Tab);
    assert!(h.text().contains(&active_tab_label(Tab::Cards)));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&active_tab_label(Tab::Screen)));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&active_tab_label(Tab::Sound)));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&active_tab_label(Tab::Gameplay)));
    h.press(KeyCode::Tab);
    assert!(h.text().contains(&active_tab_label(Tab::Popular)));

    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&active_tab_label(Tab::Gameplay)));
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&active_tab_label(Tab::Sound)));
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&active_tab_label(Tab::Screen)));
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&active_tab_label(Tab::Cards)));
    h.press(KeyCode::BackTab);
    assert!(h.text().contains(&active_tab_label(Tab::Popular)));

    h.type_char(']');
    assert!(h.text().contains(&active_tab_label(Tab::Cards)));
    h.type_char('[');
    assert!(h.text().contains(&active_tab_label(Tab::Popular)));

    let before = h.app.settings().clone();
    h.press(KeyCode::Right);
    assert_ne!(h.app.settings(), &before);
    assert!(h.text().contains(&active_tab_label(Tab::Popular)));

    h.press(KeyCode::Left);
    assert_eq!(h.app.settings(), &before);
    assert!(h.text().contains(&active_tab_label(Tab::Popular)));
}

#[test]
fn every_setting_is_reachable_in_its_canonical_tab_by_keyboard_and_mouse() {
    set_locale(Locale::EnUs);
    for field in [Field::ColorVision, Field::FourColorDeck, Field::Priority] {
        assert!(Tab::Screen.fields().contains(&field) || Tab::Cards.fields().contains(&field));
    }
    assert!(
        Tab::Gameplay
            .fields()
            .contains(&Field::Aid(crate::settings::Aid::QuickMove))
    );

    let mut seen = BTreeSet::new();
    let mut h = open_settings();
    h.resize(130, 40);
    for tab in [Tab::Cards, Tab::Screen, Tab::Sound, Tab::Gameplay] {
        switch_to_tab(&mut h, tab);
        for field in tab.fields() {
            let list = h.lines_without_pane();
            assert!(
                list.iter().any(|line| is_focused_row(line, *field)),
                "{tab:?} {field:?}"
            );
            seen.insert(t(field.label_key()).into_owned());
            if tab == Tab::Sound && *field == Field::Sound(SoundField::MUSIC) {
                h.press(KeyCode::Enter);
            }
            h.press(KeyCode::Down);
        }
    }
    assert_eq!(seen.len(), canonical_fields().count());

    let mut mouse = open_settings();
    mouse.resize(130, 40);
    for tab in Tab::ALL {
        let label = format!(" {} ", t(tab.label_key()));
        if let Some((col, row)) = mouse.find(&label) {
            mouse.click(col + 1, row);
        }
        assert!(
            mouse.text().contains(&active_tab_label(tab)),
            "clicking {tab:?}"
        );
    }

    let (left, _) = tab_bar_arrows(&mut mouse).expect("tab arrows");
    mouse.click(left.0, left.1);
    assert!(mouse.text().contains(&active_tab_label(Tab::Sound)));
    let (_, right) = tab_bar_arrows(&mut mouse).expect("tab arrows");
    mouse.click(right.0, right.1);
    assert!(mouse.text().contains(&active_tab_label(Tab::Gameplay)));
}

fn value_after_leaders(line: &str) -> &str {
    line.rsplit('.').next().unwrap_or_default().trim()
}

#[test]
fn popular_aliases_and_canonical_rows_sync_both_ways() {
    set_locale(Locale::EnUs);
    for field in Tab::Popular.fields().iter().copied() {
        let canonical = canonical_tab(field);
        let mut h = open_settings();
        h.resize(130, 40);

        focus_in_tab(&mut h, Tab::Popular, field);
        let label = format!("{} .", t(field.label_key()));
        let initial_line = value_after_leaders(bare(&line_of(&mut h, &label))).to_owned();
        let (forward, back) = if field.is_sound_row() {
            (KeyCode::Enter, KeyCode::Enter)
        } else {
            (KeyCode::Right, KeyCode::Left)
        };
        h.press(forward);
        let updated_popular = value_after_leaders(bare(&line_of(&mut h, &label))).to_owned();
        assert_ne!(updated_popular, initial_line, "{field:?} popular changed");

        focus_in_tab(&mut h, canonical, field);
        let canonical_line = value_after_leaders(bare(&line_of(&mut h, &label))).to_owned();
        assert_eq!(
            canonical_line, updated_popular,
            "{field:?} popular -> canonical"
        );

        h.press(back);
        let reverted_canonical = value_after_leaders(bare(&line_of(&mut h, &label))).to_owned();
        assert_eq!(
            reverted_canonical, initial_line,
            "{field:?} canonical reverted"
        );

        focus_in_tab(&mut h, Tab::Popular, field);
        let popular_after = value_after_leaders(bare(&line_of(&mut h, &label))).to_owned();
        assert_eq!(
            popular_after, initial_line,
            "{field:?} canonical -> popular"
        );
        set_locale(Locale::EnUs);
    }
}

fn check_locale_fit_at_100_by_30(locale: Locale, caps: TerminalCaps, failures: &mut Vec<String>) {
    use std::time::Instant;

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{KeyEvent, KeyModifiers};

    let mut settings = Settings {
        locale,
        ..Settings::for_caps(&caps)
    };
    settings.audio.music.enabled = true;
    let theme = Theme::new(settings.theme, caps.color);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let styles = sound_styles();
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &caps,
        audio_status: AudioStatus::Ready,
        sound_styles: &styles,
        saved: None,
        pointer: None,
        now: Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut screen = SettingsScreen::new();
    let mut terminal =
        Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    let null = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
    for tab in Tab::ALL {
        for field in tab.fields() {
            terminal
                .draw(|frame| screen.draw(frame, frame.area(), &ctx))
                .unwrap_or_else(|never| match never {});
            let lines = crate::test_support::buffer_lines(terminal.backend().buffer());
            assert!(lines.len() <= 30, "{locale:?} {tab:?}");
            assert!(
                lines.iter().all(|line| crate::text::width(line) <= 100),
                "{locale:?} {tab:?} overflow"
            );
            let text = lines.join("\n");
            assert!(
                text.contains(&active_tab_label(tab)),
                "{locale:?} {tab:?} missing active tab"
            );
            if tab != Tab::Gameplay {
                assert!(!text.contains("(row "), "{locale:?} {tab:?} scrolls");
            }
            assert!(
                lines.iter().any(|line| is_focused_row(line, *field)),
                "{locale:?} {tab:?} missing focus on {field:?}:\n{}",
                lines.join("\n")
            );
            let description = field.describe(ctx.font);
            if !contains_wrapped(&text, &description) {
                failures.push(format!(
                    "{locale:?} {caps:?} {tab:?} {field:?} description cut: {description:?}"
                ));
            }
            let footer = lines.last().cloned().unwrap_or_default();
            let prev = primary_key(Nav::FocusPrevious).unwrap_or_default();
            let next = primary_key(Nav::FocusNext).unwrap_or_default();
            for expected in [
                tf("settings.footer.tabs", &[("prev", &prev), ("next", &next)]),
                format!(
                    "{} {}",
                    primary_key(Nav::Back).unwrap_or_default(),
                    t("help.action.back")
                ),
                format!(
                    "{} {}",
                    primary_key(Nav::Help).unwrap_or_default(),
                    t("help.action.help")
                ),
            ] {
                if !footer.contains(&expected) {
                    failures.push(format!(
                        "{locale:?} {caps:?} {tab:?} {field:?} footer cut: {expected:?} in {footer:?}"
                    ));
                }
            }
            let unavailable =
                super::super::values::is_unavailable(*field, ctx.audio_status.is_ready(), ctx.font);
            if !unavailable {
                let (action_key, label_key) = if field.is_sound_row() {
                    (Nav::Select, "settings.footer.toggle")
                } else if *field == Field::Sound(SoundField::Player) {
                    (Nav::Select, "settings.footer.open")
                } else {
                    (Nav::Select, "settings.footer.change")
                };
                let key = primary_key(action_key).unwrap_or_default();
                let expected = format!("{key} {}", t(label_key));
                if !footer.contains(&expected) {
                    failures.push(format!(
                        "{locale:?} {caps:?} {tab:?} {field:?} footer cut: {expected:?} in {footer:?}"
                    ));
                }
            }
            screen.handle(&null, Some(SettingsInput::Nav(Nav::Down)), &ctx);
        }
        screen.handle(&null, Some(SettingsInput::Nav(Nav::FocusNext)), &ctx);
    }
}

#[test]
fn all_sixteen_locales_fit_at_100_by_30_across_all_five_tabs() {
    assert_eq!(Locale::ALL.len(), 16);
    let mut failures = Vec::new();
    for locale in Locale::ALL {
        set_locale(locale);
        for caps in [TRUE_COLOR, PLAIN] {
            check_locale_fit_at_100_by_30(locale, caps, &mut failures);
        }
    }
    set_locale(Locale::EnUs);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn check_active_tab_style(theme_id: ThemeId, unicode: bool) {
    let caps = if unicode { TRUE_COLOR } else { PLAIN };
    let mut storage = MemoryStorage::new();
    storage.settings = Some(Settings {
        theme: theme_id,
        ..Settings::for_caps(&caps)
    });
    let mut h = Harness::with(storage, caps, 100, 30);
    goto_settings(&mut h);

    let lines = h.lines();
    let needle = "[Popular]";
    let (col, row) = lines
        .iter()
        .enumerate()
        .find_map(|(row, line)| {
            let byte = line.find(needle)?;
            let column = line[..byte].chars().count();
            Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
        })
        .expect("[Popular] drawn");
    let buf = h.terminal.backend().buffer();
    let theme = Theme::new(theme_id, ColorDepth::TrueColor);
    let expected = theme.active_tab();
    for offset in 0..u16::try_from(needle.len()).unwrap_or(0) {
        let cell = &buf[(col + offset, row)];
        assert!(
            cell.modifier
                .contains(Modifier::BOLD | Modifier::UNDERLINED)
        );
        assert!(!cell.modifier.contains(Modifier::REVERSED));
        if unicode {
            assert_eq!(Some(cell.fg), expected.fg);
            assert_eq!(Some(cell.bg), expected.bg);
        }
    }
    for ch in lines.iter().flat_map(|line| line.chars()) {
        if unicode {
            assert!(is_wgl4(ch), "{theme_id:?}: non-WGL4 {ch:?}");
        } else {
            assert!(ch.is_ascii(), "{theme_id:?}: non-ASCII {ch:?}");
        }
    }
}

#[test]
fn active_tab_uses_active_tab_style_without_color_across_themes_and_glyphs() {
    set_locale(Locale::EnUs);
    for theme_id in ThemeId::ALL {
        for unicode in [true, false] {
            check_active_tab_style(theme_id, unicode);
        }
    }
}

/// The row of the tab bar and the lines of the list for each tab in turn, at `width` by `height`.
fn tab_bar_rows(locale: Locale, width: u16, height: u16) -> Vec<Option<usize>> {
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            ..Settings::default()
        }),
        ..MemoryStorage::new()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, width, height);
    goto_settings(&mut h);
    Tab::ALL
        .into_iter()
        .map(|tab| {
            switch_to_tab(&mut h, tab);
            let label = active_tab_label(tab);
            h.lines().iter().position(|line| line.contains(&label))
        })
        .collect()
}

#[test]
fn the_tab_bar_keeps_its_row_when_the_tab_changes() {
    for locale in Locale::offered() {
        for (width, height) in [(100, 30), (130, 40), (200, 60)] {
            let rows = tab_bar_rows(locale, width, height);
            assert!(rows[0].is_some(), "{locale:?} at {width}x{height}");
            assert!(
                rows.iter().all(|row| *row == rows[0]),
                "{locale:?} at {width}x{height}: {rows:?}"
            );
        }
    }
}
