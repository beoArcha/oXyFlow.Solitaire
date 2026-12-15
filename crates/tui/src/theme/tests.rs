use super::contrast::contrast_ratio;
use super::token_data::{TOKEN_DATA, TokenData, TokenKind};
use super::vision::{delta_e, remap, simulate};
use super::*;
use crate::settings::{CardFaceTint, ColorVision};

fn rgb(theme: ThemeId, token: Token) -> [u8; 3] {
    theme.palette().swatch(token).rgb
}

#[test]
fn every_text_pair_reaches_the_theme_target() {
    for id in ThemeId::ALL {
        for (fg, bg) in TEXT_PAIRS {
            let ratio = contrast_ratio(rgb(id, fg), rgb(id, bg));
            assert!(
                ratio >= id.contrast_target(),
                "{id:?}: {fg:?} on {bg:?} is {ratio}"
            );
        }
    }
}

#[test]
fn every_graphic_pair_reaches_three_to_one() {
    for id in ThemeId::ALL {
        for (fg, bg) in GRAPHIC_PAIRS {
            let ratio = contrast_ratio(rgb(id, fg), rgb(id, bg));
            assert!(ratio >= 3.0, "{id:?}: {fg:?} on {bg:?} is {ratio}");
        }
    }
}

#[test]
fn a_theme_without_the_field_frame_has_a_felt_that_reaches_three_to_one_on_the_background() {
    let framed: Vec<ThemeId> = ThemeId::ALL
        .into_iter()
        .filter(|id| id.palette().field_edge)
        .collect();
    assert!(framed.len() < ThemeId::ALL.len());
    for id in ThemeId::ALL.into_iter().filter(|id| !framed.contains(id)) {
        assert_eq!(
            id.palette().field_edge_pair(),
            (Token::Table, Token::Background)
        );
        let ratio = contrast_ratio(rgb(id, Token::Table), rgb(id, Token::Background));
        assert!(
            ratio >= 3.0,
            "{id:?}: the felt on the background is {ratio}"
        );
    }
}

#[test]
fn a_theme_with_the_field_frame_has_a_border_that_reaches_three_to_one_on_the_background() {
    for id in ThemeId::ALL
        .into_iter()
        .filter(|id| id.palette().field_edge)
    {
        assert_eq!(
            id.palette().field_edge_pair(),
            (Token::Border, Token::Background)
        );
        let ratio = contrast_ratio(rgb(id, Token::Border), rgb(id, Token::Background));
        assert!(ratio >= 3.0, "{id:?}: the field frame is {ratio}");
    }
}

#[test]
fn only_a_theme_whose_felt_is_the_background_draws_the_field_frame() {
    for id in ThemeId::ALL {
        let felt = contrast_ratio(rgb(id, Token::Table), rgb(id, Token::Background));
        assert_eq!(
            id.palette().field_edge,
            felt < 3.0,
            "{id:?}: felt is {felt}"
        );
    }
    assert!(ThemeId::HighContrast.palette().field_edge);
    assert!(!ThemeId::Dark.palette().field_edge);
    assert!(!ThemeId::Light.palette().field_edge);
}

#[test]
fn every_mark_pair_reaches_three_to_one() {
    for id in ThemeId::ALL {
        for (fg, bg) in MARK_PAIRS {
            let ratio = contrast_ratio(rgb(id, fg), rgb(id, bg));
            assert!(ratio >= 3.0, "{id:?}: {fg:?} on {bg:?} is {ratio}");
        }
    }
}

fn table_pairs(column: fn(&TokenData) -> &'static [Token]) -> Vec<(Token, Token)> {
    let mut pairs: Vec<(Token, Token)> = TOKEN_DATA
        .iter()
        .flat_map(|row| column(row).iter().map(|&bg| (row.token, bg)))
        .collect();
    pairs.sort_by_key(|&(fg, bg)| (fg.name(), bg.name()));
    pairs
}

fn listed_pairs(pairs: &[(Token, Token)]) -> Vec<(Token, Token)> {
    let mut pairs = pairs.to_vec();
    pairs.sort_by_key(|&(fg, bg)| (fg.name(), bg.name()));
    pairs
}

#[test]
fn the_three_pair_lists_are_the_token_table() {
    assert_eq!(table_pairs(|row| row.text), listed_pairs(&TEXT_PAIRS));
    assert_eq!(table_pairs(|row| row.graphic), listed_pairs(&GRAPHIC_PAIRS));
    assert_eq!(table_pairs(|row| row.mark), listed_pairs(&MARK_PAIRS));
}

