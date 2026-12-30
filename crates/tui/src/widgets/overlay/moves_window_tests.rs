use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::Modifier;

use super::*;
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::audio::AudioStatus;
use crate::caps::{ColorDepth, TerminalCaps};
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale, t};
use crate::input::primary_key;
use crate::settings::Settings;
use crate::test_support::{PLAIN, TRUE_COLOR, contains_wrapped};
use crate::theme::{Theme, ThemeId, Token};
use crate::widgets::controls::keys::{keyed, labelled};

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
        waiting_games: &[],
        pointer: None,
        now: std::time::Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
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
    crate::test_support::buffer_lines(terminal.backend().buffer())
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
        waiting_games: &[],
        pointer: None,
        now: std::time::Instant::now(),
        font: crate::app::FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut terminal =
        Terminal::new(TestBackend::new(100, 30)).unwrap_or_else(|never| match never {});
    terminal
        .draw(|frame| {
            let area = frame.area();
            draw(frame, area, state, &ctx);
        })
        .unwrap_or_else(|never| match never {});
    lines_of(&terminal).join("\n")
}

fn find(terminal: &Terminal<TestBackend>, needle: &str) -> Option<(u16, u16)> {
    lines_of(terminal).iter().enumerate().find_map(|(y, line)| {
        let byte = line.find(needle)?;
        let x = crate::text::width(&line[..byte]);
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
fn focused_row_shows_one_sign_and_close_is_not_focused_at_the_same_time() {
    let mut state = MovesWindow::new(vec![
        entry(BoardInput::Command(BoardCommand::Stock), true, None),
        entry(BoardInput::Command(BoardCommand::Hint), true, None),
    ]);
    let terminal = render_with(&state, TRUE_COLOR);
    let lines = lines_of(&terminal);
    let joined = lines.join("\n");
    assert!(joined.contains("► Turn stock"), "{joined}");
    assert!(joined.contains("• Turn stock"), "{joined}");
    assert!(!joined.contains("► •"), "{joined}");
    assert!(!joined.contains("►•"), "{joined}");
    assert!(!joined.contains("► v/Esc: Close ◄"), "{joined}");
    assert!(joined.contains("[ v/Esc: Close ]"), "{joined}");

    let (row_col, row_y) = find(&terminal, "► Turn stock").expect("focused row");
    let row = &terminal.backend().buffer()[(row_col, row_y)];
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    assert_eq!(
        (row.fg, row.bg),
        (theme.color(Token::FocusFg), theme.color(Token::FocusBg))
    );
    let (close_col, close_y) = find(&terminal, "v/Esc: Close").expect("close button");
    assert!(
        !terminal.backend().buffer()[(close_col, close_y)]
            .modifier
            .contains(Modifier::REVERSED)
    );

    let key = KeyEvent::new(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(handle(&mut state, &key, Some(Nav::Up)), None);
    let terminal = render_with(&state, TRUE_COLOR);
    let joined = lines_of(&terminal).join("\n");
    assert!(joined.contains("► v/Esc: Close ◄"), "{joined}");
    assert!(!joined.contains("► Turn stock"), "{joined}");
    assert_eq!(
        handle(&mut state, &key, Some(Nav::Select)),
        Some(Effect::None)
    );
}

#[test]
fn ascii_focused_row_shows_one_sign_and_window_leaves_a_gap_above_key_line() {
    let state = MovesWindow::new(vec![
        entry(BoardInput::Command(BoardCommand::Stock), true, None),
        entry(BoardInput::Command(BoardCommand::Hint), true, None),
    ]);
    let terminal = render_with(&state, PLAIN);
    let lines = lines_of(&terminal);
    let joined = lines.join("\n");
    assert!(joined.contains("> Turn stock"), "{joined}");
    assert!(joined.contains("o Turn stock"), "{joined}");
    assert!(!joined.contains("> o"), "{joined}");
    let (_, key_y) = find(&terminal, "Up/Down: Choose").expect("key line");
    let above: String = lines[usize::from(key_y) - 1]
        .chars()
        .filter(|ch| *ch != '|')
        .collect();
    assert!(
        above.trim().is_empty(),
        "no blank row above key line: {above:?}\n{joined}"
    );
}

#[test]
fn the_key_line_fits_at_100_by_30_and_never_widens_the_box_in_every_offered_locale() {
    let inactive = entry(BoardInput::Command(BoardCommand::Hint), false, Some("no"));
    let active = entry(BoardInput::Command(BoardCommand::Stock), true, None);
    for locale in Locale::offered() {
        set_locale(locale);
        let mut state = MovesWindow::new(vec![active.clone(), inactive.clone()]);
        let arrows = [Nav::Up, Nav::Down].map(|nav| primary_key(nav).unwrap_or_default());
        let choose = labelled(&arrows.join("/"), &t(CHOOSE_KEY));
        let run = keyed(Nav::Select, &active.label);
        let close = keyed(Nav::Select, &t("menu.footer.close"));
        let mut frames = Vec::new();
        for enter in [Some(run), None, Some(close)] {
            let line = [Some(choose.clone()), enter].into_iter().flatten();
            let expected = line.collect::<Vec<_>>().join("   ");
            let text = rendered_at(&state, locale);
            assert!(
                contains_wrapped(&text, &expected),
                "{locale:?}: {expected:?} is cut off at 100x30:
{text}"
            );
            let area = Rect::new(0, 0, 100, 30);
            frames.push(geometry_for(area, &state, InterfaceSize::default()).frame);
            state.focus += 1;
        }
        assert!(frames.iter().all(|frame| *frame == frames[0]), "{locale:?}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn an_entry_that_cannot_run_does_not_name_enter() {
    let state = MovesWindow::new(vec![entry(
        BoardInput::Command(BoardCommand::Hint),
        false,
        Some("no"),
    )]);
    assert!(!rendered_at(&state, Locale::EnUs).contains("Enter"));
}

#[test]
fn every_label_and_its_reasons_fit_the_window_at_100_by_30_in_every_offered_locale() {
    type Group = (&'static str, BoardInput, &'static [&'static str]);
    let stock = BoardInput::Command(BoardCommand::Stock);
    let select = BoardInput::Nav(Nav::Select);
    let quick = BoardInput::Command(BoardCommand::QuickMove);
    let waste = BoardInput::Command(BoardCommand::WasteQuickMove);
    let groups: [Group; 19] = [
        (
            "board.moves.label.turn_stock",
            stock,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_stock",
                "board.moves.reason.no_passes",
                "board.moves.reason.blocked",
            ],
        ),
        (
            "board.moves.label.deal",
            stock,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_deals",
                "board.moves.reason.empty_column",
                "board.moves.reason.blocked",
            ],
        ),
        (
            "board.moves.label.pick_up",
            select,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_target",
                "board.moves.reason.no_cards",
                "board.moves.reason.face_down",
                "board.moves.reason.covered",
                "board.moves.reason.invalid_sequence",
                "board.moves.reason.target_rejects",
                "board.moves.reason.not_enough_space",
                "board.moves.reason.not_a_pair",
                "board.moves.reason.no_partner",
                "board.moves.reason.too_many_cards",
                "board.moves.reason.merci_unavailable",
            ],
        ),
        (
            "board.moves.label.pick",
            select,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_target",
                "board.moves.reason.invalid_sequence",
                "board.moves.reason.not_a_pair",
                "board.moves.reason.no_partner",
                "board.moves.reason.too_many_cards",
            ],
        ),
        (
            "board.moves.label.drop",
            select,
            &["board.moves.reason.won", "board.moves.reason.carrying"],
        ),
        (
            "board.moves.label.remove",
            select,
            &["board.moves.reason.won", "board.moves.reason.carrying"],
        ),
        (
            "board.moves.label.quick",
            quick,
            &[
                "board.moves.reason.won",
                "board.moves.reason.no_quick",
                "board.moves.reason.quick_off",
            ],
        ),
        (
            "board.moves.label.foundation",
            quick,
            &[
                "board.moves.reason.won",
                "board.moves.reason.no_quick",
                "board.moves.reason.quick_off",
            ],
        ),
        (
            "board.moves.label.waste_quick",
            waste,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.blocked",
                "board.moves.reason.no_quick",
            ],
        ),
        (
            "board.moves.label.waste_foundation",
            waste,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.blocked",
                "board.moves.reason.no_quick",
            ],
        ),
        (
            "board.moves.label.waste_to_here",
            waste,
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_waste_card",
                "board.moves.reason.target_rejects",
            ],
        ),
        (
            "board.moves.label.put_back",
            BoardInput::Nav(Nav::Back),
            &["board.moves.reason.won", "board.moves.reason.not_carrying"],
        ),
        (
            "board.moves.label.hint",
            BoardInput::Command(BoardCommand::Hint),
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_hint",
            ],
        ),
        (
            "board.moves.label.winnable",
            BoardInput::Command(BoardCommand::Winnable),
            &["board.moves.reason.won", "board.moves.reason.no_check"],
        ),
        (
            "board.moves.label.redeal",
            BoardInput::Command(BoardCommand::Redeal),
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_redeals",
            ],
        ),
        (
            "board.moves.label.undo",
            BoardInput::Command(BoardCommand::Undo),
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.undo_off",
                "board.moves.reason.no_undo",
            ],
        ),
        (
            "board.moves.label.redo",
            BoardInput::Command(BoardCommand::Redo),
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.undo_off",
                "board.moves.reason.no_redo",
            ],
        ),
        (
            "board.moves.label.finish",
            BoardInput::Command(BoardCommand::Finish),
            &["board.moves.reason.won", "board.moves.reason.no_finish"],
        ),
        (
            "board.moves.label.best_move",
            BoardInput::Command(BoardCommand::BestMove),
            &[
                "board.moves.reason.won",
                "board.moves.reason.carrying",
                "board.moves.reason.no_hint",
            ],
        ),
    ];
    let no_reason: [(&str, BoardInput); 3] = [
        (
            "board.moves.label.restart",
            BoardInput::Command(BoardCommand::Restart),
        ),
        (
            "board.moves.label.new_game",
            BoardInput::Command(BoardCommand::NewGame),
        ),
        (
            "board.moves.label.export",
            BoardInput::Command(BoardCommand::Export),
        ),
    ];
    for locale in Locale::offered() {
        set_locale(locale);
        let empty = rendered_at(&MovesWindow::new(Vec::new()), locale);
        let title = t("board.moves.window_title").into_owned();
        assert!(
            contains_wrapped(&empty, &title),
            "{locale:?}: title {title:?} is cut off at 100x30"
        );
        for (label_key, action, reasons) in groups {
            let label = t(label_key).into_owned();
            let key = primary_key(action).unwrap_or_default();
            for reason_key in reasons {
                let reason = t(reason_key).into_owned();
                let state = MovesWindow::new(vec![MoveEntry {
                    action,
                    label: label.clone(),
                    key: key.clone(),
                    active: false,
                    reason: Some(reason.clone()),
                }]);
                let text = rendered_at(&state, locale);
                let expected = format!("{label}: {reason}");
                assert!(
                    contains_wrapped(&text, &expected),
                    "{locale:?} {label_key} {reason_key}: {expected:?} is cut off at 100x30:\n{text}"
                );
            }
        }
        for (label_key, action) in no_reason {
            let label = t(label_key).into_owned();
            let key = primary_key(action).unwrap_or_default();
            let state = MovesWindow::new(vec![MoveEntry {
                action,
                label: label.clone(),
                key,
                active: true,
                reason: None,
            }]);
            let text = rendered_at(&state, locale);
            assert!(
                contains_wrapped(&text, &label),
                "{locale:?} {label_key}: {label:?} is cut off at 100x30:\n{text}"
            );
        }
    }
    set_locale(Locale::EnUs);
}
