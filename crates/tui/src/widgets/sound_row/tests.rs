use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;

use super::*;
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::settings::{GlyphMode, Settings};
use crate::test_support::TRUE_COLOR;
use crate::theme::{ColorVision, Theme, ThemeId};

const DEPTHS: [ColorDepth; 3] = [
    ColorDepth::Ansi16,
    ColorDepth::Ansi256,
    ColorDepth::TrueColor,
];
const HALF: ChannelSettings = ChannelSettings {
    enabled: true,
    level: 50,
};

/// The first and the last cell of the track of a row at 50 percent drawn in `style`.
fn track_ends(theme: &Theme, unicode: bool, style: Style, live: bool) -> (Cell, Cell) {
    let glyphs = Glyphs::new(if unicode {
        GlyphMode::Unicode
    } else {
        GlyphMode::Ascii
    });
    let settings = Settings::default();
    let ctx = ViewCtx {
        theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &TRUE_COLOR,
        audio_status: AudioStatus::Ready,
        sound_styles: &[],
        saved: None,
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let text = value_text(HALF, TRACK_WIDTH, unicode, None);
    let mut terminal = Terminal::new(TestBackend::new(60, 1)).expect("a test terminal");
    terminal
        .draw(|frame| draw(frame, frame.area(), &text, style, live, &ctx))
        .expect("a test terminal draws");
    let open = text.find('[').map(|at| columns_of(&text[..at]));
    let first = open.expect("the row has a track") + 1;
    let buffer = terminal.backend().buffer();
    (
        buffer[(first, 0)].clone(),
        buffer[(first + TRACK_WIDTH - 1, 0)].clone(),
    )
}

#[test]
fn both_parts_of_the_track_are_seen_on_their_bar_and_differ_by_glyph_in_every_theme() {
    for id in ThemeId::ALL {
        for depth in DEPTHS {
            for vision in ColorVision::ALL {
                for low_vision in [false, true] {
                    let theme = Theme::new(id, depth)
                        .with_color_vision(vision)
                        .with_low_vision(low_vision);
                    let muted = theme.style(Token::TextMuted, Token::Surface);
                    for (style, live) in [
                        (theme.focus(), true),
                        (theme.base(), true),
                        (theme.surface(), true),
                        (muted, false),
                    ] {
                        for unicode in [true, false] {
                            let (filled, empty) = track_ends(&theme, unicode, style, live);
                            let place =
                                format!("{id:?} {depth:?} {vision:?} {low_vision} {style:?}");
                            assert_ne!(filled.symbol(), empty.symbol(), "{place}");
                            assert_ne!(filled.fg, filled.bg, "filled part: {place}");
                            assert_ne!(empty.fg, empty.bg, "empty part: {place}");
                            assert_ne!(filled.fg, empty.bg, "filled part on the bar: {place}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn the_filled_part_is_the_accent_except_on_the_focus_bar_and_on_a_dead_row() {
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let muted = theme.style(Token::TextMuted, Token::Surface);
    for (style, live, expected) in [
        (theme.surface(), true, Token::Accent),
        (theme.focus(), true, Token::FocusFg),
        (muted, false, Token::TextMuted),
    ] {
        let (filled, _) = track_ends(&theme, true, style, live);
        assert_eq!(filled.fg, theme.color(expected), "{expected:?}");
    }
}
