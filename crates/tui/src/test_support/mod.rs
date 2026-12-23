//! Doubles and helpers shared by the tests of this crate: shared-state storage and audio,
//! and a harness that drives `App` on a `TestBackend` terminal.

mod audio;
mod fixtures;
mod harness;
mod layout;
mod log;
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
pub use layout::{
    compute, compute_on_screen, compute_on_screen_within, compute_with, compute_within,
};
pub use log::capture_logs;
pub use pane::pane_bounds;
pub use render::{lines_without_pane, pane_cells};
pub use scrollbar::{BarFrame, bar_column, bar_column_in, bar_x_in, open_screen, wheel};
pub use solver::{StubSolver, StubState};

use crate::glyphs::is_wgl4;

/// Romanian is offered although its comma-below letters fall outside
/// WGL4: drawn locale text may contain them (a console whose font lacks
/// them shows boxes there), while glyph art may not.
pub(crate) const ROMANIAN_COMMA_BELOW: [char; 4] = ['ș', 'ț', 'Ș', 'Ț'];

/// Whether a character of drawn text is allowed on screen: ASCII, a
/// WGL4 character, or a Romanian comma-below letter.
pub(crate) fn is_wgl4_or_romanian(ch: char) -> bool {
    ch.is_ascii() || is_wgl4(ch) || ROMANIAN_COMMA_BELOW.contains(&ch)
}
