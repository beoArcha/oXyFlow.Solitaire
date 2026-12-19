//! Fanning of a tableau column so that it always fits the room below the top row.
//!
//! A column that has spare rows first tries a face-up step one larger than the natural one, so a
//! short column is easier to read. Compression shrinks face-down steps first, then face-up steps,
//! keeping uncollapsed face-down steps at least two rows when a single row would collapse. If that
//! still does not fit, leading face-down cards collapse into one row with a counter and face-up
//! steps retry from natural down to one. Only when even that cannot fit do the oldest face-up cards
//! stack under each other; the newest cards keep their ranks visible. When the face-down step is
//! already one row, two or more leading face-down cards collapse at once: a stack of single rows
//! would look like a stack of empty slots.

use oxysol_core::TableCard;

use super::scale::FanScale;
use super::size::CardSize;

/// Minimum leading face-down cards before they may collapse into a single counted row.
const MIN_COLLAPSED_FACE_DOWN: usize = 2;
/// Smallest face-down step kept before collapsing when the default step is already one row.
const MIN_UNCOLLAPSED_DOWN_STEP: u16 = 2;

/// Vertical offsets of the cards of one column, from the first card downwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fan {
    pub ys: Vec<u16>,
    /// Leading face-down cards drawn as one row.
    pub collapsed: usize,
}

#[derive(Debug, Clone, Copy)]
struct Plan {
    down: u16,
    up: u16,
    collapse: bool,
}

fn leading_face_down(cards: &[TableCard]) -> usize {
    cards.iter().take_while(|card| !card.face_up).count()
}

fn offsets(cards: &[TableCard], plan: Plan, prefix: usize) -> Vec<u16> {
    let mut y = 0;
    let mut ys = Vec::with_capacity(cards.len());
    for (index, card) in cards.iter().enumerate() {
        if plan.collapse && index < prefix {
            ys.push(0);
            y = 1;
            continue;
        }
        ys.push(y);
        y += if card.face_up { plan.up } else { plan.down };
    }
    ys
}

fn fits(ys: &[u16], height: u16, room: u16) -> bool {
    ys.last().is_none_or(|last| last + height <= room)
}

fn plans(size: CardSize, collapsible: bool, wider: bool, scale: FanScale) -> Vec<Plan> {
    let up = if wider {
        scale.wide_up_step(size)
    } else {
        scale.up_step(size)
    };
    let down = if wider {
        scale.wide_down_step(size)
    } else {
        scale.down_step(size)
    };
    let min_uncollapsed_down = if collapsible && scale.down_step(size) == 1 {
        MIN_UNCOLLAPSED_DOWN_STEP
    } else {
        1
    };
    let shrink_down = (min_uncollapsed_down..=down).rev().map(|down| Plan {
        down,
        up,
        collapse: false,
    });
    let shrink_up = (1..up).rev().map(|up| Plan {
        down: min_uncollapsed_down,
        up,
        collapse: false,
    });
    let collapse = (1..=up).rev().map(|up| Plan {
        down: 1,
        up,
        collapse: true,
    });
    let mut all: Vec<Plan> = if collapsible && down == 1 {
        collapse.collect()
    } else {
        let mut all: Vec<Plan> = shrink_down.chain(shrink_up).collect();
        if collapsible {
            all.extend(collapse);
        }
        all
    };
    let grown = all
        .first()
        .filter(|first| first.up + 1 < size.height)
        .map(|first| Plan {
            up: first.up + 1,
            ..*first
        });
    all.splice(0..0, grown);
    all
}

fn squeezed(count: usize, prefix: usize, collapse: bool, height: u16, room: u16) -> Vec<u16> {
    let last = room.saturating_sub(height);
    let has_face_down = prefix > 0 && prefix < count;
    let floor = u16::from(collapse || has_face_down).min(last);
    (0..count)
        .map(|index| {
            if has_face_down && index < prefix {
                return 0;
            }
            let behind = u16::try_from(count - 1 - index).unwrap_or(u16::MAX);
            last.saturating_sub(behind).max(floor)
        })
        .collect()
}

/// Whether `cards` fits in `room` rows without stacking face-up cards on top of each other.
pub(super) fn fits_cleanly(
    cards: &[TableCard],
    size: CardSize,
    room: u16,
    wider: bool,
    scale: FanScale,
) -> bool {
    let prefix = leading_face_down(cards);
    let collapsible = prefix >= MIN_COLLAPSED_FACE_DOWN && prefix < cards.len();
    plans(size, collapsible, wider, scale)
        .into_iter()
        .any(|plan| fits(&offsets(cards, plan, prefix), size.height, room))
}

/// Offsets for `cards` (bottom to top) in a column of `room` rows whose cards are `size` tall,
/// widening the natural step when `wider` is true and room permits.
#[cfg(test)]
pub fn fan_with(cards: &[TableCard], size: CardSize, room: u16, wider: bool) -> Fan {
    fan_for(
        cards,
        size,
        room,
        wider,
        super::scale::InterfaceSize::default().scale().fan,
    )
}

/// Offsets for `cards` (bottom to top) in a column of `room` rows whose cards are `size` tall,
/// using `scale`'s fan steps and widening the natural step when `wider` is true and room permits.
pub(super) fn fan_for(
    cards: &[TableCard],
    size: CardSize,
    room: u16,
    wider: bool,
    scale: FanScale,
) -> Fan {
    let prefix = leading_face_down(cards);
    let collapsible = prefix >= MIN_COLLAPSED_FACE_DOWN && prefix < cards.len();
    for plan in plans(size, collapsible, wider, scale) {
        let ys = offsets(cards, plan, prefix);
        if fits(&ys, size.height, room) {
            let collapsed = if plan.collapse { prefix } else { 0 };
            return Fan { ys, collapsed };
        }
    }
    let collapsed = if collapsible { prefix } else { 0 };
    Fan {
        ys: squeezed(cards.len(), prefix, collapsible, size.height, room),
        collapsed,
    }
}

/// Offsets for `cards` (bottom to top) in a column of `room` rows whose cards are `size` tall.
#[cfg(test)]
pub fn fan(cards: &[TableCard], size: CardSize, room: u16) -> Fan {
    fan_with(cards, size, room, false)
}

#[cfg(test)]
mod tests {
    use oxysol_core::{Card, CardId, Rank, Suit};

    use super::*;

    fn face_up(count: usize) -> Vec<TableCard> {
        (0..count)
            .map(|index| TableCard {
                card: Card {
                    id: CardId(u16::try_from(index).unwrap_or(0)),
                    suit: Suit::Clubs,
                    rank: Rank::ALL[index % 13],
                },
                face_up: true,
            })
            .collect()
    }

    #[test]
    fn a_short_column_grows_its_step_by_one_when_rows_are_spare() {
        let size = CardSize::new(7, 5);
        let cards = face_up(3);
        let roomy = fan(&cards, size, 40);
        assert_eq!(
            roomy.ys,
            vec![0, size.up_step() + 1, 2 * (size.up_step() + 1)]
        );
    }

    #[test]
    fn a_column_without_spare_rows_keeps_the_natural_step() {
        let size = CardSize::new(7, 5);
        let cards = face_up(3);
        let natural = 2 * size.up_step() + size.height;
        let tight = fan(&cards, size, natural);
        assert_eq!(tight.ys, vec![0, size.up_step(), 2 * size.up_step()]);
    }
}
