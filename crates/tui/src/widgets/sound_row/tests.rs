use std::time::Instant;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Cell;
use ratatui::style::Color;

use super::*;
use crate::app::FontFacts;
use crate::audio::AudioStatus;
use crate::caps::ColorDepth;
use crate::glyphs::Glyphs;
use crate::settings::{GlyphMode, Settings};
use crate::test_support::TRUE_COLOR;
use crate::theme::ansi::{ansi16_rgb, ansi256_rgb};
use crate::theme::contrast::contrast_ratio;
use crate::theme::vision::delta_e;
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

/// The cells of the opening bracket, the filled part and the empty part of a row at 50 percent
/// drawn in `style`.
fn track_cells(theme: &Theme, unicode: bool, style: Style, live: bool) -> [Cell; 3] {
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
        waiting_games: &[],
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
    let open = open.expect("the row has a track");
    let buffer = terminal.backend().buffer();
    [open, open + 1, open + TRACK_WIDTH].map(|column| buffer[(column, 0)].clone())
}

/// The least CIE76 difference of two colors that are clearly not the same.
const CLEAR_DIFFERENCE: f32 = 20.0;
/// The least contrast of a graphic with what it stands on.
const GRAPHIC_CONTRAST: f32 = 3.0;

fn rgb(color: Color) -> [u8; 3] {
    match color {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(index) => ansi256_rgb(index),
        named => ansi16_rgb(named).expect("a named color"),
    }
}

fn each_theme(mut check: impl FnMut(&Theme, &str)) {
    for id in ThemeId::ALL {
        for depth in DEPTHS {
            for vision in ColorVision::ALL {
                for low_vision in [false, true] {
                    let theme = Theme::new(id, depth)
                        .with_color_vision(vision)
                        .with_low_vision(low_vision);
                    check(&theme, &format!("{id:?} {depth:?} {vision:?} {low_vision}"));
                }
            }
        }
    }
}

#[test]
fn both_parts_of_the_track_are_seen_on_their_bar_and_differ_by_glyph_in_every_theme() {
    each_theme(|theme, place| {
        let muted = theme.style(Token::TextMuted, Token::Surface);
        for (style, live) in [
            (theme.focus(), true),
            (theme.focus(), false),
            (theme.base(), true),
            (theme.surface(), true),
            (muted, false),
        ] {
            for unicode in [true, false] {
                let [_, filled, empty] = track_cells(theme, unicode, style, live);
                assert_ne!(filled.symbol(), empty.symbol(), "{place} {style:?}");
                assert_ne!(filled.fg, filled.bg, "filled part: {place} {style:?}");
                assert_ne!(empty.fg, empty.bg, "empty part: {place} {style:?}");
                assert_ne!(filled.fg, empty.bg, "filled part on the bar: {place}");
            }
        }
    });
}

#[test]
fn the_track_on_the_focus_bar_is_a_slot_whose_parts_stand_out_in_every_theme() {
    each_theme(|theme, place| {
        for unicode in [true, false] {
            let cells = track_cells(theme, unicode, theme.focus(), true);
            let slot = rgb(theme.color(Token::Surface));
            let bar = rgb(theme.color(Token::FocusBg));
            for cell in &cells {
                assert_eq!(rgb(cell.bg), slot, "{place}");
                let contrast = contrast_ratio(rgb(cell.fg), slot);
                assert!(contrast >= GRAPHIC_CONTRAST, "{place}: {contrast}");
            }
            let filled = rgb(cells[1].fg);
            assert!(
                delta_e(filled, bar) >= CLEAR_DIFFERENCE
                    || contrast_ratio(slot, bar) >= GRAPHIC_CONTRAST,
                "{place}: neither the filled part nor the slot around it stands out from the bar"
            );
        }
    });
}

#[test]
fn the_filled_part_is_the_accent_except_on_the_focus_bar_and_on_a_dead_row() {
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let muted = theme.style(Token::TextMuted, Token::Surface);
    for (style, live, expected) in [
        (theme.surface(), true, Token::Accent),
        (theme.focus(), true, Token::Text),
        (theme.focus(), false, Token::TextMuted),
        (muted, false, Token::TextMuted),
    ] {
        let [_, filled, _] = track_cells(&theme, true, style, live);
        assert_eq!(filled.fg, theme.color(expected), "{expected:?}");
    }
}
