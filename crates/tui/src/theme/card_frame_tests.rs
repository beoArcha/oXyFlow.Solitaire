use ratatui::style::Color;

use super::Token::{BorderFocus, Hint, Selection, Target};
use super::ansi::{ansi16_rgb, ansi256_rgb, rgb_to_ansi256};
use super::contrast::{MIN_GRAPHIC_CONTRAST, contrast_ratio};
use super::{Theme, ThemeId, Token};
use crate::caps::ColorDepth;
use crate::settings::{CardFaceTint, ColorVision, TableColour};

const FRAME_MARKS: [Token; 4] = [BorderFocus, Selection, Target, Hint];

fn color_rgb(color: Color) -> [u8; 3] {
    match color {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(index) => ansi256_rgb(index),
        other => ansi16_rgb(other).unwrap_or_else(|| panic!("unexpected color {other:?}")),
    }
}

fn paper_color(theme: &Theme, tint: CardFaceTint) -> Color {
    theme
        .card_face_style(tint, Token::CardBlack)
        .bg
        .unwrap_or(Color::Reset)
}

fn hue_degrees(rgb: [u8; 3]) -> Option<f32> {
    let r = f32::from(rgb[0]) / 255.0;
    let g = f32::from(rgb[1]) / 255.0;
    let b = f32::from(rgb[2]) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta < 0.02 {
        return None;
    }
    let raw = if (max - r).abs() <= f32::EPSILON {
        let sector = (g - b) / delta;
        if g < b { sector + 6.0 } else { sector }
    } else if (max - g).abs() <= f32::EPSILON {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    Some(raw * 60.0)
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let diff = (a - b).abs();
    diff.min(360.0 - diff)
}

fn assert_theme_frame_contrast(
    id: ThemeId,
    depth: ColorDepth,
    vision: ColorVision,
    low_vision: bool,
) {
    let theme = Theme::new(id, depth)
        .with_color_vision(vision)
        .with_low_vision(low_vision);
    for tint in CardFaceTint::ALL {
        let expected_bg = paper_color(&theme, tint);
        let bg_rgb = color_rgb(expected_bg);
        for token in FRAME_MARKS {
            let style = theme.card_frame_style(tint, token);
            let label = format!("{id:?} {depth:?} {vision:?} low={low_vision} {tint:?} {token:?}");
            assert_eq!(style.bg, Some(expected_bg), "{label}: bg must match paper");
            let fg_rgb = color_rgb(style.fg.unwrap_or(Color::Reset));
            let ratio = contrast_ratio(fg_rgb, bg_rgb);
            assert!(
                ratio >= MIN_GRAPHIC_CONTRAST,
                "{label}: contrast {ratio:.2} (< {MIN_GRAPHIC_CONTRAST})"
            );
            if vision == ColorVision::Monochrome {
                assert!(
                    fg_rgb[0] == fg_rgb[1] && fg_rgb[1] == fg_rgb[2],
                    "{label}: monochrome frame must stay gray, got {fg_rgb:?}"
                );
            }
        }
    }
}

#[test]
fn card_frame_meets_mark_contrast_on_every_paper_depth_vision_and_low_vision() {
    for id in ThemeId::ALL {
        for depth in [
            ColorDepth::Ansi16,
            ColorDepth::Ansi256,
            ColorDepth::TrueColor,
        ] {
            for vision in ColorVision::ALL {
                for low_vision in [false, true] {
                    assert_theme_frame_contrast(id, depth, vision, low_vision);
                }
            }
        }
    }
}

fn assert_theme_frame_hue(id: ThemeId, vision: ColorVision) {
    let theme = Theme::new(id, ColorDepth::TrueColor).with_color_vision(vision);
    for tint in CardFaceTint::ALL {
        let bg = color_rgb(paper_color(&theme, tint));
        for token in FRAME_MARKS {
            let origin = theme.resolved_palette().swatch(token).rgb;
            let style = theme.card_frame_style(tint, token);
            let adapted = color_rgb(style.fg.unwrap_or(Color::Reset));
            let label = format!("{id:?} {vision:?} {tint:?} {token:?}");
            if contrast_ratio(origin, bg) >= MIN_GRAPHIC_CONTRAST {
                assert_eq!(
                    adapted, origin,
                    "{label}: passing color must stay unchanged"
                );
            } else if let (Some(h1), Some(h2)) = (hue_degrees(origin), hue_degrees(adapted)) {
                assert!(
                    hue_distance(h1, h2) <= 6.0,
                    "{label}: hue drifted from {h1:.1} to {h2:.1} ({origin:?} -> {adapted:?})"
                );
            }
        }
    }
}

#[test]
fn card_frame_keeps_passing_colors_and_preserves_hue_when_adapting_lightness() {
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            assert_theme_frame_hue(id, vision);
        }
    }
}

