//! Unavailable rows: no arrows, the dimmed style when they are not focused, and console font notes
//! that name only what the screen offers.

use ratatui::crossterm::event::KeyCode;

use super::super::tabs::Tab;
use super::{focus_in_tab, line_of, open_settings};
use crate::app::{CardFontState, FontFacts};
use crate::caps::ColorDepth;
use crate::i18n::{Locale, set_locale, t};
use crate::screens::settings::options::{Field, SoundField};
use crate::screens::settings::values::line;
use crate::settings::{Settings, TerminalKind};
use crate::test_support::sound_styles;
use crate::theme::{Theme, Token};

const ARROWS: Option<(&str, &str)> = Some(("◄", "►"));

fn unavailable_console_font() -> FontFacts {
    FontFacts {
        card_font: CardFontState::Unavailable,
        ..FontFacts::default()
    }
}

fn text_of(field: Field, audio_available: bool, facts: FontFacts) -> String {
    line(
        field,
        &Settings::default(),
        audio_available,
        &sound_styles(),
        (200, facts),
        ARROWS,
    )
}

#[test]
fn an_unavailable_row_takes_no_arrows_even_when_focused() {
    let text = text_of(Field::ConsoleFont, true, unavailable_console_font());
    let unavailable = t("settings.value.unavailable").into_owned();
    assert!(text.ends_with(&unavailable), "{text}");
    assert!(!text.contains('◄') && !text.contains('►'), "{text}");
}

#[test]
fn a_sound_row_without_a_device_takes_no_arrows_and_an_available_one_keeps_them() {
    let unavailable = text_of(
        Field::Sound(SoundField::FadesOnWin),
        false,
        FontFacts::default(),
    );
    assert!(
        !unavailable.contains('◄') && !unavailable.contains('►'),
        "{unavailable}"
    );
    let mut enabled_music = Settings::default();
    enabled_music.audio.game_music.enabled = true;
    let available = line(
        Field::Sound(SoundField::FadesOnWin),
        &enabled_music,
        true,
        &sound_styles(),
        (200, FontFacts::default()),
        ARROWS,
    );
    assert!(
        available.contains('◄') && available.contains('►'),
        "{available}"
    );
    let channel = text_of(
        Field::Sound(SoundField::GAME_MUSIC),
        false,
        FontFacts::default(),
    );
    assert!(!channel.contains("(unavailable)"), "{channel}");
}

#[test]
fn an_unavailable_row_is_dimmed_and_has_no_arrows_on_screen() {
    let label = t(Field::ConsoleFont.label_key()).into_owned();
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Display, Field::ConsoleFont);
    let focused = line_of(&mut h, &label);
    assert!(!focused.contains('◄'), "{focused}");
    assert_eq!(
        focused.matches('►').count(),
        1,
        "only the focus marker: {focused}"
    );

    h.press(KeyCode::Down);
    let plain = line_of(&mut h, &label);
    assert!(!plain.contains('◄') && !plain.contains('►'), "{plain}");
    assert!(
        plain.contains(t("settings.value.unavailable").as_ref()),
        "{plain}"
    );

    let theme = Theme::new(h.app.settings().theme, ColorDepth::TrueColor);
    let dimmed = theme.style(Token::TextMuted, Token::Background).fg;
    let (column, row) = h.find(&label).unwrap_or_default();
    let cell = &h.terminal.backend().buffer()[(column, row)];
    assert_eq!(Some(cell.fg), dimmed);
}

#[test]
fn a_focused_unavailable_row_keeps_the_focus_style() {
    let label = t(Field::ConsoleFont.label_key()).into_owned();
    let mut h = open_settings();
    focus_in_tab(&mut h, Tab::Display, Field::ConsoleFont);
    let theme = Theme::new(h.app.settings().theme, ColorDepth::TrueColor);
    let (column, row) = h.find(&label).unwrap_or_default();
    let cell = &h.terminal.backend().buffer()[(column, row)];
    assert_eq!(Some(cell.fg), theme.focus().fg);
}

#[test]
fn the_console_font_notes_name_only_what_the_screen_offers_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let symbols_row = t(Field::Glyphs.label_key()).into_owned();
        let facts = |terminal| FontFacts {
            terminal,
            ..unavailable_console_font()
        };
        let windows_terminal = Field::ConsoleFont.describe(facts(TerminalKind::WindowsTerminal));
        let other = Field::ConsoleFont.describe(facts(TerminalKind::Linux));
        assert!(windows_terminal.contains("oXySol Mono"), "{}", locale.id());
        assert!(other.contains(&symbols_row), "{}: {other}", locale.id());
        assert!(!other.contains("oXySol Mono"), "{}: {other}", locale.id());
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_font_hints_name_both_fonts_in_every_locale() {
    for locale in Locale::offered() {
        set_locale(locale);
        let windows_terminal = Field::ConsoleFont.describe(FontFacts {
            terminal: TerminalKind::WindowsTerminal,
            ..unavailable_console_font()
        });
        let hint = t("settings.graphics.hint_windows_terminal");
        let declined = t("settings.graphics.declined");
        let value = t("settings.glyph.font");
        assert!(
            declined.contains(value.as_ref()),
            "{} declined lacks {value}: {declined}",
            locale.id()
        );
        for (place, text) in [
            ("console_font_wt", windows_terminal.as_str()),
            ("hint_windows_terminal", hint.as_ref()),
            ("declined", declined.as_ref()),
        ] {
            for font in ["oXySol Mono", "oXySol Symbols"] {
                assert!(
                    text.contains(font),
                    "{} {place} lacks {font}: {text}",
                    locale.id()
                );
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn window_size_is_unavailable_unless_owned_classic_console() {
    let unavailable = t("settings.value.unavailable").into_owned();
    for facts in [
        FontFacts::default(),
        FontFacts {
            terminal: TerminalKind::ClassicConsole,
            owns_window: false,
            ..FontFacts::default()
        },
        FontFacts {
            terminal: TerminalKind::WindowsTerminal,
            owns_window: true,
            ..FontFacts::default()
        },
    ] {
        let text = text_of(Field::WindowSize, true, facts);
        assert!(text.ends_with(&unavailable), "{facts:?}: {text}");
        assert!(!text.contains('◄') && !text.contains('►'), "{text}");
    }

    let available = text_of(
        Field::WindowSize,
        true,
        FontFacts {
            terminal: TerminalKind::ClassicConsole,
            owns_window: true,
            ..FontFacts::default()
        },
    );
    assert!(
        available.contains('◄') && available.contains('►'),
        "{available}"
    );
    assert!(available.contains("130x40"), "{available}");
}