#[test]
fn every_token_reads_its_own_row_in_the_table() {
    assert_eq!(TOKEN_DATA.len(), Token::ALL.len());
    for (index, row) in TOKEN_DATA.iter().enumerate() {
        assert_eq!(row.token, Token::ALL[index], "row {index}");
        assert_eq!(row.token.name(), row.name, "{:?}", row.token);
        assert!(std::ptr::eq(row.token.data(), row), "{:?}", row.token);
    }
    for token in Token::ALL {
        let rows = TOKEN_DATA.iter().filter(|row| row.token == token).count();
        assert_eq!(rows, 1, "{token:?} has {rows} rows");
        assert_eq!(Token::from_name(token.name()), Some(token), "{token:?}");
    }
}

#[test]
fn a_tokens_kind_matches_the_pairs_its_row_lists() {
    for row in &TOKEN_DATA {
        assert_eq!(
            !row.text.is_empty(),
            row.kind == TokenKind::Text,
            "{:?}",
            row.token
        );
        assert!(
            (row.graphic.is_empty() && row.mark.is_empty())
                || matches!(row.kind, TokenKind::Graphic | TokenKind::Mark),
            "{:?}",
            row.token
        );
    }
}

#[test]
fn red_and_black_cards_differ_in_every_variant() {
    for id in ThemeId::ALL {
        let palette = id.palette();
        assert_ne!(palette.card_red.rgb, palette.card_black.rgb, "{id:?} rgb");
        assert_ne!(
            palette.card_red.ansi16, palette.card_black.ansi16,
            "{id:?} ansi16"
        );
    }
}

#[test]
fn focus_differs_from_plain_text_in_every_variant() {
    for id in ThemeId::ALL {
        let palette = id.palette();
        assert_ne!(palette.focus_bg.rgb, palette.background.rgb, "{id:?}");
        assert_ne!(palette.focus_bg.ansi16, palette.background.ansi16, "{id:?}");
    }
}

#[test]
fn resolution_follows_the_color_depth() {
    let swatch = ThemeId::Dark.palette().accent;
    let [r, g, b] = swatch.rgb;
    assert_eq!(swatch.resolve(ColorDepth::TrueColor), Color::Rgb(r, g, b));
    assert_eq!(
        swatch.resolve(ColorDepth::Ansi256),
        Color::Indexed(ansi::rgb_to_ansi256(r, g, b))
    );
    assert_eq!(swatch.resolve(ColorDepth::Ansi16), swatch.ansi16);
}

#[test]
fn sixteen_color_variants_use_only_named_colors() {
    for id in ThemeId::ALL {
        for token in Token::ALL {
            let color = id.palette().swatch(token).ansi16;
            assert!(
                !matches!(color, Color::Rgb(..) | Color::Indexed(_) | Color::Reset),
                "{id:?} {token:?}"
            );
        }
    }
}

#[test]
fn theme_resolves_every_token_for_every_depth() {
    for id in ThemeId::ALL {
        for depth in [
            ColorDepth::Ansi16,
            ColorDepth::Ansi256,
            ColorDepth::TrueColor,
        ] {
            let theme = Theme::new(id, depth);
            assert_eq!(theme.id(), id);
            for token in Token::ALL {
                assert_ne!(theme.color(token), Color::Reset);
            }
        }
    }
}

#[test]
fn styles_carry_the_requested_tokens() {
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let style = theme.style(Token::Error, Token::Surface);
    assert_eq!(style.fg, Some(theme.color(Token::Error)));
    assert_eq!(style.bg, Some(theme.color(Token::Surface)));
}

#[test]
fn theme_ids_serialize_as_snake_case() {
    let text = toml::to_string(&std::collections::BTreeMap::from([(
        "theme",
        ThemeId::HighContrast,
    )]));
    assert!(matches!(text, Ok(ref t) if t.contains("high_contrast")));
}

#[test]
fn the_aura_tokens_differ_from_each_other_and_the_felt() {
    for id in ThemeId::ALL {
        let palette = id.palette();
        assert_ne!(palette.aura_focus.rgb, palette.aura_carry.rgb, "{id:?} rgb");
        assert_ne!(
            palette.aura_focus.ansi16, palette.aura_carry.ansi16,
            "{id:?} ansi16"
        );
        assert_ne!(palette.aura_focus.ansi16, palette.table.ansi16, "{id:?}");
        assert_ne!(palette.aura_carry.ansi16, palette.table.ansi16, "{id:?}");
    }
}

