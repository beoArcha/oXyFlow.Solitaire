//! Board geometry as tests ask for it: the board of a family with the scale and card size chosen
//! by the test, outside the layout module that knows no screen.

use oxysol_core::{PileSnapshot, Variant};
use ratatui::layout::Rect;

use crate::layout::{BoardGeometry, CardSize, InterfaceSize, Room, compute_for_scale};
use crate::screens::game_ui::family_ui;
use crate::settings::Settings;

/// Places the piles of `variant` with the largest card size that fits `area`.
pub fn compute(variant: Variant, piles: &[PileSnapshot], area: Rect) -> BoardGeometry {
    compute_with(variant, piles, area, None, false)
}

/// Like [`compute`], with cards no larger than `limit`.
pub fn compute_within(
    variant: Variant,
    piles: &[PileSnapshot],
    area: Rect,
    limit: Option<CardSize>,
) -> BoardGeometry {
    compute_with(variant, piles, area, limit, false)
}

/// Like [`compute_within`], optionally widening the fans when room permits.
pub fn compute_with(
    variant: Variant,
    piles: &[PileSnapshot],
    area: Rect,
    limit: Option<CardSize>,
    wider_fan: bool,
) -> BoardGeometry {
    compute_for_scale(
        family_ui(variant.family()).board,
        variant,
        piles,
        area,
        limit,
        wider_fan,
        InterfaceSize::default(),
    )
}

/// The board as the screen with the default settings places it in `body`: with the margin of the
/// aura.
pub fn compute_on_screen(variant: Variant, piles: &[PileSnapshot], body: Rect) -> BoardGeometry {
    compute_on_screen_within(variant, piles, body, None)
}

/// Like [`compute_on_screen`], with cards no larger than `limit`.
pub fn compute_on_screen_within(
    variant: Variant,
    piles: &[PileSnapshot],
    body: Rect,
    limit: Option<CardSize>,
) -> BoardGeometry {
    let room = Room {
        area: body,
        margin: Settings::default().aura_rings(),
    };
    compute_for_scale(
        family_ui(variant.family()).board,
        variant,
        piles,
        room,
        limit,
        false,
        InterfaceSize::default(),
    )
}
