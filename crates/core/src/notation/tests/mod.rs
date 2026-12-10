//! Round trips, uniqueness and errors of every code of every game (P8-35).

mod card;
mod moves;
mod pile;

use crate::game::{DrawCount, FreeCellRules, PyramidRules, ScorpionRules, Variant};

const SEEDS: [u64; 3] = [0, 42, 2026];
const MOVES_PER_GAME: usize = 10;

fn klondike() -> Variant {
    Variant::Klondike(DrawCount::One)
}

fn freecell() -> Variant {
    Variant::FreeCell(FreeCellRules::Classic)
}

fn pyramid() -> Variant {
    Variant::Pyramid(PyramidRules::Relaxed)
}

fn mice() -> Variant {
    Variant::Scorpion(ScorpionRules::ThreeBlindMice)
}