#[test]
fn every_card_face_tint_keeps_both_suits_at_the_contrast_target_on_its_face() {
    for id in ThemeId::ALL {
        for tint in CardFaceTint::ALL {
            let colors = face::face_colors(tint, &id.palette());
            let target = if tint == CardFaceTint::Theme {
                id.contrast_target()
            } else {
                7.0
            };
            for (name, ink) in [("red", colors.red), ("black", colors.black)] {
                let ratio = contrast_ratio(ink.rgb, colors.face.rgb);
                assert!(
                    ratio >= target,
                    "{id:?} {tint:?}: {name} on the face is {ratio}"
                );
            }
        }
    }
}

#[test]
fn every_card_face_tint_tells_the_suits_apart_in_rgb_and_in_sixteen_colors() {
    for id in ThemeId::ALL {
        for tint in CardFaceTint::ALL {
            let colors = face::face_colors(tint, &id.palette());
            assert_ne!(colors.red.rgb, colors.black.rgb, "{id:?} {tint:?} rgb");
            assert_ne!(
                colors.red.ansi16, colors.black.ansi16,
                "{id:?} {tint:?} ansi16"
            );
        }
    }
}

#[test]
fn the_card_face_style_is_the_theme_face_for_the_theme_tint_and_the_tint_colors_otherwise() {
    for id in ThemeId::ALL {
        let theme = Theme::new(id, ColorDepth::TrueColor);
        for suit in [Token::CardRed, Token::CardBlack] {
            assert_eq!(
                theme.card_face_style(CardFaceTint::Theme, suit),
                theme.style(suit, Token::CardFace)
            );
        }
    }
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let colors = face::face_colors(CardFaceTint::Dark, &ThemeId::Dark.palette());
    let style = theme.card_face_style(CardFaceTint::Dark, Token::CardBlack);
    assert_eq!(style.bg, Some(colors.face.resolve(ColorDepth::TrueColor)));
    assert_eq!(style.fg, Some(colors.black.resolve(ColorDepth::TrueColor)));
}

#[test]
fn every_color_vision_mode_keeps_contrast_targets() {
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            let palette = remap(id, id.palette(), vision);
            for (fg, bg) in TEXT_PAIRS {
                let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
                assert!(
                    ratio >= id.contrast_target(),
                    "{id:?} {vision:?}: {fg:?} on {bg:?} is {ratio}"
                );
            }
            for (fg, bg) in GRAPHIC_PAIRS.into_iter().chain(MARK_PAIRS) {
                let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
                assert!(
                    ratio >= 3.0,
                    "{id:?} {vision:?}: {fg:?} on {bg:?} is {ratio}"
                );
            }
        }
    }
}

fn assert_simulated_pair(
    id: ThemeId,
    vision: ColorVision,
    (a, b): (Token, Token),
    palette: &Palette,
) {
    let min_delta = if vision == ColorVision::Monochrome {
        match (a, b) {
            (Token::AuraFocus, Token::AuraCarry) => 1.5,
            (Token::Selection, Token::Target) => 8.0,
            _ => 10.0,
        }
    } else {
        12.0
    };
    let sim_a = simulate(palette.swatch(a).rgb, vision);
    let sim_b = simulate(palette.swatch(b).rgb, vision);
    let diff = delta_e(sim_a, sim_b);
    assert!(
        diff >= min_delta,
        "{id:?} {vision:?}: {a:?} vs {b:?} simulated delta_e = {diff}"
    );
}

#[test]
fn simulated_meaning_tokens_maintain_minimum_color_difference() {
    let pairs = [
        (Token::Success, Token::Error),
        (Token::Target, Token::Hint),
        (Token::Selection, Token::Target),
        (Token::AuraFocus, Token::AuraCarry),
        (Token::CardRed, Token::CardBlack),
    ];
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            let palette = remap(id, id.palette(), vision);
            for pair in pairs {
                assert_simulated_pair(id, vision, pair, &palette);
            }
        }
    }
}

