//! Scroll bar tests for the Settings list (O-127, O-143): visibility when scrolling vs fitting,
//! thumb movement on keys and wheel, track-click paging and thumb dragging in Unicode and ASCII,
//! and no clipped row text or pane overlap across locales and interface sizes.
//!
//! No list scrolls at the smallest window (100 x 30), so the scrolling cases draw
//! the settings screen directly in a short window, bypassing the too-small notice of the app.

use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use super::super::tabs::{Tab, tab_keys};
use super::{open_settings, switch_to_tab};
use crate::action::{Nav, SettingsInput};
use crate::app::FontFacts;
use crate::audio::{AudioStatus, StyleInfo};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::layout::InterfaceSize;
use crate::screens::settings::SettingsScreen;
use crate::settings::Settings;
use crate::test_support::{
    BarFrame, PLAIN, TRUE_COLOR, bar_column_in, bar_x_in, lines_without_pane, sound_styles,
};
use crate::theme::Theme;
use crate::view::ViewCtx;

const SHORT_HEIGHT: u16 = 16;
pub(super) const SCROLL_HEIGHT: u16 = 22;

fn bar_x(lines: &[String], glyphs: (char, char)) -> Option<u16> {
    bar_x_in(lines, glyphs, BarFrame::WithoutPane)
}

fn bar_column(lines: &[String], glyphs: (char, char)) -> Vec<(u16, char)> {
    bar_column_in(lines, glyphs, BarFrame::WithoutPane)
}

fn focused_label(lines: &[String]) -> String {
    lines
        .iter()
        .find(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with('►') || trimmed.starts_with('>')
        })
        .cloned()
        .unwrap_or_default()
}

/// A settings screen drawn on its own short terminal, with no app chrome or too-small notice.
pub(super) struct ScrollScreen {
    terminal: Terminal<TestBackend>,
    screen: SettingsScreen,
    theme: Theme,
    glyphs: Glyphs,
    settings: Settings,
    caps: TerminalCaps,
    sounds: Vec<StyleInfo>,
}

impl ScrollScreen {
    pub(super) fn new(
        settings: Settings,
        caps: TerminalCaps,
        width: u16,
        height: u16,
        tab: Tab,
    ) -> Self {
        let glyphs = Glyphs::new(settings.glyph_mode);
        let theme = Theme::new(settings.theme, ColorDepth::TrueColor);
        let mut view = Self {
            terminal: Terminal::new(TestBackend::new(width, height))
                .unwrap_or_else(|never| match never {}),
            screen: SettingsScreen::new(),
            theme,
            glyphs,
            settings,
            caps,
            sounds: sound_styles(),
        };
        for _ in tab_keys(Tab::default().index(), tab.index()) {
            view.act(SettingsInput::Nav(Nav::FocusNext));
        }
        view
    }

