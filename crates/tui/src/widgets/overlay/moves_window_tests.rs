use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::Modifier;

use super::*;
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::audio::AudioStatus;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale};
use crate::settings::Settings;
use crate::test_support::{PLAIN, TRUE_COLOR};
use crate::theme::{Theme, ThemeId};

fn entry(action: BoardInput, active: bool, reason: Option<&str>) -> MoveEntry {
    MoveEntry {
        action,
        label: t("board.moves.label.turn_stock").into_owned(),
        key: "s".to_owned(),
        active,
        reason: reason.map(str::to_owned),
    }
}

fn render_with(state: &MovesWindow, caps: TerminalCaps) -> Terminal<TestBackend> {
    set_locale(Locale::EnUs);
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
        pointer: None,
        now: std::time::Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
    };
    let mut terminal =
        Terminal::new(TestBackend::new(120, 40)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            let area = frame.area();
            draw(frame, area, state, &ctx);
        })
        .unwrap_or_else(|never| match never {});
    terminal
}

fn rendered(state: &MovesWindow) -> String {
    render_with(state, PLAIN)
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

fn lines_of(terminal: &Terminal<TestBackend>) -> Vec<String> {
    let buffer = terminal.backend().buffer();
    let area = buffer.area;
    (0..area.height)
        .map(|y| (0..area.width).map(|x| buffer[(x, y)].symbol()).collect())
        .collect()
}

fn rendered_at(state: &MovesWindow, locale: Locale) -> String {
    set_locale(locale);
    let settings = Settings::for_caps(&PLAIN);
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.glyph_mode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &PLAIN,
        audio_status: AudioStatus::NoDevice,
        sound_styles: &[],
        saved: None,
        pointer: None,
        now: std::time::Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
    };
    let mut terminal =
        Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            let area = frame.area();
            draw(frame, area, state, &ctx);
        })
        .unwrap_or_else(|never| match never {});
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

fn find(terminal: &Terminal<TestBackend>, needle: &str) -> Option<(u16, u16)> {
    lines_of(terminal).iter().enumerate().find_map(|(y, line)| {
        let byte = line.find(needle)?;
        let x = line[..byte].chars().count();
        Some((u16::try_from(x).ok()?, u16::try_from(y).ok()?))
    })
}

#[test]
fn the_window_lists_the_available_entries_above_the_unavailable_ones() {
    let state = MovesWindow::new(vec![
        entry(
            BoardInput::Command(BoardCommand::Stock),
            false,
            Some("reason"),
        ),
        entry(BoardInput::Nav(Nav::Select), true, None),
        entry(
            BoardInput::Command(BoardCommand::Hint),
            false,
            Some("reason"),
        ),
        entry(BoardInput::Command(BoardCommand::Undo), true, None),
    ]);
    let actions: Vec<BoardInput> = state.entries.iter().map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [
            BoardInput::Nav(Nav::Select),
            BoardInput::Command(BoardCommand::Undo),
            BoardInput::Command(BoardCommand::Stock),
            BoardInput::Command(BoardCommand::Hint),
        ]
    );
    assert_eq!(state.focus, 0);
    assert!(state.entries[0].active);
}

#[test]
fn the_window_shows_each_reason_in_the_locale_text() {
    let reason = t("board.moves.reason.carrying").into_owned();
    let state = MovesWindow::new(vec![
        entry(BoardInput::Command(BoardCommand::Stock), true, None),
        entry(
            BoardInput::Command(BoardCommand::Hint),
            false,
            Some(reason.as_str()),
        ),
    ]);
    assert!(rendered(&state).contains(&reason));
}

#[test]
fn focused_row_separates_arrow_from_bullet_and_close_is_not_focused_at_the_same_time() {
    let mut state = MovesWindow::new(vec![
        entry(BoardInput::Command(BoardCommand::Stock), true, None),
        entry(BoardInput::Command(BoardCommand::Hint), true, None),
    ]);
    let terminal = render_with(&state, TRUE_COLOR);
    let lines = lines_of(&terminal);
    let joined = lines.join("\n");
    assert!(joined.contains("► • Turn stock"), "{joined}");
    assert!(joined.contains("  • Turn stock"), "{joined}");
    assert!(!joined.contains("►•"), "{joined}");
    assert!(!joined.contains("► Close [Esc] ◄"), "{joined}");
    assert!(joined.contains("  Close [Esc]  "), "{joined}");

    let (row_col, row_y) = find(&terminal, "► • Turn stock").expect("focused row");
    assert!(
        terminal.backend().buffer()[(row_col, row_y)]
            .modifier
            .contains(Modifier::REVERSED)
    );
    let (close_col, close_y) = find(&terminal, "Close [Esc]").expect("close button");
    assert!(
        !terminal.backend().buffer()[(close_col, close_y)]
            .modifier
            .contains(Modifier::REVERSED)
    );

    let key = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(handle(&mut state, &key, Some(Nav::Up)), None);
    let terminal = render_with(&state, TRUE_COLOR);
    let joined = lines_of(&terminal).join("\n");
    assert!(joined.contains("► Close [Esc] ◄"), "{joined}");
    assert!(!joined.contains("► •"), "{joined}");
    assert_eq!(
        handle(&mut state, &key, Some(Nav::Select)),
        Some(Effect::None)
    );
}

#[test]
fn the_footer_fits_at_100_by_30_in_every_offered_locale() {
    let state = MovesWindow::new(vec![entry(
        BoardInput::Command(BoardCommand::Stock),
        true,
        None,
    )]);
    for locale in Locale::offered() {
        let text = rendered_at(&state, locale);
        let (hint, close) = footer_texts();
        let footer = format!("{hint}   {close}");
        assert!(
            text.contains(&footer),
            "{locale:?}: {footer:?} is cut off at 100x30"
        );
        let geometry = geometry_for(Rect::new(0, 0, 100, 30), &state, InterfaceSize::default());
        assert!(
            usize::from(geometry.frame.width) >= Line::raw(&footer).width() + 4,
            "{locale:?}: box {} wide for a {}-wide footer",
            geometry.frame.width,
            Line::raw(&footer).width()
        );
    }
}
