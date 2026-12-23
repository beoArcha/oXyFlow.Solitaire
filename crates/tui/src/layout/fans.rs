//! The horizontal fan layout for fan games such as La Belle Lucie: a top row of foundations on
//! the left and a redeal button slot on the right, above a 6×3 grid of sideways-fanned piles.

use oxysol_core::{PileSnapshot, Rank};
use ratatui::layout::Rect;

use super::scale::{InterfaceSize, MIN_WASTE_STEP, Scale};
use super::size::{CardSize, cap_limit};
use super::{BoardGeometry, PileGeometry};

/// Number of fans placed side by side in one row.
const FAN_COLS: usize = 6;
/// Number of fan rows below the top row.
const FAN_ROWS: u16 = 3;
/// Cards dealt into a full fan; sizes are chosen so all three remain readable side by side.
const DEAL_FAN_CARDS: u16 = 3;
/// Visible columns of a covered single-rank card: left border plus rank and suit.
const SINGLE_RANK_STEP: u16 = 3;
/// Preferred horizontal step between cards in a fan so even a ten keeps its full corner label.
const FULL_FAN_STEP: u16 = MIN_WASTE_STEP;
/// Smallest horizontal gap between adjacent fans.
const MIN_FAN_GAP: u16 = 1;

fn covered_width(rank: Rank) -> u16 {
    if rank == Rank::Ten {
        FULL_FAN_STEP
    } else {
        SINGLE_RANK_STEP
    }
}

fn natural_fan_width(size: CardSize) -> u16 {
    size.width + (DEAL_FAN_CARDS - 1) * FULL_FAN_STEP
}

fn row_gap_for(size: CardSize, area: Rect, scale: &Scale) -> u16 {
    let rows = FAN_ROWS + 1;
    let cards_height = rows * size.height;
    let natural = scale.fan.row_gap(size);
    if cards_height + FAN_ROWS * natural <= area.height {
        natural
    } else {
        1
    }
}

fn fits_bounds(size: CardSize, area: Rect, scale: &Scale) -> bool {
    let cols = u16::try_from(FAN_COLS).unwrap_or(6);
    let gap = scale.gaps.min_gap.max(MIN_FAN_GAP);
    let fan_w = natural_fan_width(size);
    let width = cols * fan_w + (cols - 1) * gap;
    let height = (FAN_ROWS + 1) * size.height + FAN_ROWS;
    width <= area.width && height <= area.height
}

fn ideal_steps(pile: &PileSnapshot, step: u16) -> Vec<u16> {
    vec![step; pile.cards.len().saturating_sub(1)]
}

fn label_steps(pile: &PileSnapshot) -> Vec<u16> {
    let count = pile.cards.len();
    if count <= 1 {
        return Vec::new();
    }
    pile.cards[..count - 1]
        .iter()
        .map(|tc| covered_width(tc.card.rank))
        .collect()
}

fn width_of(card_w: u16, steps: &[u16]) -> u16 {
    steps.iter().copied().sum::<u16>() + card_w
}

fn row_widths(row_fans: &[&PileSnapshot], card_w: u16, avail: u16, gap: u16) -> Vec<Vec<u16>> {
    let cols = row_fans.len();
    let gaps = u16::try_from(cols.saturating_sub(1)).unwrap_or(0) * gap;
    let budget = avail.saturating_sub(gaps);
    let mut plans: Vec<Vec<u16>> = row_fans
        .iter()
        .map(|fan| ideal_steps(fan, FULL_FAN_STEP))
        .collect();
    let total = |plans: &[Vec<u16>]| -> u16 { plans.iter().map(|s| width_of(card_w, s)).sum() };
    if total(&plans) <= budget {
        return plans;
    }
    for (plan, fan) in plans.iter_mut().zip(row_fans) {
        *plan = label_steps(fan);
    }
    while total(&plans) > budget {
        let widest = plans
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty())
            .max_by_key(|(_, s)| width_of(card_w, s))
            .map(|(i, _)| i);
        let Some(index) = widest else {
            break;
        };
        if let Some(slot) = plans[index].iter_mut().find(|v| **v > 1) {
            *slot -= 1;
        } else {
            break;
        }
    }
    plans
}

fn steps_to_rects(x: u16, y: u16, card: CardSize, steps: &[u16], count: usize) -> Vec<Rect> {
    if count == 0 {
        return Vec::new();
    }
    let mut rects = Vec::with_capacity(count);
    let mut cx = x;
    rects.push(Rect::new(cx, y, card.width, card.height));
    for step in steps {
        cx = cx.saturating_add(*step);
        rects.push(Rect::new(cx, y, card.width, card.height));
    }
    rects
}

