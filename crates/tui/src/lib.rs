//! Terminal user interface of oXySol. Renders the engine state and turns input into commands.

pub mod action;
pub mod announce;
pub mod app;
pub mod audio;
mod board_entries;
pub mod caps;
pub mod card_style;
pub mod celebration;
#[cfg(feature = "dev")]
pub mod click_targets;
pub mod clipboard;
pub mod clock;
mod console;
pub mod dialog;
mod effect;
pub mod events;
pub mod export;
pub mod game_ui;
mod glyph_mode;
pub mod glyphs;
#[cfg(feature = "dev")]
pub mod headless;
pub mod i18n;
pub mod input;
pub mod layout;
pub mod mouse;
pub mod screens;
pub mod settings;
pub mod solver;
pub mod storage;
pub mod terminal;
pub mod text;
pub mod theme;
#[cfg(feature = "dev")]
pub mod trace;
mod view;
mod wgl4;
pub mod widgets;

#[cfg(test)]
mod accessibility_tests;
#[cfg(any(test, feature = "dev"))]
mod test_doubles;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod wide_locale_tests;

pub use action::{Screen, SearchCommand};
#[cfg(feature = "dev")]
pub use app::snapshot::{
    CellPos, DockSnapshot, FocusSnapshot, GameStats, LegalAction, OverlayKind, RectSnapshot,
    ScreenAction, ScreenKind, UiSnapshot,
};
pub use app::{App, Deps};
pub use audio::{Audio, AudioSettings, AudioStatus, NullAudio, SoundCue, StyleInfo};
pub use celebration::CelebrationId;
#[cfg(feature = "dev")]
pub use click_targets::{Target, TargetKind};
pub use clipboard::{Clipboard, ClipboardError, NullClipboard};
#[cfg(feature = "dev")]
pub use clock::VirtualClock;
pub use clock::{Clock, SystemClock, Zone};
pub use export::{ExportError, ExportFormat, ExportRequest, ExportView, Exporter, NullExporter};
#[cfg(feature = "dev")]
pub use headless::lint::{LayoutWarning, LintCode, LintInput, Severity};
#[cfg(feature = "dev")]
pub use headless::{ActionError, Headless, HeadlessConfig};
pub use input::Input;
/// The terminal event types of [`Input`], so that callers can build input without their
/// own dependency.
pub use ratatui::crossterm;
pub use settings::Settings;
#[cfg(feature = "dev")]
pub use solver::SyncSolver;
pub use solver::{
    Answer, DealCheck, Lane, NullSolver, Proof, Query, Solver, Win, prove, solve_query,
};
pub use storage::{
    AssistCounters, GameCounters, GameId, GameRecord, Outcome, SavedGame, Storage, StorageError,
};
pub use terminal::{RestoreFailure, TuiError, restore_terminal, run};
#[cfg(feature = "dev")]
pub use trace::{LayoutTrace, TraceEntry, TraceRole};
pub use widgets::overlay::{Modal, SearchProgress};