fn assert_four_color_tint(id: ThemeId, vision: ColorVision, tint: CardFaceTint, palette: &Palette) {
    let suits = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];
    let min_delta = if vision == ColorVision::Monochrome {
        7.0
    } else {
        12.0
    };
    let colors = face::suit_colors(tint, palette, vision);
    let target = if tint == CardFaceTint::Theme {
        id.contrast_target()
    } else {
        7.0
    };
    for suit in suits {
        let ratio = contrast_ratio(colors.for_suit(suit).rgb, colors.face.rgb);
        assert!(
            ratio >= target,
            "{id:?} {vision:?} {tint:?} {suit:?}: contrast = {ratio}"
        );
    }
    for (i, &a) in suits.iter().enumerate() {
        for &b in &suits[i + 1..] {
            let sim_a = simulate(colors.for_suit(a).rgb, vision);
            let sim_b = simulate(colors.for_suit(b).rgb, vision);
            let diff = delta_e(sim_a, sim_b);
            assert!(
                diff >= min_delta,
                "{id:?} {vision:?} {tint:?}: {a:?} vs {b:?} delta_e = {diff}"
            );
        }
    }
}

#[test]
fn four_color_suits_keep_contrast_and_distinctness_under_simulation() {
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            let palette = remap(id, id.palette(), vision);
            for tint in CardFaceTint::ALL {
                assert_four_color_tint(id, vision, tint, &palette);
            }
        }
    }
}

fn visual_colors(style: Style) -> (Option<Color>, Option<Color>) {
    if style.add_modifier.contains(Modifier::REVERSED) {
        (style.bg, style.fg)
    } else {
        (style.fg, style.bg)
    }
}

#[test]
fn active_tab_and_focused_button_differ_in_every_theme_depth_and_vision() {
    use ratatui::style::Modifier;
    for id in ThemeId::ALL {
        for depth in [
            ColorDepth::Ansi16,
            ColorDepth::Ansi256,
            ColorDepth::TrueColor,
        ] {
            for vision in ColorVision::ALL {
                let theme = Theme::new(id, depth).with_color_vision(vision);
                let tab = theme.active_tab();
                let button = theme.focused_button();
                let label = format!("{id:?} {depth:?} {vision:?}");
                assert_ne!(tab, button, "{label}");
                assert_ne!(tab, theme.surface(), "{label}");
                assert_ne!(button, theme.surface(), "{label}");
                assert!(
                    tab.add_modifier
                        .contains(Modifier::BOLD | Modifier::UNDERLINED),
                    "{label}"
                );
                assert!(!tab.add_modifier.contains(Modifier::REVERSED), "{label}");
                assert!(
                    button
                        .add_modifier
                        .contains(Modifier::BOLD | Modifier::REVERSED),
                    "{label}"
                );
                assert!(
                    !button.add_modifier.contains(Modifier::UNDERLINED),
                    "{label}"
                );
                assert_ne!(visual_colors(tab), visual_colors(button), "{label}");
            }
        }
    }
}

#[test]
fn low_vision_reaches_seven_to_one_on_every_text_pair_for_every_theme_and_vision() {
    for id in ThemeId::ALL {
        for vision in ColorVision::ALL {
            let theme = Theme::new(id, ColorDepth::TrueColor)
                .with_color_vision(vision)
                .with_low_vision(true);
            let palette = theme.palette();
            assert_eq!(palette.text_muted, palette.text, "{id:?} {vision:?}");
            for (fg, bg) in TEXT_PAIRS {
                let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
                assert!(
                    ratio >= 7.0,
                    "{id:?} {vision:?}: {fg:?} on {bg:?} is {ratio:.2} (< 7.0)"
                );
            }
            for (fg, bg) in GRAPHIC_PAIRS
                .into_iter()
                .chain(MARK_PAIRS)
                .chain([palette.field_edge_pair()])
            {
                let ratio = contrast_ratio(palette.swatch(fg).rgb, palette.swatch(bg).rgb);
                assert!(
                    ratio >= 3.0,
                    "{id:?} {vision:?}: {fg:?} on {bg:?} is {ratio:.2} (< 3.0)"
                );
            }
            let felt_contrast = contrast_ratio(palette.table.rgb, palette.background.rgb);
            assert_eq!(palette.field_edge, felt_contrast < 3.0, "{id:?} {vision:?}");
            assert_ne!(
                palette.card_red.rgb, palette.card_black.rgb,
                "{id:?} {vision:?}"
            );
            assert_ne!(
                palette.focus_bg.rgb, palette.background.rgb,
                "{id:?} {vision:?}"
            );
        }
    }
}

