//! The kinds of moves the playouts reach, and the set every variant must keep.

use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, Move, PileRef, PyramidRules, ScorpionRules,
    SuitCount, Variant, YukonRules,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PileKind {
    Stock,
    Waste,
    Foundation,
    Tableau,
    Cell,
    Pyramid,
}

impl PileKind {
    const fn of(pile: PileRef) -> Self {
        match pile {
            PileRef::Stock => Self::Stock,
            PileRef::Waste => Self::Waste,
            PileRef::Foundation(_) => Self::Foundation,
            PileRef::Tableau(_) => Self::Tableau,
            PileRef::Cell(_) => Self::Cell,
            PileRef::Pyramid { .. } => Self::Pyramid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MoveKind {
    Stock,
    Redeal,
    Transfer {
        from: PileKind,
        to: PileKind,
    },
    Extract {
        from: PileKind,
        to: PileKind,
    },
    Remove {
        first: PileKind,
        second: Option<PileKind>,
    },
}

impl MoveKind {
    pub fn of(mv: Move) -> Self {
        match mv {
            Move::Stock => Self::Stock,
            Move::Redeal => Self::Redeal,
            Move::Transfer { from, to, .. } => Self::Transfer {
                from: PileKind::of(from),
                to: PileKind::of(to),
            },
            Move::Extract { from, to, .. } => Self::Extract {
                from: PileKind::of(from),
                to: PileKind::of(to),
            },
            Move::Remove {
                first,
                second: None,
            } => Self::Remove {
                first: PileKind::of(first),
                second: None,
            },
            Move::Remove {
                first,
                second: Some(second),
            } => {
                let (first, second) = ordered(PileKind::of(first), PileKind::of(second));
                Self::Remove {
                    first,
                    second: Some(second),
                }
            }
        }
    }
}

fn ordered(first: PileKind, second: PileKind) -> (PileKind, PileKind) {
    if first <= second {
        (first, second)
    } else {
        (second, first)
    }
}

const KLONDIKE: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Waste,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Waste,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Foundation,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const SPIDER: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const FREECELL: &[MoveKind] = &[
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Cell,
    },
    MoveKind::Transfer {
        from: PileKind::Cell,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Cell,
        to: PileKind::Tableau,
    },
];

const PYRAMID: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Remove {
        first: PileKind::Stock,
        second: None,
    },
    MoveKind::Remove {
        first: PileKind::Stock,
        second: Some(PileKind::Waste),
    },
    MoveKind::Remove {
        first: PileKind::Stock,
        second: Some(PileKind::Pyramid),
    },
    MoveKind::Remove {
        first: PileKind::Waste,
        second: None,
    },
    MoveKind::Remove {
        first: PileKind::Waste,
        second: Some(PileKind::Pyramid),
    },
    MoveKind::Remove {
        first: PileKind::Pyramid,
        second: None,
    },
    MoveKind::Remove {
        first: PileKind::Pyramid,
        second: Some(PileKind::Pyramid),
    },
];

const YUKON: &[MoveKind] = &[
    MoveKind::Transfer {
        from: PileKind::Foundation,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const YUKON_AUSTRALIAN: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Waste,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Waste,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Foundation,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const SCORPION: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const SCORPION_THREE_BLIND_MICE: &[MoveKind] = &[
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Cell,
        to: PileKind::Tableau,
    },
];

const GOLF: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Waste,
    },
];

const TRIPEAKS: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Pyramid,
        to: PileKind::Waste,
    },
];

const CANFIELD: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Transfer {
        from: PileKind::Cell,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Cell,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Waste,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Waste,
        to: PileKind::Tableau,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const BELLE_LUCIE: &[MoveKind] = &[
    MoveKind::Redeal,
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Foundation,
    },
    MoveKind::Transfer {
        from: PileKind::Tableau,
        to: PileKind::Tableau,
    },
];

const MONTE_CARLO: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Remove {
        first: PileKind::Tableau,
        second: Some(PileKind::Tableau),
    },
];

const MONTE_CARLO_THIRTEENS: &[MoveKind] = &[
    MoveKind::Stock,
    MoveKind::Remove {
        first: PileKind::Tableau,
        second: Some(PileKind::Tableau),
    },
    MoveKind::Remove {
        first: PileKind::Tableau,
        second: None,
    },
];

const NESTOR: &[MoveKind] = &[
    MoveKind::Remove {
        first: PileKind::Tableau,
        second: Some(PileKind::Tableau),
    },
    MoveKind::Remove {
        first: PileKind::Tableau,
        second: Some(PileKind::Cell),
    },
    MoveKind::Remove {
        first: PileKind::Cell,
        second: Some(PileKind::Cell),
    },
];

pub fn pinned_kinds(variant: Variant) -> &'static [MoveKind] {
    match variant {
        Variant::Klondike(DrawCount::One | DrawCount::Three) => KLONDIKE,
        Variant::Spider(SuitCount::One | SuitCount::Two | SuitCount::Four) => SPIDER,
        Variant::FreeCell(
            FreeCellRules::Classic
            | FreeCellRules::BakersGame
            | FreeCellRules::EightOff
            | FreeCellRules::SeahavenTowers,
        ) => FREECELL,
        Variant::Pyramid(PyramidRules::Relaxed | PyramidRules::Classic) => PYRAMID,
        Variant::Yukon(
            YukonRules::Classic | YukonRules::Russian | YukonRules::Alaska | YukonRules::Moosehide,
        ) => YUKON,
        Variant::Yukon(YukonRules::Australian) => YUKON_AUSTRALIAN,
        Variant::Scorpion(ScorpionRules::Classic | ScorpionRules::Wasp) => SCORPION,
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => SCORPION_THREE_BLIND_MICE,
        Variant::Golf => GOLF,
        Variant::TriPeaks => TRIPEAKS,
        Variant::Canfield => CANFIELD,
        Variant::BelleLucie => BELLE_LUCIE,
        Variant::MonteCarlo(MonteCarloRules::Classic) => MONTE_CARLO,
        Variant::MonteCarlo(MonteCarloRules::Thirteens) => MONTE_CARLO_THIRTEENS,
        Variant::Nestor => NESTOR,
    }
}
