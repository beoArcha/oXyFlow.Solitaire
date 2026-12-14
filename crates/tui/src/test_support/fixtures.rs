//! Constants the test fixtures share: the version string and two terminal capability sets.

use oxysol_core::{DrawCount, FreeCellRules, PyramidRules, SuitCount, Variant};

use crate::caps::{ColorDepth, TerminalCaps};

/// The version string the test harness gives the menu.
pub const TEST_VERSION: &str = "1.2.3-test";

pub const TRUE_COLOR: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};

/// The variants the board tests draw in their frame checks: the four board shapes.
pub const GAMES: [Variant; 4] = [
    Variant::Klondike(DrawCount::Three),
    Variant::Spider(SuitCount::Two),
    Variant::FreeCell(FreeCellRules::Classic),
    Variant::Pyramid(PyramidRules::Relaxed),
];

pub const PLAIN: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: false,
};
