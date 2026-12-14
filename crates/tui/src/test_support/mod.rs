//! Doubles and helpers shared by the tests of this crate: shared-state storage and audio,
//! and a harness that drives `App` on a `TestBackend` terminal.

mod audio;
mod fixtures;
mod harness;
mod layout;
mod menu;
mod pane;
mod render;
mod scrollbar;
mod solver;

pub use crate::test_doubles::{
    ClipboardLog, ExporterLog, RecordingClipboard, RecordingExporter, SharedStorage, sound_styles,
};
pub use audio::{AudioCall, AudioLog, RecordingAudio};
pub use fixtures::{GAMES, PLAIN, TEST_VERSION, TRUE_COLOR};
pub use harness::Harness;
pub use layout::{compute, compute_with, compute_within};
pub use pane::pane_bounds;
pub use render::{lines_without_pane, pane_cells};
pub use scrollbar::{BarFrame, bar_column, bar_column_in, bar_x_in, open_screen, wheel};
pub use solver::{StubSolver, StubState};
