use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Modifier;

use super::button::{Button, Focus, place, split_rows};
use super::heading::{draw_screen_title, draw_section, window_title};
use super::keys::{KeyLine, keyed, labelled};
use super::*;
use crate::action::{Action, BoardCommand, Nav};
use crate::audio::AudioStatus;
use crate::clock::Instant;
use crate::console::FontFacts;
use crate::glyphs::Glyphs;
use crate::i18n::{Locale, set_locale};
use crate::settings::{GlyphMode, Settings};
use crate::test_support::{PLAIN, TRUE_COLOR, buffer_lines};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::footer::{self, FooterMap, Segment};

const ROW: Rect = Rect::new(0, 0, 60, 1);

fn drawn(mode: GlyphMode, draw: impl FnOnce(&mut ratatui::Frame, &ViewCtx<'_>)) -> Buffer {
    let caps = match mode {
        GlyphMode::Ascii => PLAIN,
        _ => TRUE_COLOR,
    };
    let ctx = ViewCtx {
        theme: &Theme::new(ThemeId::Dark, caps.color),
        glyphs: &Glyphs::new(mode),
        settings: &Settings::default(),
        caps: &caps,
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
    let mut terminal =
        Terminal::new(TestBackend::new(ROW.width, ROW.height)).expect("a test terminal");
    terminal
        .draw(|frame| draw(frame, &ctx))
        .expect("the part is drawn");
    terminal.backend().buffer().clone()
}

fn line(buffer: &Buffer) -> String {
    buffer_lines(buffer).join("").trim().to_owned()
}

#[test]
fn a_hint_starts_with_its_keys_and_ends_with_its_label_in_every_language() {
    for locale in Locale::offered() {
        set_locale(locale);
        let hint = labelled("Enter", "Open");
        assert!(hint.starts_with("Enter"), "{locale:?}: {hint}");
        assert!(hint.ends_with(" Open"), "{locale:?}: {hint}");
        assert!(hint.contains(':'), "{locale:?}: {hint}");
    }
    set_locale(Locale::EnUs);
}

#[test]
fn a_key_that_needs_shift_is_spelled_with_it() {
    set_locale(Locale::EnUs);
    assert_eq!(keyed(BoardCommand::Restart, "Restart"), "Shift+R: Restart");
    assert_eq!(keyed(BoardCommand::NewGame, "New game"), "n: New game");
}

#[test]
fn a_button_keeps_its_width_and_shows_its_focus_without_color() {
    for (mode, focused) in [
        (GlyphMode::Unicode, "► Yes ◄"),
        (GlyphMode::Ascii, "> Yes <"),
    ] {
        for (focus, text, reversed) in [
            (Focus::Elsewhere, "[ Yes ]", false),
            (Focus::Waiting, focused, false),
            (Focus::Here, focused, true),
        ] {
            let button = Button::new("Yes");
            let rect = Rect::new(0, 0, button.width(), 1);
            let buffer = drawn(mode, |frame, ctx| {
                button.draw(frame, rect, focus, Ground::Window, ctx);
            });
            assert_eq!(line(&buffer), text, "{mode:?} {focus:?}");
            assert_eq!(crate::text::columns_of(text), rect.width);
            let modifier = buffer[(2, 0)].modifier;
            assert_eq!(modifier.contains(Modifier::REVERSED), reversed);
        }
    }
}

#[test]
fn a_covered_button_centres_its_word_and_waits_for_the_focus() {
    set_locale(Locale::EnUs);
    let button = Button::with_key(Nav::Back, "Back");
    let rect = Rect::new(0, 0, button.width(), 1);
    for (focus, text) in [
        (Focus::Elsewhere, "[   Back    ]"),
        (Focus::Here, "►   Back    ◄"),
    ] {
        let buffer = drawn(GlyphMode::Unicode, |frame, ctx| {
            let covered = ViewCtx {
                keys_covered: true,
                ..*ctx
            };
            button.draw(frame, rect, focus, Ground::Window, &covered);
        });
        assert_eq!(line(&buffer), text);
        assert!(!buffer[(0, 0)].modifier.contains(Modifier::REVERSED));
    }
}

#[test]
fn buttons_that_do_not_fit_one_row_take_two_centred_ones() {
    let widths = [10, 10, 10, 10];
    assert_eq!(split_rows(&widths, 2, 46), [&widths[..]]);
    let rows = split_rows(&widths, 2, 45);
    assert_eq!(rows, [&widths[..3], &widths[3..]]);
    let places = place(Rect::new(0, 5, 44, 2), &rows, 2);
    let corners: Vec<(u16, u16)> = places.iter().map(|rect| (rect.x, rect.y)).collect();
    assert_eq!(corners, [(5, 5), (17, 5), (29, 5), (17, 6)]);
}

#[test]
fn the_keys_of_a_hint_are_marked_wherever_they_stand() {
    let buffer = drawn(GlyphMode::Unicode, |frame, ctx| {
        let hint = Segment::keyed("Open: Enter!".to_owned(), 6..11, None);
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        footer::draw(frame, ROW, &[hint], Alignment::Left, muted, ctx);
    });
    let theme = Theme::new(ThemeId::Dark, TRUE_COLOR.color);
    let accent = theme.color(Token::Accent);
    let marked: Vec<u16> = (0..12).filter(|x| buffer[(*x, 0)].fg == accent).collect();
    assert_eq!(marked, [6, 7, 8, 9, 10]);
}

fn key_line(width: u16) -> (String, FooterMap) {
    set_locale(Locale::EnUs);
    let mut map = FooterMap::default();
    let buffer = drawn(GlyphMode::Unicode, |frame, ctx| {
        map = KeyLine::default()
            .several(&[Nav::Up, Nav::Down], "Choose")
            .one(Nav::FocusNext, "Buttons")
            .may_drop()
            .one(Nav::Select, "Open")
            .draw(frame, Rect { width, ..ROW }, Ground::Screen, ctx);
    });
    (line(&buffer), map)
}

#[test]
fn a_key_line_joins_the_keys_of_one_label_and_offers_the_single_keys_to_the_mouse() {
    let (text, map) = key_line(ROW.width);
    assert_eq!(text, "Up/Down: Choose   Tab: Buttons   Enter: Open");
    let actions: Vec<Action> = map.entries.iter().map(|entry| entry.action).collect();
    assert_eq!(
        actions,
        [Action::Nav(Nav::FocusNext), Action::Nav(Nav::Select)]
    );
}

#[test]
fn a_narrow_key_line_drops_only_what_may_go() {
    assert_eq!(key_line(30).0, "Tab: Buttons   Enter: Open");
    assert_eq!(key_line(15).0, "Enter: Open");
}

/// The entry of Left, Right and Enter on a row of `width` columns, with the pointer in `column`.
fn change_entry(width: u16, column: u16) -> (Buffer, FooterMap) {
    set_locale(Locale::EnUs);
    let mut map = FooterMap::default();
    let buffer = drawn(GlyphMode::Unicode, |frame, ctx| {
        let pointed = ViewCtx {
            pointer: Some((column, 0)),
            ..*ctx
        };
        map = KeyLine::default().sideways_and_enter("Change").draw(
            frame,
            Rect { width, ..ROW },
            Ground::Screen,
            &pointed,
        );
    });
    (buffer, map)
}

#[test]
fn only_the_enter_part_of_a_change_entry_answers_the_mouse() {
    let text = "Left/Right/Enter: Change";
    let width = crate::text::columns_of(text);
    let enter = 11;
    for column in 0..width {
        let (buffer, map) = change_entry(width, column);
        assert_eq!(line(&buffer), text);
        let on_enter = column >= enter;
        let action = on_enter.then_some(Action::Nav(Nav::Select));
        assert_eq!(map.action_at((column, 0)), action, "{column}");
        for x in 0..width {
            let reversed = buffer[(x, 0)].modifier.contains(Modifier::REVERSED);
            assert_eq!(reversed, on_enter && x >= enter, "{column} {x}");
        }
    }
}

#[test]
fn a_change_entry_without_room_names_enter_alone() {
    let (buffer, map) = change_entry(23, 0);
    assert_eq!(line(&buffer), "Enter: Change");
    let entry = map.entries[0];
    assert_eq!((entry.col_start, entry.col_end), (5, 18));
}

#[test]
fn a_target_that_is_cut_off_is_no_target() {
    let mut map = FooterMap::default();
    drawn(GlyphMode::Unicode, |frame, ctx| {
        let hint = Segment::keyed("Left/Enter: Change".to_owned(), 0..10, None)
            .with_target(Action::Nav(Nav::Select), 5);
        let area = Rect { width: 5, ..ROW };
        let style = ctx.theme.base();
        map = footer::draw(frame, area, &[hint], Alignment::Left, style, ctx);
    });
    assert_eq!(map.entries, []);
}

#[test]
fn every_key_name_of_a_line_is_drawn_apart_from_its_label() {
    set_locale(Locale::EnUs);
    let buffer = drawn(GlyphMode::Unicode, |frame, ctx| {
        KeyLine::default()
            .several(&[Nav::Up, Nav::Down], "Choose")
            .draw(frame, Rect { width: 15, ..ROW }, Ground::Screen, ctx);
    });
    let theme = Theme::new(ThemeId::Dark, TRUE_COLOR.color);
    assert_eq!(buffer[(6, 0)].fg, theme.color(Token::Accent));
    assert_eq!(buffer[(7, 0)].fg, theme.color(Token::TextMuted));
}

#[test]
fn the_headings_are_bold_and_told_apart_by_their_place() {
    let screen = drawn(GlyphMode::Unicode, |frame, ctx| {
        draw_screen_title(frame, ROW, "Titles", ctx);
    });
    let section = drawn(GlyphMode::Unicode, |frame, ctx| {
        draw_section(frame, ROW, "Titles", Ground::Screen, ctx);
    });
    let window = drawn(GlyphMode::Unicode, |frame, ctx| {
        frame.render_widget(window_title("Titles", ctx), ROW);
    });
    for (buffer, column) in [(screen, 27), (section, 0), (window, 1)] {
        assert_eq!(buffer[(column, 0)].symbol(), "T");
        assert!(buffer[(column, 0)].modifier.contains(Modifier::BOLD));
    }
}
