use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::super::dock_view;
use super::super::{self as dock, DockState};
use crate::Modal;
use crate::action::{BoardCommand, Nav};
use crate::audio::AudioStatus;
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale, t};
use crate::input::primary_key;
use crate::settings::{DockSide, Settings};
use crate::storage::memory::MemoryStorage;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::{Theme, ThemeId, Token};
use crate::view::ViewCtx;
use crate::widgets::overlay::how_to_play::content::Kind;
use crate::widgets::overlay::{HelpWindow, help};

const SIZES: [Rect; 4] = [
    Rect::new(0, 0, 130, 30),
    Rect::new(0, 0, 130, 40),
    Rect::new(0, 0, 160, 45),
    Rect::new(0, 0, 200, 60),
];
const KEY_COLUMN: usize = 12;
const KEY_GAP: usize = 2;

fn render_docked(
    screen: Rect,
    side: DockSide,
    locale: Locale,
    scroll: u16,
    focused: bool,
) -> (Terminal<TestBackend>, Rect) {
    i18n::set_locale(locale);
    let caps = TRUE_COLOR;
    let settings = Settings::for_caps(&caps);
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &caps,
        audio_status: AudioStatus::NoDevice,
        sound_styles: &[],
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
    let rect = dock::split(screen, side).map_or(Rect::default(), |(rect, _)| rect);
    let state = DockState {
        focused,
        ..DockState::default()
    };
    let mut help = HelpWindow::new();
    help.keys.scroll = scroll;
    let modal = Modal::Help(help);
    let mut terminal = Terminal::new(TestBackend::new(screen.width, screen.height))
        .unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            dock_view::draw(frame, rect, &modal, &state, side, &ctx);
        })
        .unwrap_or_else(|never| match never {});
    (terminal, rect)
}

fn dock_lines(terminal: &Terminal<TestBackend>, rect: Rect) -> Vec<String> {
    crate::test_support::buffer_lines(terminal.backend().buffer())
        .into_iter()
        .skip(usize::from(rect.y))
        .take(usize::from(rect.height))
        .map(|line| {
            crate::test_support::slice_cells(&line, usize::from(rect.x), usize::from(rect.right()))
        })
        .collect()
}

#[test]
fn keys_and_descriptions_share_one_row_at_narrow_and_wide_widths() {
    i18n::set_locale(Locale::EnUs);
    let narrow = dock_view::body(&HelpWindow::new(), 26);
    let stock_key = primary_key(BoardCommand::Stock).unwrap_or_default();
    let stock_desc = t(BoardCommand::Stock.label_key());
    let stock_row = narrow
        .iter()
        .find(|row| row.kind == Kind::Key && row.lead.trim_end() == stock_key)
        .expect("stock row");
    assert_eq!(stock_row.text, stock_desc.as_ref());

    let select_row = help::sections()
        .into_iter()
        .flat_map(|section| section.rows)
        .find(|row| row.text == t(Nav::Select.label_key()).as_ref())
        .expect("select row");
    assert!(select_row.keys.chars().count() + KEY_GAP > KEY_COLUMN);
    let select_index = narrow
        .iter()
        .position(|row| row.kind == Kind::Key && row.lead.trim_end() == select_row.keys)
        .expect("select key line");
    assert_eq!(narrow[select_index].text, select_row.text);

    let zoom_key = t("help.display.terminal_keys");
    let zoom_index = narrow
        .iter()
        .position(|row| row.kind == Kind::Key && row.lead.trim_end() == zoom_key.as_ref())
        .expect("terminal zoom key");
    assert!(!narrow[zoom_index].text.is_empty());
    assert_eq!(narrow[zoom_index + 1].kind, Kind::Body);
    assert!(narrow[zoom_index + 1].lead.chars().all(|ch| ch == ' '));

    let wide = dock_view::body(&HelpWindow::new(), 56);
    let wide_zoom = wide
        .iter()
        .find(|row| row.kind == Kind::Key && row.lead.trim_end() == zoom_key.as_ref())
        .expect("wide zoom key");
    assert_eq!(wide_zoom.text, t("help.display.terminal_text").as_ref());
}

