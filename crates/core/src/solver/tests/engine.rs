//! Games of the real engine that can be copied, so that a check tries a move without replaying the
//! game from its deal.

use crate::game::{Game, GameOptions, Variant};
use crate::games::freecell::FreeCell;
use crate::games::golf::Golf;
use crate::games::klondike::Klondike;
use crate::games::pyramid::Pyramid;
use crate::games::scorpion::Scorpion;
use crate::games::spider::Spider;
use crate::games::tripeaks::TriPeaks;
use crate::games::yukon::Yukon;
use crate::moves::Move;

pub(in crate::solver) trait Engine: Game {
    fn copy(&self) -> Box<dyn Engine>;
}

impl<G: Game + Clone + 'static> Engine for G {
    fn copy(&self) -> Box<dyn Engine> {
        Box::new(self.clone())
    }
}

/// The game `deal` deals, as an [`Engine`].
pub(in crate::solver) fn dealt(variant: Variant, seed: u64) -> Box<dyn Engine> {
    let options = GameOptions::DEFAULT;
    match variant {
        Variant::Klondike(draw) => Box::new(Klondike::deal_with(draw, seed, options)),
        Variant::Spider(suits) => Box::new(Spider::deal_with(suits, seed, options)),
        Variant::FreeCell(rules) => Box::new(FreeCell::deal_with(rules, seed, options)),
        Variant::Pyramid(rules) => Box::new(Pyramid::deal(rules, seed)),
        Variant::Yukon(rules) => Box::new(Yukon::deal(rules, seed)),
        Variant::Scorpion(rules) => Box::new(Scorpion::deal(rules, seed)),
        Variant::Golf => Box::new(Golf::deal_with(seed, options)),
        Variant::TriPeaks => Box::new(TriPeaks::deal_with(seed, options)),
    }
}

/// A copy of `game` after `moves`, all of which must be legal.
#[track_caller]
pub(in crate::solver) fn after(game: &dyn Engine, moves: &[Move]) -> Box<dyn Engine> {
    let mut next = game.copy();
    for &mv in moves {
        next.apply(mv).unwrap();
    }
    next
}
