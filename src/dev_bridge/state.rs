//! The state a response carries.

use oxysol_tui::{Headless, Target, UiSnapshot};
use serde::Serialize;

/// The `state` of a response.
#[derive(Debug, Clone, Serialize)]
pub struct BridgeState {
    #[serde(flatten)]
    pub ui: UiSnapshot,
    /// What a `mouse` command can name on the frame.
    pub targets: Vec<Target>,
}

impl BridgeState {
    pub(super) fn of(headless: &Headless) -> Self {
        Self {
            ui: headless.snapshot(),
            targets: headless.targets(),
        }
    }
}
