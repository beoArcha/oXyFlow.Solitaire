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
    let label = format!("{id:?} {depth:?} {vision:?} low={low_vision}");
    let palette = theme.resolved_palette();
    assert_token_pairs(palette, builder::text_target(id, low_vision), &label);
    assert_field_edge(&theme, &theme, &label);
}

/// The edge of the field in `table` against `around`, the theme of the screen around the field,
/// which also draws the frame.
fn assert_field_edge(table: &Theme, around: &Theme, label: &str) {
    let (fg, bg) = table.resolved_palette().field_edge_pair();
    let edge = if table.field_edge() { around } else { table };
    let ratio = contrast_ratio(
        edge.resolved_palette().swatch(fg).rgb,
        around.resolved_palette().swatch(bg).rgb,
    );
    assert!(
        ratio >= 3.0,
        "{label}: edge {fg:?} on {bg:?} is {ratio:.2} (< 3.0)"
    );
}

fn assert_token_pairs(palette: &Palette, target: f32, label: &str) {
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
}

#[test]
fn every_contrast_pair_reaches_its_target_on_resolved_true_color_and_256_colors() {
    for id in ThemeId::ALL {
        for (depth, vision, low_vision) in modes() {
            assert_theme_pairs(id, depth, vision, low_vision);
        }
    }
}

/// The 256-color fit of one table takes tens of milliseconds, so the vision modes are walked at true
/// color only.
#[test]
fn every_table_colour_keeps_its_pairs_and_the_edge_of_the_field_on_true_color_and_256_colors() {
    for id in ThemeId::ALL {
        for (depth, vision, low_vision) in modes() {
            if depth == ColorDepth::Ansi256 && vision != ColorVision::Normal {
                continue;
            }
            let theme = theme_for(id, depth, vision, low_vision);
            let target = builder::text_target(id, low_vision);
            for colour in TableColour::ALL {
                let label = format!("{id:?} {depth:?} {vision:?} low={low_vision} {colour:?}");
                let table = theme.with_table(colour);
                assert_token_pairs(table.resolved_palette(), target, &label);
                assert_field_edge(&table, &theme, &label);
            }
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
fn a_custom_palette_with_a_closer_ground_candidate_does_not_panic_and_keeps_limits_or_falls_back() {
    let mut palette = ThemeId::Light.palette();
    let light = super::palette::swatch(172, 172, 172, Color::White);
    let black = super::palette::swatch(0, 0, 0, Color::Black);
    let white = super::palette::swatch(255, 255, 255, Color::White);
    let table = super::palette::swatch(90, 90, 90, Color::Black);
    palette.set(Token::Background, light);
    palette.set(Token::Surface, light);
    palette.set(Token::Text, black);
    palette.set(Token::TextMuted, black);
    palette.set(Token::Accent, black);
    palette.set(Token::Border, black);
    palette.set(Token::BorderFocus, black);
    palette.set(Token::FocusFg, white);
    palette.set(Token::FocusBg, black);
    palette.set(Token::Error, black);
    palette.set(Token::Success, black);
    palette.set(Token::Table, table);
    palette.set(Token::TableText, white);
    palette.set(Token::Slot, white);
    palette.set(Token::CardFace, white);
    palette.set(Token::CardBack, black);
    palette.set(Token::CardBackMark, white);
    palette.set(Token::CardRed, black);
    palette.set(Token::CardBlack, black);
    palette.set(Token::Target, white);
    palette.set(Token::Selection, white);
    palette.set(Token::Hint, white);
    palette.set(Token::AuraFocus, white);
    palette.set(Token::AuraCarry, white);
    palette.field_edge = false;
    assert!(validate_contrast(&palette, 4.5).is_ok());
    let theme = Theme::for_settings(ThemeId::Custom, Some(palette), ColorDepth::Ansi256);
    let logical = *theme.palette();
    let resolved = *theme.resolved_palette();
    let nearest = Token::ALL.iter().all(|&token| {
        let [r, g, b] = logical.swatch(token).rgb;
        resolved.swatch(token).rgb == ansi::ansi256_rgb(ansi::rgb_to_ansi256(r, g, b))
    });
    let keeps_limits =
        TEXT_PAIRS.iter().all(|&(fg, bg)| {
            contrast_ratio(resolved.swatch(fg).rgb, resolved.swatch(bg).rgb) >= 4.5
        }) && GRAPHIC_PAIRS.into_iter().chain(MARK_PAIRS).all(|(fg, bg)| {
            contrast_ratio(resolved.swatch(fg).rgb, resolved.swatch(bg).rgb) >= 3.0
        }) && {
            let (fg, bg) = resolved.field_edge_pair();
            contrast_ratio(resolved.swatch(fg).rgb, resolved.swatch(bg).rgb) >= 3.0
        };
    assert!(
        nearest || keeps_limits,
        "a custom palette must keep the limits or fall back to nearest colors"
    );
}

#[test]
fn a_palette_that_cannot_keep_its_limits_falls_back_to_nearest_256_colors_without_panicking() {
    let palette = ThemeId::Dark.palette();
    let impossible_target = 22.0;
    let resolved =
        super::resolve::resolve_palette(&palette, ColorDepth::Ansi256, impossible_target, None);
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
            super::resolve::resolve_palette(&palette, depth, impossible_target, None),
            palette
        );
    }
}

#[test]
fn a_table_fitted_at_256_colors_is_remembered_only_for_its_own_theme_and_colour() {
    let dark = Theme::new(ThemeId::Dark, ColorDepth::Ansi256);
    let nord = Theme::new(ThemeId::Nord, ColorDepth::Ansi256);
    for (theme, colour) in [
        (dark, TableColour::Red),
        (dark, TableColour::Red),
        (dark, TableColour::Blue),
        (nord, TableColour::Blue),
        (dark, TableColour::Red),
    ] {
        assert_eq!(theme.with_table(colour), theme.fit_table(colour));
    }
}

#[test]
fn a_player_theme_with_a_faint_border_frames_the_field_in_its_text_color() {
    let mut palette = ThemeId::Dark.palette();
    std::mem::swap(&mut palette.background, &mut palette.surface);
    palette.table.rgb = [50, 132, 92];
    for ink in [
        &mut palette.table_text,
        &mut palette.aura_focus,
        &mut palette.aura_carry,
        &mut palette.slot,
        &mut palette.card_back,
        &mut palette.target,
        &mut palette.selection,
        &mut palette.hint,
    ] {
        ink.rgb = [255, 255, 255];
    }
    palette.border.rgb = [106, 106, 106];
    let loads = manifest::validate_contrast(&palette, ThemeId::Custom.contrast_target());
    assert!(loads.is_ok(), "{loads:?}");
    let theme = Theme::for_settings(ThemeId::Custom, Some(palette), ColorDepth::TrueColor);
    assert!(theme.with_table(TableColour::Red).field_edge());
    assert_eq!(theme.field_frame(), Token::Text);
    let built_in = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    assert_eq!(built_in.field_frame(), Token::Border);
}
