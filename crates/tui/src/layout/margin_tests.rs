use oxysol_core::{PileSnapshot, SuitCount, Variant, deal};

use super::*;
use crate::game_ui::family_ui;
use crate::settings::{AuraSize, AuraStyle, Settings};

const THIN: u16 = 1;
const THICK: u16 = 2;
const SEED: u64 = 1;
/// The smallest terminal the game is played on.
const MINIMUM: Rect = Rect::new(0, 0, 100, 30);

fn place(variant: Variant, area: Rect, margin: u16, size: InterfaceSize) -> BoardGeometry {
    let piles: Vec<PileSnapshot> = deal(variant, SEED).piles();
    compute_for_scale(
        family_ui(variant.family()).board,
        variant,
        &piles,
        Room { area, margin },
        None,
        false,
        size,
    )
}

fn placed(variant: Variant, area: Rect, margin: u16) -> BoardGeometry {
    place(variant, area, margin, InterfaceSize::default())
}

fn assert_clear_of_the_edge(geometry: &BoardGeometry, area: Rect, margin: u16, what: &str) {
    let inner = area.inner(Margin::new(margin, margin));
    let rects = geometry
        .piles
        .iter()
        .flat_map(|pile| pile.cards.iter().chain([&pile.slot]))
        .chain(&geometry.redeal);
    for rect in rects {
        assert_eq!(rect.intersection(inner), *rect, "{what}: within {inner:?}");
    }
}

fn smallest_bodies() -> [Rect; 2] {
    [false, true].map(|frame| chrome_with(MINIMUM, false, frame).body)
}

fn keeps_the_margin_on_the_smallest_boards(variant: Variant) {
    let [plain, framed] = smallest_bodies();
    for (body, margin) in [(plain, THIN), (plain, THICK), (framed, THIN)] {
        let geometry = placed(variant, body, margin);
        assert_clear_of_the_edge(&geometry, body, margin, &format!("{variant:?} {body:?}"));
    }
    let squeezed = placed(variant, framed, THICK);
    assert_clear_of_the_edge(
        &squeezed,
        framed,
        THIN,
        &format!("{variant:?} framed thick"),
    );
}

#[test]
fn a_column_board_keeps_the_margin_at_the_smallest_size() {
    keeps_the_margin_on_the_smallest_boards(Variant::Spider(SuitCount::Four));
}

#[test]
fn the_pyramid_keeps_the_margin_at_the_smallest_size() {
    keeps_the_margin_on_the_smallest_boards(Variant::Pyramid(oxysol_core::PyramidRules::Classic));
}

#[test]
fn the_peaks_keep_the_margin_at_the_smallest_size() {
    keeps_the_margin_on_the_smallest_boards(Variant::TriPeaks);
}

#[test]
fn the_grid_keeps_the_margin_at_the_smallest_size() {
    keeps_the_margin_on_the_smallest_boards(Variant::MonteCarlo(
        oxysol_core::MonteCarloRules::Classic,
    ));
}

#[test]
fn a_thick_margin_turns_thin_before_the_card_gets_smaller() {
    let large = CardSize::new(11, 9);
    let smaller = CardSize::new(9, 7);
    for (width, card, margin) in [
        (123, large, THICK),
        (122, large, THIN),
        (121, large, THIN),
        (120, smaller, THICK),
    ] {
        let area = Rect::new(0, 0, width, 40);
        let geometry = placed(Variant::Spider(SuitCount::Four), area, THICK);
        assert_eq!(geometry.card, card, "width {width}");
        assert_eq!(geometry.margin(area), margin, "width {width}");
    }
}

#[test]
fn the_margin_is_given_up_only_when_no_card_size_leaves_one() {
    for (width, margin) in [(81, THIN), (80, 0), (79, 0)] {
        let area = Rect::new(0, 0, width, 40);
        let geometry = placed(Variant::Spider(SuitCount::Four), area, THIN);
        assert_eq!(geometry.card, CardSize::smallest(), "width {width}");
        assert_eq!(geometry.margin(area), margin, "width {width}");
    }
}

fn assert_room_for_an_aura(variant: Variant, screen: Rect, size: InterfaceSize) {
    for (panels, frame) in [(false, false), (false, true), (true, false), (true, true)] {
        let body = chrome_panels_for(screen, panels, panels, frame, size).body;
        for margin in [THIN, THICK] {
            let geometry = place(variant, body, margin, size);
            let what = format!("{variant:?} {screen:?} {size:?} panels {panels} frame {frame}");
            assert_clear_of_the_edge(&geometry, body, THIN, &what);
        }
    }
}

#[test]
fn every_board_of_every_supported_size_has_room_for_an_aura() {
    for (width, height) in [(100, 30), (120, 40), (130, 40), (160, 50), (200, 60)] {
        for variant in Variant::DEFINED {
            for size in InterfaceSize::ALL {
                assert_room_for_an_aura(variant, Rect::new(0, 0, width, height), size);
            }
        }
    }
}

#[test]
fn only_a_drawn_aura_asks_for_a_margin() {
    let with = |aura_style, aura_size| Settings {
        aura_style,
        aura_size,
        ..Settings::default()
    };
    assert_eq!(with(AuraStyle::Halo, AuraSize::Thin).aura_rings(), THIN);
    assert_eq!(with(AuraStyle::Frame, AuraSize::Thick).aura_rings(), THICK);
    assert_eq!(with(AuraStyle::MarksOnly, AuraSize::Thick).aura_rings(), 0);
}