#[test]
fn low_vision_survives_theme_and_vision_changes_and_turns_off_cleanly() {
    let base = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let lv = base.with_low_vision(true);
    assert_eq!(lv.with_low_vision(false), base);
    let vis = lv.with_color_vision(ColorVision::Deuteranopia);
    assert_eq!(vis.palette().text_muted, vis.palette().text);
    for (fg, bg) in TEXT_PAIRS {
        let ratio = contrast_ratio(vis.palette().swatch(fg).rgb, vis.palette().swatch(bg).rgb);
        assert!(ratio >= 7.0, "{fg:?} on {bg:?} is {ratio:.2}");
    }
    let with_table = lv.with_table(crate::settings::TableColour::Green);
    for (fg, bg) in TEXT_PAIRS {
        if bg == Token::Table {
            let ratio = contrast_ratio(
                with_table.palette().swatch(fg).rgb,
                with_table.palette().swatch(bg).rgb,
            );
            assert!(ratio >= 7.0, "table {fg:?} is {ratio:.2}");
        }
    }
}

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

fn body_depths() -> [ColorDepth; 2] {
    [ColorDepth::TrueColor, ColorDepth::Ansi256]
}

#[test]
fn every_contrast_pair_reaches_its_target_on_resolved_true_color_and_256_colors() {
    for id in ThemeId::ALL {
        for depth in body_depths() {
            for vision in ColorVision::ALL {
                for low_vision in [false, true] {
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
            }
        }
    }
}

#[test]
fn every_card_face_pair_reaches_its_target_on_resolved_true_color_and_256_colors() {
    let suits = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];
    for id in ThemeId::ALL {
        for depth in body_depths() {
            for vision in ColorVision::ALL {
                for low_vision in [false, true] {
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
                        for suit in suits {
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
                }
            }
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

fn ansi_ref_rgb(theme: &Theme, token: Token) -> [u8; 3] {
    let color = theme.color(token);
    ansi::ansi16_rgb(color)
        .unwrap_or_else(|| panic!("{:?} {token:?}: non-ansi16 {color:?}", theme.id()))
}

#[test]
fn every_token_table_pair_passes_ansi16_contrast_on_reference_palette() {
    const ANSI16_TEXT_TARGET: f32 = 4.5;
    const ANSI16_GRAPHIC_TARGET: f32 = 3.0;

    for id in ThemeId::ALL {
        let theme = Theme::new(id, ColorDepth::Ansi16);
        for row in &TOKEN_DATA {
            let fg_rgb = ansi_ref_rgb(&theme, row.token);
            for &bg in row.text {
                let ratio = contrast_ratio(fg_rgb, ansi_ref_rgb(&theme, bg));
                assert!(
                    ratio >= ANSI16_TEXT_TARGET,
                    "{id:?} Ansi16 text: {:?} on {bg:?} is {ratio:.2}",
                    row.token
                );
            }
            for &bg in row.graphic.iter().chain(row.mark) {
                let ratio = contrast_ratio(fg_rgb, ansi_ref_rgb(&theme, bg));
                assert!(
                    ratio >= ANSI16_GRAPHIC_TARGET,
                    "{id:?} Ansi16 graphic/mark: {:?} on {bg:?} is {ratio:.2}",
                    row.token
                );
            }
        }
        if theme.field_edge() || theme.color(Token::Table) != theme.color(Token::Background) {
            let (fg, bg) = theme.palette().field_edge_pair();
            let ratio = contrast_ratio(ansi_ref_rgb(&theme, fg), ansi_ref_rgb(&theme, bg));
            assert!(
                ratio >= ANSI16_GRAPHIC_TARGET,
                "{id:?} Ansi16 field edge: {fg:?} on {bg:?} is {ratio:.2}"
            );
        }
    }
}

#[test]
fn default_rgb_resolves_text_and_background_for_every_color_depth() {
    let true_color = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    assert_eq!(true_color.default_rgb(), ([232, 236, 244], [24, 28, 38]));

    let ansi16 = Theme::new(ThemeId::Dark, ColorDepth::Ansi16);
    assert_eq!(ansi16.default_rgb(), ([255, 255, 255], [0, 0, 0]));

    let ansi256 = Theme::new(ThemeId::Dark, ColorDepth::Ansi256);
    let (fg, bg) = ansi256.default_rgb();
    assert_eq!(true_color.color(Token::Text), Color::Rgb(232, 236, 244));
    assert_ne!(fg, bg);
}
