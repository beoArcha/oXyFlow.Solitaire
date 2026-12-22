//! The look of the aura: style, size and colour (P3-29), seen in the buffer of a started game.

use oxysol_core::{DrawCount, PyramidRules, Variant};

use super::aura::painted;
use super::*;
use crate::settings::{AuraColour, AuraSize, AuraStyle, GlyphMode, Settings};
use crate::theme::{Theme, ThemeId, Token};

fn started(settings: Settings) -> Harness {
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    h
}

fn with_look(style: AuraStyle, size: AuraSize) -> Settings {
    Settings {
        aura_style: style,
        aura_size: size,
        ..Settings::default()
    }
}

#[test]
fn a_thick_halo_covers_more_cells_than_a_thin_one_and_keeps_them() {
    let mut thin = started(with_look(AuraStyle::Halo, AuraSize::Thin));
    let mut thick = started(with_look(AuraStyle::Halo, AuraSize::Thick));
    let thin_cells = painted(&mut thin, "░", Token::AuraFocus);
    let thick_cells = painted(&mut thick, "░", Token::AuraFocus);
    assert!(!thin_cells.is_empty());
    assert!(thick_cells.len() > thin_cells.len());
    let origin = |h: &Harness| {
        let slot = placed(h).piles.first().map(|pile| pile.slot);
        slot.map(|slot| (slot.x, slot.y)).unwrap_or_default()
    };
    let (thin_x, thin_y) = origin(&thin);
    let (thick_x, thick_y) = origin(&thick);
    assert!(
        thin_cells
            .iter()
            .all(|(x, y)| thick_cells.contains(&(x + thick_x - thin_x, y + thick_y - thin_y)))
    );
}

#[test]
fn the_frame_style_draws_lines_instead_of_shades() {
    let mut h = started(with_look(AuraStyle::Frame, AuraSize::Thin));
    assert!(painted(&mut h, "░", Token::AuraFocus).is_empty());
    for glyph in ["─", "│"] {
        assert!(
            !painted(&mut h, glyph, Token::AuraFocus).is_empty(),
            "{glyph}"
        );
    }
    let corners = ["┌", "┐", "└", "┘"]
        .into_iter()
        .filter(|corner| !painted(&mut h, corner, Token::AuraFocus).is_empty())
        .count();
    assert!(corners > 0);
}

#[test]
fn a_thick_frame_draws_two_lines() {
    let mut thin = started(with_look(AuraStyle::Frame, AuraSize::Thin));
    let mut thick = started(with_look(AuraStyle::Frame, AuraSize::Thick));
    let thin_cells = painted(&mut thin, "│", Token::AuraFocus);
    let thick_cells = painted(&mut thick, "│", Token::AuraFocus);
    assert!(thick_cells.len() > thin_cells.len());
}

#[test]
fn the_frame_is_plain_ascii_in_ascii_mode() {
    let settings = Settings {
        glyph_mode: GlyphMode::Ascii,
        ..with_look(AuraStyle::Frame, AuraSize::Thin)
    };
    let mut h = started(settings);
    for glyph in ["-", "|", "+"] {
        assert!(
            !painted(&mut h, glyph, Token::AuraFocus).is_empty(),
            "{glyph}"
        );
    }
    assert!(h.text().is_ascii());
}

#[test]
fn marks_only_draws_no_halo() {
    let mut h = started(with_look(AuraStyle::MarksOnly, AuraSize::Thick));
    for glyph in ["░", "▓", "·", "┌", "│"] {
        assert!(
            painted(&mut h, glyph, Token::AuraFocus).is_empty(),
            "{glyph}"
        );
    }
}

#[test]
fn a_chosen_colour_replaces_the_colour_of_the_halo() {
    let theme = Theme::new(ThemeId::Dark, TRUE_COLOR.color);
    assert_ne!(theme.color(Token::AuraFocus), theme.color(Token::Hint));
    let settings = Settings {
        aura_colour: AuraColour::Hint,
        ..Settings::default()
    };
    let mut h = started(settings);
    assert!(!painted(&mut h, "░", Token::Hint).is_empty());
    assert!(painted(&mut h, "░", Token::AuraFocus).is_empty());
}

#[test]
fn a_thick_halo_is_drawn_thin_where_the_board_has_no_room_for_it() {
    let settings = Settings {
        theme: ThemeId::HighContrast,
        ..with_look(AuraStyle::Halo, AuraSize::Thick)
    };
    let storage = MemoryStorage {
        settings: Some(settings),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 100, 30);
    h.app.apply(Effect::Start {
        variant: Variant::Pyramid(PyramidRules::Classic),
        seed: Some(5),
        undo_allowed: true,
    });
    h.lines();
    let (pile, depth) = cursor(&h);
    let card = placed(&h)
        .pile(pile)
        .and_then(|placed| placed.cards.get(depth.saturating_sub(1)).copied())
        .unwrap_or_default();
    let theme = Theme::new(ThemeId::HighContrast, TRUE_COLOR.color);
    let buffer = h.terminal.backend().buffer();
    let shaded = |x: u16, y: u16| {
        let cell = &buffer[(x, y)];
        cell.symbol() == "░" && cell.fg == theme.color(Token::AuraFocus)
    };
    assert!(shaded(card.x - 1, card.y));
    assert!(!shaded(card.x - 2, card.y));
}