#[test]
fn docked_keys_uses_fewer_rows_than_two_line_layout_in_all_locales() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        let sections = help::sections();
        let two_line_rows: usize = sections
            .iter()
            .map(|section| 1 + section.rows.len() * 2)
            .sum::<usize>()
            + sections.len().saturating_sub(1);
        for width in [26_u16, 56] {
            let rows = dock_view::body(&HelpWindow::new(), width);
            assert!(
                rows.len() < two_line_rows,
                "{} at width {width}: {} >= {two_line_rows}",
                locale.id(),
                rows.len()
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_docked_keys_row_fits_every_allowed_width_in_all_locales() {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for width in 26_u16..=56 {
            for row in dock_view::body(&HelpWindow::new(), width) {
                let used = crate::text::width(&row.lead) + crate::text::width(&row.text);
                assert!(
                    used <= usize::from(width),
                    "{} width {width}: {used} > {width} in {row:?}",
                    locale.id()
                );
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

fn assert_all_keys_render_at(screen: Rect, side: DockSide, locale: Locale) {
    i18n::set_locale(locale);
    let rect = dock::split(screen, side).expect("dockable").0;
    let width = dock::text_width(rect);
    let rows = dock_view::body(&HelpWindow::new(), width);
    let joined = rows
        .iter()
        .map(|row| format!("{} {}", row.lead, row.text))
        .collect::<Vec<_>>()
        .join("\n");
    for section in help::sections() {
        assert!(
            joined.contains(&section.title),
            "{} {screen:?} {side:?}: missing section {}",
            locale.id(),
            section.title
        );
        for row in section.rows {
            assert!(
                joined.contains(&row.keys),
                "{} {screen:?} {side:?}: missing key {}",
                locale.id(),
                row.keys
            );
            assert!(
                crate::test_support::contains_wrapped(&joined, &row.text),
                "{} {screen:?} {side:?}: clipped description {:?}",
                locale.id(),
                row.text
            );
        }
    }
    let max = dock::max_scroll(&HelpWindow::new(), rect);
    let (terminal, drawn) = render_docked(screen, side, locale, 0, true);
    let first = dock_lines(&terminal, drawn).join("\n");
    let sections = help::sections();
    let first_title = sections.first().map(|section| section.title.as_str());
    assert!(
        first_title.is_some_and(|title| first.contains(title)),
        "{} {screen:?} {side:?}: first page misses its first section",
        locale.id()
    );
    let (terminal, drawn) = render_docked(screen, side, locale, max, true);
    let last = dock_lines(&terminal, drawn).join("\n");
    let last_text = rows.last().map(|row| row.text.trim()).unwrap_or_default();
    assert!(
        !last_text.is_empty() && last.contains(last_text),
        "{} {screen:?} {side:?}: last page misses {last_text:?}",
        locale.id()
    );
}

#[test]
fn all_locales_render_every_key_and_description_without_clipping_at_docked_sizes() {
    for locale in Locale::offered() {
        assert_all_keys_render_at(SIZES[0], DockSide::Left, locale);
        assert_all_keys_render_at(SIZES[3], DockSide::Right, locale);
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn rendered_row_uses_theme_tokens_and_places_short_key_and_description_together() {
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let accent = theme.color(Token::Accent);
    let text = theme.color(Token::Text);
    for (screen, side) in [(SIZES[0], DockSide::Left), (SIZES[3], DockSide::Right)] {
        let (terminal, rect) = render_docked(screen, side, Locale::EnUs, 0, true);
        let lines = dock_lines(&terminal, rect);
        let stock_key = primary_key(BoardCommand::Stock).unwrap_or_default();
        let stock_desc = t(BoardCommand::Stock.label_key());
        let row_index = lines
            .iter()
            .position(|line| line.contains(&stock_key) && line.contains(stock_desc.as_ref()))
            .expect("stock key and description on one rendered line");
        let line = &lines[row_index];
        let key_byte = line.find(&stock_key).expect("key col");
        let desc_byte = line.find(stock_desc.as_ref()).expect("desc col");
        let key_col = line[..key_byte].chars().count();
        let desc_col = line[..desc_byte].chars().count();
        let buffer = terminal.backend().buffer();
        let y = rect.y + u16::try_from(row_index).unwrap_or(0);
        assert_eq!(
            buffer[(rect.x + u16::try_from(key_col).unwrap_or(0), y)].fg,
            accent
        );
        assert_eq!(
            buffer[(rect.x + u16::try_from(desc_col).unwrap_or(0), y)].fg,
            text
        );
    }
}

#[test]
fn docked_help_scrolls_by_keyboard_and_mouse_and_closes_at_130_by_30() {
    for (width, height) in [(130, 30), (200, 60)] {
        let mut h = Harness::with(MemoryStorage::new(), TRUE_COLOR, width, height);
        h.press(KeyCode::Enter);
        h.press(KeyCode::Enter);
        h.lines();
        h.type_char('?');
        h.type_char('d');
        h.press(KeyCode::F(6));
        assert!(h.text().contains(&*t("help.group.navigation")));
        h.press(KeyCode::End);
        assert!(h.text().contains(&*t("help.mouse_keys.drag")));
        h.press(KeyCode::Home);
        assert!(h.text().contains(&*t("help.group.navigation")));

        let rect = dock::split(Rect::new(0, 0, width, height), DockSide::Right)
            .expect("dock")
            .0;
        h.send(crate::input::Input::Mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: rect.x + 2,
            row: rect.y + 4,
            modifiers: ratatui::crossterm::event::KeyModifiers::NONE,
        }));
        assert!(h.text().contains(&*t("help.group.board")));
        let close = dock::close_rect(rect);
        h.click(close.x, close.y);
        assert!(h.app.modal().is_none());
    }
}

#[test]
fn the_docked_title_is_reversed_only_while_the_window_has_the_keys() {
    use ratatui::style::Modifier;

    for focused in [false, true] {
        let (terminal, rect) = render_docked(SIZES[1], DockSide::Right, Locale::EnUs, 0, focused);
        let buffer = terminal.backend().buffer();
        let name = t("common.dialog.help_title");
        let start = rect.x + 2;
        for (column, letter) in (start..).zip(name.chars()) {
            let cell = &buffer[(column, rect.y)];
            assert_eq!(cell.symbol(), letter.to_string(), "focused={focused}");
            assert!(cell.modifier.contains(Modifier::BOLD), "focused={focused}");
            assert_eq!(cell.modifier.contains(Modifier::REVERSED), focused);
        }
    }
}

#[test]
fn unfocused_dock_draws_muted_border_and_unfocused_close_button() {
    use ratatui::style::Modifier;

    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let close_style = theme.style(Token::Accent, Token::Surface);
    let focused_close = theme.focused_button();
    for (focused, border_token, close_expected) in [
        (false, Token::Border, close_style),
        (true, Token::BorderFocus, focused_close),
    ] {
        let (terminal, rect) = render_docked(SIZES[1], DockSide::Right, Locale::EnUs, 0, focused);
        let buffer = terminal.backend().buffer();
        let border_cell = &buffer[(rect.x, rect.y)];
        assert_eq!(
            border_cell.fg,
            theme.color(border_token),
            "focused={focused}: border fg"
        );
        let close = dock::close_rect(rect);
        let close_cell = &buffer[(close.x, close.y)];
        assert_eq!(
            Some(close_cell.fg),
            close_expected.fg,
            "focused={focused}: close fg"
        );
        assert_eq!(
            Some(close_cell.bg),
            close_expected.bg,
            "focused={focused}: close bg"
        );
        assert_eq!(
            close_cell.modifier.contains(Modifier::REVERSED),
            focused,
            "focused={focused}: close reversed"
        );
        assert_eq!(
            close_cell.modifier.contains(Modifier::BOLD),
            focused,
            "focused={focused}: close bold"
        );
    }
}