/// Minimum width of the redeal button slot so its key label (`Shift+D`) fits without clipping.
const MIN_REDEAL_WIDTH: u16 = 9;

fn place_top_row(
    foundations: &[&PileSnapshot],
    card: CardSize,
    (grid_x, grid_w, y): (u16, u16, u16),
    gap: u16,
) -> (Vec<PileGeometry>, Rect) {
    let pitch = card.width + gap;
    let placed: Vec<PileGeometry> = foundations
        .iter()
        .enumerate()
        .map(|(index, snapshot)| {
            let offset = u16::try_from(index).unwrap_or(0) * pitch;
            let slot = Rect::new(grid_x + offset, y, card.width, card.height);
            PileGeometry {
                pile: snapshot.pile,
                slot,
                area: slot,
                cards: vec![slot; snapshot.cards.len()],
                collapsed: 0,
            }
        })
        .collect();
    let redeal_w = card.width.max(MIN_REDEAL_WIDTH).min(grid_w);
    let redeal_x = grid_x + grid_w.saturating_sub(redeal_w);
    let redeal = Rect::new(redeal_x, y, redeal_w, card.height);
    (placed, redeal)
}

pub(super) fn compute(
    piles: &[PileSnapshot],
    area: Rect,
    limit: Option<CardSize>,
    _wider_fan: bool,
    interface_size: InterfaceSize,
) -> BoardGeometry {
    let cols = u16::try_from(FAN_COLS).unwrap_or(6);
    let resolved = interface_size.fit(|scale| fits_bounds(CardSize::smallest(), area, scale));
    let scale = resolved.scale();
    let limit = cap_limit(limit, scale.card_cap);
    let card = CardSize::largest_fit_within(limit, |size| fits_bounds(size, area, scale));
    let min_gap = scale.gaps.min_gap.max(MIN_FAN_GAP);
    let max_gap = scale.gaps.max_gap.max(min_gap);
    let fan_w = natural_fan_width(card);
    let gap = area
        .width
        .saturating_sub(cols * fan_w)
        .checked_div(cols - 1)
        .unwrap_or(min_gap)
        .clamp(min_gap, max_gap);
    let grid_w = (cols * fan_w + (cols - 1) * gap).min(area.width);
    let grid_x = area.x + area.width.saturating_sub(grid_w) / 2;
    let row_gap = row_gap_for(card, area, scale);
    let total_h = (FAN_ROWS + 1) * card.height + FAN_ROWS * row_gap;
    let top_y = area.y + area.height.saturating_sub(total_h) / 2;

    let foundations: Vec<&PileSnapshot> = piles
        .iter()
        .filter(|snapshot| snapshot.pile.is_foundation())
        .collect();
    let fans: Vec<&PileSnapshot> = piles
        .iter()
        .filter(|snapshot| snapshot.pile.is_tableau())
        .collect();
    let (top_geoms, redeal) = place_top_row(&foundations, card, (grid_x, grid_w, top_y), gap);

    let mut placed_fans: Vec<PileGeometry> = Vec::with_capacity(fans.len());
    for (row_idx, chunk) in fans.chunks(FAN_COLS).enumerate() {
        let row = u16::try_from(row_idx).unwrap_or(0);
        let y = top_y + (row + 1) * (card.height + row_gap);
        let plans = row_widths(chunk, card.width, grid_w, gap);
        let used_w: u16 = plans.iter().map(|s| width_of(card.width, s)).sum::<u16>()
            + u16::try_from(chunk.len().saturating_sub(1)).unwrap_or(0) * gap;
        let spare = grid_w.saturating_sub(used_w);
        let mut x = grid_x + spare / 2;
        for (snapshot, steps) in chunk.iter().zip(&plans) {
            let slot_w = width_of(card.width, steps);
            let cards = steps_to_rects(x, y, card, steps, snapshot.cards.len());
            placed_fans.push(PileGeometry {
                pile: snapshot.pile,
                slot: Rect::new(x, y, card.width, card.height),
                area: Rect::new(x, y, slot_w, card.height),
                cards,
                collapsed: 0,
            });
            x = x.saturating_add(slot_w + gap);
        }
    }

    let mut geometries = Vec::with_capacity(piles.len());
    for snapshot in piles {
        if let Some(geom) = top_geoms
            .iter()
            .chain(&placed_fans)
            .find(|g| g.pile == snapshot.pile)
        {
            geometries.push(geom.clone());
        }
    }
    let has_redeal_slot = !fans.is_empty();
    BoardGeometry {
        card,
        scale: resolved,
        piles: geometries,
        redeal: has_redeal_slot.then_some(redeal),
        #[cfg(feature = "dev")]
        whole: Vec::new(),
    }
}
