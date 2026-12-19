//! Construction helpers for [`Theme`]: effective palette, pair-aware depth resolution and the
//! cached themes of the card-back palettes.

use std::sync::OnceLock;

use super::contrast::MIN_HIGH_CONTRAST;
use super::face;
use super::palette::Palette;
use super::{Theme, ThemeId, resolve};
use crate::caps::ColorDepth;
use crate::settings::{CardFaceTint, ColorVision};

const BACK_PALETTE_COUNT: usize = 2;
const COLOR_DEPTH_COUNT: usize = 3;
const LOW_VISION_STATES: usize = 2;
const BACK_THEME_COUNT: usize = BACK_PALETTE_COUNT * COLOR_DEPTH_COUNT * LOW_VISION_STATES;

pub(super) fn text_target(id: ThemeId, low_vision: bool) -> f32 {
    if low_vision {
        MIN_HIGH_CONTRAST
    } else {
        id.contrast_target()
    }
}

pub(super) fn tint_index(tint: CardFaceTint) -> usize {
    CardFaceTint::ALL
        .iter()
        .position(|&other| other == tint)
        .unwrap_or(0)
}

pub(super) fn assemble(
    id: ThemeId,
    depth: ColorDepth,
    vision: ColorVision,
    low_vision: bool,
    base: Palette,
    palette: Palette,
    custom: Option<Palette>,
) -> Theme {
    let target = text_target(id, low_vision);
    let named_fit = (depth == ColorDepth::Ansi16 && low_vision).then_some(
        if vision == ColorVision::Monochrome {
            resolve::NamedFit::Grayscale
        } else {
            resolve::NamedFit::All
        },
    );
    let resolved = resolve::resolve_palette(&palette, depth, target, named_fit);
    let resolved_suits = face::resolved_suits(&palette, &resolved, vision, depth, target);
    Theme {
        id,
        depth,
        vision,
        low_vision,
        base,
        palette,
        resolved,
        resolved_suits,
        custom,
    }
}

pub(super) fn back_theme(id: ThemeId, depth: ColorDepth, low_vision: bool) -> Theme {
    static CACHE: [OnceLock<Theme>; BACK_THEME_COUNT] =
        [const { OnceLock::new() }; BACK_THEME_COUNT];
    let (theme, target) = match id {
        ThemeId::Dracula => (1, ThemeId::Dracula),
        ThemeId::Monokai
        | ThemeId::Dark
        | ThemeId::Light
        | ThemeId::HighContrast
        | ThemeId::Nord
        | ThemeId::Gruvbox
        | ThemeId::SnowyHolidays
        | ThemeId::FireworksEve
        | ThemeId::TokyoNight
        | ThemeId::MiamiDay
        | ThemeId::Custom => (0, ThemeId::Monokai),
    };
    let depth_index = match depth {
        ColorDepth::Ansi16 => 0,
        ColorDepth::Ansi256 => 1,
        ColorDepth::TrueColor => 2,
    };
    let slot =
        (theme * COLOR_DEPTH_COUNT + depth_index) * LOW_VISION_STATES + usize::from(low_vision);
    *CACHE[slot].get_or_init(|| Theme::new(target, depth).with_low_vision(low_vision))
}