fn assert_slot_frame_contrast(theme: &Theme, label: &str, monochrome: bool) {
    let expected_bg = theme.color(Token::Table);
    let bg_rgb = color_rgb(expected_bg);
    for token in FRAME_MARKS {
        let style = theme.slot_frame_style(token);
        assert_eq!(
            style.bg,
            Some(expected_bg),
            "{label} {token:?}: bg must match table"
        );
        let fg_rgb = color_rgb(style.fg.unwrap_or(Color::Reset));
        let ratio = contrast_ratio(fg_rgb, bg_rgb);
        assert!(
            ratio >= MIN_GRAPHIC_CONTRAST,
            "{label} {token:?}: contrast {ratio:.2} (< {MIN_GRAPHIC_CONTRAST})"
        );
        if monochrome {
            assert!(
                fg_rgb[0] == fg_rgb[1] && fg_rgb[1] == fg_rgb[2],
                "{label} {token:?}: monochrome slot frame must stay gray, got {fg_rgb:?}"
            );
        }
    }
}

fn assert_theme_slot_contrast(id: ThemeId, depth: ColorDepth, vision: ColorVision, low: bool) {
    let base = Theme::new(id, depth)
        .with_color_vision(vision)
        .with_low_vision(low);
    for colour in TableColour::ALL {
        if depth == ColorDepth::Ansi256
            && vision != ColorVision::Normal
            && colour != TableColour::Theme
        {
            continue;
        }
        let theme = base.with_table(colour);
        let label = format!("{id:?} {depth:?} {vision:?} low={low} {colour:?}");
        assert_slot_frame_contrast(&theme, &label, vision == ColorVision::Monochrome);
    }
}

#[test]
fn slot_frame_meets_mark_contrast_on_every_table_depth_vision_and_low_vision() {
    for id in ThemeId::ALL {
        for depth in [
            ColorDepth::Ansi16,
            ColorDepth::Ansi256,
            ColorDepth::TrueColor,
        ] {
            for vision in ColorVision::ALL {
                for low_vision in [false, true] {
                    assert_theme_slot_contrast(id, depth, vision, low_vision);
                }
            }
        }
    }
}

#[test]
fn card_frame_at_256_colors_uses_indexed_colors_matching_card_paper() {
    let theme = Theme::new(ThemeId::Dark, ColorDepth::Ansi256);
    for tint in CardFaceTint::ALL {
        let paper = paper_color(&theme, tint);
        let style = theme.card_frame_style(tint, Token::BorderFocus);
        assert_eq!(style.bg, Some(paper));
        let Some(Color::Indexed(index)) = style.fg else {
            panic!("expected ANSI-256 index for {tint:?}, got {:?}", style.fg);
        };
        let bg_rgb = color_rgb(paper);
        let paper_index = rgb_to_ansi256(bg_rgb[0], bg_rgb[1], bg_rgb[2]);
        assert_eq!(paper, Color::Indexed(paper_index));
        assert!(contrast_ratio(ansi256_rgb(index), ansi256_rgb(paper_index)) >= 3.0);
    }
}
