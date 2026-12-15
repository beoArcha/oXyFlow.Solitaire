use oxysol_core::Suit;
use ratatui::style::Color;

use super::ansi;
use super::contrast::contrast_ratio;
use super::*;

fn emitted_rgb(color: Color) -> [u8; 3] {
    match color {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(index) => ansi::ansi256_rgb(index),
        other => panic!("unexpected color {other:?}"),
    }
}

fn theme_for(id: ThemeId, depth: ColorDepth, vision: ColorVision, low_vision: bool) -> Theme {
    Theme::new(id, depth)
        .with_color_vision(vision)
        .with_low_vision(low_vision)
}

fn modes() -> Vec<(ColorDepth, ColorVision, bool)> {
    let mut modes = Vec::new();
    for depth in [ColorDepth::TrueColor, ColorDepth::Ansi256] {
        for vision in ColorVision::ALL {
            for low_vision in [false, true] {
                modes.push((depth, vision, low_vision));
            }
        }
    }
    modes
}

fn assert_theme_pairs(id: ThemeId, depth: ColorDepth, vision: ColorVision, low_vision: bool) {
    let theme = theme_for(id, depth, vision, low_vision);
    let palette = theme.resolved_palette();
    let target = if low_vision {
        7.0
    } else {
        id.contrast_target()
    };
    let label = format!("{id:?} {depth:?} {vision:?} low={low_vision}");
    for (fg, bg) in TEXT_PAIRS {
        let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
        assert!(
            ratio >= target,
            "{label}: {fg:?} on {bg:?} is {ratio:.2} (< {target})"
        );
    }
    for (fg, bg) in GRAPHIC_PAIRS.into_iter().chain(MARK_PAIRS) {
        let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
        assert!(
            ratio >= 3.0,
            "{label}: {fg:?} on {bg:?} is {ratio:.2} (< 3.0)"
        );
    }
    let (fg, bg) = palette.field_edge_pair();
    let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
    assert!(
        ratio >= 3.0,
        "{label}: edge {fg:?} on {bg:?} is {ratio:.2} (< 3.0)"
    );
}

#[test]
fn every_contrast_pair_reaches_its_target_on_resolved_true_color_and_256_colors() {
    for id in ThemeId::ALL {
        for (depth, vision, low_vision) in modes() {
            assert_theme_pairs(id, depth, vision, low_vision);
        }
    }
}

fn assert_tint_pairs(theme: &Theme, tint: CardFaceTint, target: f32, label: &str) {
    for suit in [Token::CardRed, Token::CardBlack] {
        let style = theme.card_face_style(tint, suit);
        let fg = emitted_rgb(style.fg.unwrap_or(Color::Reset));
        let bg = emitted_rgb(style.bg.unwrap_or(Color::Reset));
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= target,
            "{label} {tint:?} {suit:?}: {ratio:.2} (< {target})"
        );
    }
    for suit in [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs] {
        let style = theme.card_suit_style(tint, suit, true);
        let fg = emitted_rgb(style.fg.unwrap_or(Color::Reset));
        let bg = emitted_rgb(style.bg.unwrap_or(Color::Reset));
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= target,
            "{label} four-color {tint:?} {suit:?}: {ratio:.2} (< {target})"
        );
    }
}

fn assert_card_face_pairs(id: ThemeId, depth: ColorDepth, vision: ColorVision, low_vision: bool) {
    let theme = theme_for(id, depth, vision, low_vision);
    let base = if low_vision {
        7.0
    } else {
        id.contrast_target()
    };
    let label = format!("{id:?} {depth:?} {vision:?} low={low_vision}");
    for tint in CardFaceTint::ALL {
        let target = if tint == CardFaceTint::Theme {
            base
        } else {
            7.0
        };
        assert_tint_pairs(&theme, tint, target, &label);
    }
}

#[test]
fn every_card_face_pair_reaches_its_target_on_resolved_true_color_and_256_colors() {
    for id in ThemeId::ALL {
        for (depth, vision, low_vision) in modes() {
            assert_card_face_pairs(id, depth, vision, low_vision);
        }
    }
}

#[test]
fn a_palette_that_cannot_keep_its_limits_falls_back_to_nearest_256_colors_without_panicking() {
    let palette = ThemeId::Dark.palette();
    let impossible_target = 22.0;
    let resolved =
        super::resolve::resolve_palette(&palette, ColorDepth::Ansi256, impossible_target);
    for token in Token::ALL {
        let [r, g, b] = palette.swatch(token).rgb;
        assert_eq!(
            resolved.swatch(token).rgb,
            ansi::ansi256_rgb(ansi::rgb_to_ansi256(r, g, b)),
            "{token:?}"
        );
    }
    for depth in [ColorDepth::TrueColor, ColorDepth::Ansi16] {
        assert_eq!(
            super::resolve::resolve_palette(&palette, depth, impossible_target),
            palette
        );
    }
}
