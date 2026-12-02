//! Constants the test fixtures share: the version string and two terminal capability sets.

use crate::caps::{ColorDepth, TerminalCaps};

/// The version string the test harness gives the menu.
pub const TEST_VERSION: &str = "1.2.3-test";

pub const TRUE_COLOR: TerminalCaps = TerminalCaps {
    color: ColorDepth::TrueColor,
    unicode: true,
    remote: false,
};

pub const PLAIN: TerminalCaps = TerminalCaps {
    color: ColorDepth::Ansi16,
    unicode: false,
    remote: false,
};
