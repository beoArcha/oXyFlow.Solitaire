//! Doubles and helpers shared by the tests of this crate: shared-state storage and audio,
//! and a harness that drives `App` on a `TestBackend` terminal.

mod audio;
mod fixtures;
mod harness;
mod pane;
mod render;
mod solver;

pub use crate::test_doubles::{ClipboardLog, RecordingClipboard, SharedStorage, sound_styles};
pub use audio::{AudioLog, RecordingAudio};
pub use fixtures::{PLAIN, TEST_VERSION, TRUE_COLOR};
pub use harness::Harness;
pub use pane::pane_bounds;
pub use render::{lines_without_pane, pane_cells};
pub use solver::{StubSolver, StubState};
