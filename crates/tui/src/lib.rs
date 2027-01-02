//! Terminal user interface of oXySol. Renders the engine state and turns input into commands.
//!
//! The crate root re-exports the application shell, runner, display and service contracts, and
//! (under feature `dev`) the headless testing harness; multi-item value areas (`audio`, `caps`,
//! `i18n`, `settings`, `theme`, and `site` under `dev`) keep small curated modules, and every
//! other module is private.

mod action;
mod announce;
mod app;
pub mod audio;
mod board_entries;
pub mod caps;
mod card_style;
mod celebration;
#[cfg(feature = "dev")]
mod click_targets;
mod clipboard;
mod clock;
mod console;
mod dialog;
mod effect;
mod events;
mod export;
mod game_ui;
mod glyph_mode;
mod glyphs;
#[cfg(feature = "dev")]
mod headless;
pub mod i18n;
mod input;
mod layout;
mod mouse;
mod screens;
pub mod settings;
mod solver;
mod storage;
mod terminal;
mod text;
pub mod theme;
#[cfg(feature = "dev")]
mod trace;
mod view;
mod wgl4;
mod widgets;

#[cfg(test)]
mod accessibility_tests;
#[cfg(any(test, feature = "dev"))]
mod test_doubles;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod wide_locale_tests;

pub use action::Screen;
#[cfg(feature = "dev")]
pub use app::snapshot::{
    CellPos, DockSnapshot, FocusSnapshot, GameStats, LegalAction, OverlayKind, RectSnapshot,
    ScreenAction, ScreenKind, UiSnapshot, WinPieceSnapshot, WinSnapshot,
};
pub use app::{
    App, CardFontState, ConsoleDisplay, ConsoleFont, Deps, DisplayDeps, DisplayFacts, FontStep,
    NullConsoleFont, PriorityControl, PriorityDeps, PriorityOutcome, WindowFit, fitted_font_size,
};
#[cfg(feature = "dev")]
pub use app::{PlayRefusal, WinRefusal};
pub use audio::{Audio, AudioSettings, AudioStatus, NullAudio, SoundCue, StyleInfo};
pub use celebration::CelebrationId;
#[cfg(feature = "dev")]
pub use celebration::{CelebrationFamily, CelebrationInfo, celebration_info};
#[cfg(feature = "dev")]
pub use click_targets::{Target, TargetKind};
pub use clipboard::{Clipboard, ClipboardError, NullClipboard};
pub use clock::{Clock, Zone};
#[cfg(feature = "dev")]
pub use clock::{Date, VirtualClock};
pub use export::{ExportError, ExportFormat, ExportRequest, ExportView, Exporter, NullExporter};
#[cfg(feature = "dev")]
pub use headless::lint::{LayoutWarning, LintCode, Severity};
#[cfg(feature = "dev")]
pub use headless::{
    ActionError, DEFAULT_STRIP_FRAMES, Headless, HeadlessConfig, RenderedStripFrame, STRIP_COUNTS,
    StripFrame, strip_frames, strip_label,
};
pub use input::{Input, KEY_TABLE};
/// The terminal event types of [`Input`], so that callers can build input without their
/// own dependency.
pub use ratatui::crossterm;
pub use screens::main_menu::MenuItem;
pub use screens::settings::Tab as SettingsTab;
pub use settings::Settings;
pub use solver::{Answer, Lane, NullSolver, Proof, Query, Solver, Win, prove, solve_query};
pub use storage::memory::MemoryStorage;
pub use storage::{
    AssistCounters, EarnedAchievement, GameCounters, GameId, GameRecord, Outcome, SavedGame,
    Storage, StorageError, StoredGame,
};
pub use terminal::{RestoreFailure, TuiError, restore_terminal, run};
pub use text::width as text_width;
pub use widgets::overlay::{HelpTab, HelpWindow, Modal, TextDialog};
#[cfg(feature = "dev")]
pub use widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

/// Curated inputs for generating the player site's controls and rules pages.
#[cfg(feature = "dev")]
pub mod site {
    pub use crate::action::HelpGroup;
    pub use crate::input::KeySpec;
    pub use crate::widgets::overlay::{
        Block, SiteKeyRow, SiteRuleOption, SiteRulePage, SiteRuleSummary, site_key_rows,
        site_rule_pages,
    };
}
