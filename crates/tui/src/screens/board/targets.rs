//! The piles and cards a click reaches, named by their notation codes.

use oxysol_core::notation::{card_code, pile_code};
use oxysol_core::{PileSnapshot, Variant};

use super::BoardScreen;
use super::cursor::focusable;
use crate::click_targets::{Target, TargetKind, middle_of};
use crate::layout::{BoardGeometry, Hit, PileGeometry};

impl BoardScreen {
    /// The piles, then the face-up cards that show, in the order of the piles. A pile is clicked on
    /// its top card. Face-down cards have no name, as in the player view of the export.
    pub(crate) fn dev_targets(&self) -> Vec<Target> {
        let (Some(session), Some(geometry)) = (self.session.as_ref(), self.placed()) else {
            return Vec::new();
        };
        let piles = self.piles();
        let placed = || piles.iter().zip(&geometry.piles);
        let mut targets: Vec<Target> = placed()
            .filter_map(|(pile, place)| pile_target(session.variant(), pile, place, geometry))
            .collect();
        let cards = placed()
            .flat_map(|(pile, place)| card_targets(session.variant(), pile, place, geometry))
            .collect();
        targets.extend(name_cards(cards));
        targets
    }
}

fn pile_target(
    variant: Variant,
    pile: &PileSnapshot,
    place: &PileGeometry,
    geometry: &BoardGeometry,
) -> Option<Target> {
    if !focusable(variant, pile) {
        return None;
    }
    let hit = Hit {
        pile: pile.pile,
        card: place.cards.len().checked_sub(1),
    };
    let rect = *place.cards.last().unwrap_or(&place.slot);
    let cell = middle_of(rect, |(x, y)| geometry.hit(x, y) == Some(hit))?;
    Some(Target::new(
        pile_code(variant, pile.pile),
        TargetKind::Pile,
        cell,
    ))
}

/// A card that shows: its code, its place in its pile and the cell to click.
struct ShownCard {
    code: String,
    place: String,
    cell: (u16, u16),
}

/// The face-up cards a click acts on: any of a column, only the top one of every other pile, where
/// a click on a lower card counts for the top.
fn card_targets(
    variant: Variant,
    pile: &PileSnapshot,
    place: &PileGeometry,
    geometry: &BoardGeometry,
) -> Vec<ShownCard> {
    let cards = pile.cards.iter().zip(&place.cards).enumerate();
    cards
        .filter(|(index, (card, _))| {
            card.face_up && (pile.pile.has_depth() || index + 1 == pile.cards.len())
        })
        .filter_map(|(index, (card, rect))| {
            let hit = Hit {
                pile: pile.pile,
                card: Some(index),
            };
            let cell = middle_of(*rect, |(x, y)| geometry.hit(x, y) == Some(hit))?;
            Some(ShownCard {
                code: card_code(card.card),
                place: format!("{}.{}", pile_code(variant, pile.pile), index + 1),
                cell,
            })
        })
        .collect()
}

/// Names each card by its code. A game of two decks can show one code twice; those cards get their
/// place as well, so that no name means two cards.
fn name_cards(cards: Vec<ShownCard>) -> Vec<Target> {
    let twice = |code: &str| cards.iter().filter(|card| card.code == code).count() > 1;
    cards
        .iter()
        .map(|card| {
            let id = if twice(&card.code) {
                format!("{}@{}", card.code, card.place)
            } else {
                card.code.clone()
            };
            Target::new(id, TargetKind::Card, card.cell)
        })
        .collect()
}