    fn with_ctx<R>(
        &mut self,
        f: impl FnOnce(&mut Terminal<TestBackend>, &mut SettingsScreen, &ViewCtx<'_>) -> R,
    ) -> R {
        let Self {
            terminal,
            screen,
            theme,
            glyphs,
            settings,
            caps,
            sounds,
        } = self;
        let ctx = ViewCtx {
            theme: &*theme,
            glyphs: &*glyphs,
            settings: &*settings,
            caps: &*caps,
            audio_status: AudioStatus::Ready,
            sound_styles: sounds.as_slice(),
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
        f(terminal, screen, &ctx)
    }

    fn draw(&mut self) {
        self.with_ctx(|terminal, screen, ctx| {
            terminal
                .draw(|frame| screen.draw(frame, frame.area(), ctx))
                .unwrap_or_else(|never| match never {});
        });
    }

    fn lines(&mut self) -> Vec<String> {
        self.draw();
        crate::test_support::buffer_lines(self.terminal.backend().buffer())
    }

    pub(super) fn lines_without_pane(&mut self) -> Vec<String> {
        self.draw();
        lines_without_pane(self.terminal.backend().buffer(), &self.theme)
    }

    pub(super) fn text(&mut self) -> String {
        self.lines().join("\n")
    }

    pub(super) fn act(&mut self, action: SettingsInput) {
        self.with_ctx(|_, screen, ctx| {
            let key = KeyEvent::new(KeyCode::Null, KeyModifiers::NONE);
            let _ = screen.handle(&key, Some(action), ctx);
        });
    }

    fn mouse(&mut self, event: MouseEvent) {
        self.with_ctx(|_, screen, ctx| {
            let _ = screen.handle_mouse(&event, ctx);
        });
    }

    fn press_down(&mut self) {
        self.act(SettingsInput::Nav(Nav::Down));
    }

    fn wheel(&mut self, kind: MouseEventKind) {
        self.mouse(MouseEvent {
            kind,
            column: 20,
            row: 10,
            modifiers: KeyModifiers::NONE,
        });
    }

    fn click(&mut self, column: u16, row: u16) {
        self.mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
    }
}

#[test]
fn scrollbar_appears_only_when_active_tab_scrolls() {
    let mut h = open_settings();
    h.resize(100, 30);
    assert!(bar_column(&h.lines_without_pane(), ('█', '░')).is_empty());

    switch_to_tab(&mut h, Tab::Sound);
    assert!(bar_column(&h.lines_without_pane(), ('█', '░')).is_empty());

    let mut short = ScrollScreen::new(
        Settings::default(),
        TRUE_COLOR,
        100,
        SHORT_HEIGHT,
        Tab::Sound,
    );
    assert_eq!(
        bar_column(&short.lines_without_pane(), ('█', '░')).len(),
        usize::from(SHORT_HEIGHT.saturating_sub(10))
    );
    assert!(short.text().contains("(row 1 of 15)"));

    let mut tall = ScrollScreen::new(Settings::default(), TRUE_COLOR, 100, 40, Tab::Sound);
    assert!(bar_column(&tall.lines_without_pane(), ('█', '░')).is_empty());
}

#[test]
fn thumb_moves_with_keys_and_wheel_and_keeps_row_title() {
    let mut settings = Settings::default();
    settings.audio.game_music.enabled = true;
    let mut h = ScrollScreen::new(settings, TRUE_COLOR, 100, SHORT_HEIGHT, Tab::Sound);
    let top = bar_column(&h.lines_without_pane(), ('█', '░'));
    assert_eq!(top.first().map(|(_, ch)| *ch), Some('█'));
    assert!(h.text().contains("(row 1 of 15)"));

    for _ in 0..14 {
        h.press_down();
    }
    let bottom = bar_column(&h.lines_without_pane(), ('█', '░'));
    assert_ne!(bottom, top);
    assert_eq!(bottom.last().map(|(_, ch)| *ch), Some('█'));
    assert!(h.text().contains("(row 15 of 15)"));

    for _ in 0..14 {
        h.wheel(MouseEventKind::ScrollUp);
    }
    assert_eq!(bar_column(&h.lines_without_pane(), ('█', '░')), top);
    assert!(h.text().contains("(row 1 of 15)"));
}

#[test]
fn track_click_pages_and_thumb_drag_scrolls_in_unicode_and_ascii() {
    for (caps, thumb, groove) in [(TRUE_COLOR, '█', '░'), (PLAIN, '#', ':')] {
        let mut h = ScrollScreen::new(
            Settings::for_caps(&caps),
            caps,
            100,
            SCROLL_HEIGHT,
            Tab::Sound,
        );
        let x = bar_x(&h.lines_without_pane(), (thumb, groove)).expect("bar drawn");
        let first_label = format!("{} .", t(Tab::Sound.fields()[0].label_key()));
        let last_label = t(Tab::Sound
            .fields()
            .last()
            .expect("sound has fields")
            .label_key())
        .into_owned();

        let cells = bar_column(&h.lines_without_pane(), (thumb, groove));
        let groove_below = cells
            .iter()
            .rfind(|(_, ch)| *ch == groove)
            .map(|(r, _)| *r)
            .expect("groove below thumb");
        h.click(x, groove_below);
        assert!(!h.text().contains(&first_label));
        assert!(h.text().contains(&last_label));
        assert!(!focused_label(&h.lines_without_pane()).is_empty());

        let cells = bar_column(&h.lines_without_pane(), (thumb, groove));
        let groove_above = cells
            .iter()
            .find(|(_, ch)| *ch == groove)
            .map(|(r, _)| *r)
            .expect("groove above thumb");
        h.click(x, groove_above);
        assert!(h.text().contains(&first_label));

        let cells = bar_column(&h.lines_without_pane(), (thumb, groove));
        let thumb_top = cells
            .iter()
            .find(|(_, ch)| *ch == thumb)
            .map(|(r, _)| *r)
            .expect("thumb top");
        let bar_bottom = cells.last().map(|(r, _)| *r).expect("bar bottom");
        h.mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: thumb_top,
            modifiers: KeyModifiers::NONE,
        });
        h.mouse(MouseEvent {
            kind: MouseEventKind::Drag(MouseButton::Left),
            column: x,
            row: bar_bottom,
            modifiers: KeyModifiers::NONE,
        });
        h.mouse(MouseEvent {
            kind: MouseEventKind::Up(MouseButton::Left),
            column: x,
            row: bar_bottom,
            modifiers: KeyModifiers::NONE,
        });
        assert!(h.text().contains(&last_label));
        assert!(!focused_label(&h.lines_without_pane()).is_empty());
    }
}

