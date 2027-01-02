//! Turning the controller state into the highlights the board draws.

use oxysol_core::{FoundationOrder, Game, Move, PileRef, PileSnapshot, Rank, StockKind, Variant};

use super::Pick;
use super::cursor::Cursor;
use crate::widgets::pile::{CardPos, Completion, Marks};

fn base_rank(piles: &[PileSnapshot]) -> Option<Rank> {
    piles
        .iter()
        .filter(|snapshot| snapshot.pile.is_foundation())
        .find_map(|snapshot| snapshot.cards.first().map(|tc| tc.card.rank))
}

/// What the foundations of `variant` collect, which decides the mark of an empty one.
pub(super) fn completion(variant: Variant, piles: &[PileSnapshot]) -> Completion {
    match variant.spec().foundation {
        FoundationOrder::KingDown => Completion::King,
        FoundationOrder::PairsToThirteen => Completion::Thirteen,
        FoundationOrder::SameRankPairs => Completion::Pairs,
        FoundationOrder::BaseUp => base_rank(piles).map_or(Completion::Ace, Completion::Rank),
        FoundationOrder::AceUp | FoundationOrder::None => Completion::Ace,
    }
}

/// Whether empty tableau slots of `variant` represent open grid gaps rather than empty columns.
pub(super) fn hide_empty_tableau(variant: Variant) -> bool {
    variant.spec().stock == StockKind::RefillGrid
}

/// Whether a single-stack reserve (`PileRef::Cell(0)`) should show its remaining card count.
pub(super) fn reserve_count(variant: Variant, piles: &[PileSnapshot]) -> bool {
    variant.has_reserve()
        && piles
            .iter()
            .filter(|snapshot| matches!(snapshot.pile, PileRef::Cell(_)))
            .count()
            == 1
}

fn len_of(piles: &[PileSnapshot], pile: PileRef) -> usize {
    piles
        .iter()
        .find(|snapshot| snapshot.pile == pile)
        .map_or(0, |snapshot| snapshot.cards.len())
}

fn run_start(piles: &[PileSnapshot], pile: PileRef, count: usize) -> usize {
    len_of(piles, pile).saturating_sub(count)
}

fn top(piles: &[PileSnapshot], pile: PileRef) -> CardPos {
    CardPos {
        pile,
        index: len_of(piles, pile).saturating_sub(1),
    }
}

fn hint_source(
    piles: &[PileSnapshot],
    pile: PileRef,
    count: usize,
) -> impl Iterator<Item = CardPos> {
    let len = len_of(piles, pile);
    (len.saturating_sub(count)..len).map(move |index| CardPos { pile, index })
}

fn hints(piles: &[PileSnapshot], hint: Move) -> Vec<CardPos> {
    match hint {
        Move::Stock => vec![top(piles, PileRef::Stock)],
        Move::Redeal => Vec::new(),
        Move::Transfer { from, to, count } => hint_source(piles, from, usize::from(count))
            .chain([top(piles, to)])
            .collect(),
        Move::Extract { from, index, to } => vec![
            CardPos {
                pile: from,
                index: usize::from(index),
            },
            top(piles, to),
        ],
        Move::Remove { first, second } => {
            let (first, second) = super::hint::orient_remove(first, second);
            [Some(first), second]
                .into_iter()
                .flatten()
                .map(|pile| top(piles, pile))
                .collect()
        }
    }
}

/// The piles whose card the game reports as covered: they are drawn in the blocked style.
pub(super) fn blocked(game: &dyn Game, piles: &[PileSnapshot]) -> Vec<PileRef> {
    piles
        .iter()
        .map(|snapshot| snapshot.pile)
        .filter(|&pile| game.is_covered(pile))
        .collect()
}

/// The highlights for the cursor, the picked run with its targets, and the hint.
pub(super) fn build(
    piles: &[PileSnapshot],
    cursor: &Cursor,
    pick: Option<&Pick>,
    hint: Option<Move>,
) -> Marks {
    Marks {
        focus: Some(CardPos {
            pile: cursor.pile,
            index: run_start(piles, cursor.pile, cursor.depth),
        }),
        selected: pick.map(|pick| CardPos {
            pile: pick.source,
            index: pick.extract_index.map_or_else(
                || run_start(piles, pick.source, usize::from(pick.count)),
                usize::from,
            ),
        }),
        selected_single: pick.is_some_and(|pick| pick.extract_index.is_some()),
        targets: pick
            .map(|pick| pick.choices.iter().filter_map(|c| c.target).collect())
            .unwrap_or_default(),
        hints: hint.map(|mv| hints(piles, mv)).unwrap_or_default(),
        ..Marks::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_follows_foundation_order_for_every_variant() {
        for variant in Variant::DEFINED {
            let piles = oxysol_core::deal(variant, 42).piles();
            let expected = match variant.spec().foundation {
                FoundationOrder::KingDown => Completion::King,
                FoundationOrder::PairsToThirteen => Completion::Thirteen,
                FoundationOrder::SameRankPairs => Completion::Pairs,
                FoundationOrder::BaseUp => {
                    Completion::Rank(base_rank(&piles).expect("base rank dealt"))
                }
                FoundationOrder::AceUp | FoundationOrder::None => Completion::Ace,
            };
            assert_eq!(completion(variant, &piles), expected, "{variant:?}");
        }
    }

    #[test]
    fn reserve_count_is_shown_only_for_a_stacked_reserve() {
        let canfield_piles = oxysol_core::deal(Variant::Canfield, 42).piles();
        assert!(reserve_count(Variant::Canfield, &canfield_piles));
        let mice = Variant::Scorpion(oxysol_core::ScorpionRules::ThreeBlindMice);
        let mice_piles = oxysol_core::deal(mice, 42).piles();
        assert!(!reserve_count(mice, &mice_piles));
    }
}