fn assert_rows_unclipped(locale: Locale, size: InterfaceSize, width: u16) {
    let mut h = ScrollScreen::new(
        Settings {
            locale,
            interface_size: size,
            ..Settings::default()
        },
        TRUE_COLOR,
        width,
        SCROLL_HEIGHT,
        Tab::Cards,
    );
    let x = bar_x(&h.lines_without_pane(), ('█', '░')).expect("bar drawn");
    let gap_x = usize::from(x.saturating_sub(1));
    for _ in 0..Tab::Cards.fields().len() {
        let lines = h.lines_without_pane();
        assert!(lines.len() <= 30);
        assert!(
            lines
                .iter()
                .all(|line| crate::text::width(line) <= usize::from(width))
        );
        let focused_row = lines
            .iter()
            .find(|line| line.trim_start().starts_with('►'))
            .expect("focused row");
        assert_eq!(
            crate::test_support::char_at_cell(focused_row, gap_x),
            Some(' '),
            "{locale:?} {size:?} {width}: {focused_row:?}"
        );
        if focused_row.contains('◄') {
            let before_gap = crate::test_support::slice_cells(focused_row, 0, gap_x);
            let after_first = crate::test_support::slice_cells(focused_row, 1, gap_x);
            assert!(
                before_gap.contains('►') && after_first.trim_end().ends_with('►'),
                "{locale:?} {size:?} {width}: right arrow cut in {focused_row:?}"
            );
        }
        h.press_down();
    }
    if width == 130 {
        assert!(
            h.text().contains(&*t("settings.pane.title")),
            "{locale:?} {size:?}: preview pane missing"
        );
    }
}

#[test]
fn scrollbar_leaves_every_row_and_arrow_intact_across_locales_and_sizes() {
    for locale in Locale::offered() {
        set_locale(locale);
        for width in [100, 130] {
            assert_rows_unclipped(locale, InterfaceSize::M, width);
        }
    }
    set_locale(Locale::EnUs);
    for size in InterfaceSize::ALL {
        for width in [100, 130] {
            assert_rows_unclipped(Locale::EnUs, size, width);
        }
    }
}

#[test]
fn thumb_drag_scrolls_a_tab_with_headings_and_keeps_focus_on_a_row() {
    set_locale(Locale::EnUs);
    let mut h = ScrollScreen::new(
        Settings::default(),
        TRUE_COLOR,
        100,
        SCROLL_HEIGHT,
        Tab::Cards,
    );
    let x = bar_x(&h.lines_without_pane(), ('█', '░')).expect("bar drawn");
    let first_heading = t("settings.heading.faces").into_owned();
    let last_label = t(Tab::Cards
        .fields()
        .last()
        .expect("cards has fields")
        .label_key())
    .into_owned();
    assert!(h.text().contains(&first_heading));

    let cells = bar_column(&h.lines_without_pane(), ('█', '░'));
    let thumb_top = cells
        .iter()
        .find(|(_, ch)| *ch == '█')
        .map(|(r, _)| *r)
        .expect("thumb top");
    let bar_bottom = cells.last().map(|(r, _)| *r).expect("bar bottom");
    h.mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: thumb_top,
        modifiers: KeyModifiers::NONE,
    });
    h.mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: x,
        row: bar_bottom,
        modifiers: KeyModifiers::NONE,
    });
    h.mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x,
        row: bar_bottom,
        modifiers: KeyModifiers::NONE,
    });
    assert!(!h.text().contains(&first_heading));
    assert!(h.text().contains(&last_label));
    assert!(!focused_label(&h.lines_without_pane()).is_empty());

    let cells = bar_column(&h.lines_without_pane(), ('█', '░'));
    let thumb_bottom = cells
        .iter()
        .rfind(|(_, ch)| *ch == '█')
        .map(|(r, _)| *r)
        .expect("thumb bottom");
    let bar_top = cells.first().map(|(r, _)| *r).expect("bar top");
    h.mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: x,
        row: thumb_bottom,
        modifiers: KeyModifiers::NONE,
    });
    h.mouse(MouseEvent {
        kind: MouseEventKind::Drag(MouseButton::Left),
        column: x,
        row: bar_top,
        modifiers: KeyModifiers::NONE,
    });
    h.mouse(MouseEvent {
        kind: MouseEventKind::Up(MouseButton::Left),
        column: x,
        row: bar_top,
        modifiers: KeyModifiers::NONE,
    });
    assert!(h.text().contains(&first_heading));
    assert!(!focused_label(&h.lines_without_pane()).is_empty());
}
