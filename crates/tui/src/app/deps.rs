//! The services `App` takes from the outside world.

use super::display::DisplayDeps;
use crate::audio::{Audio, StyleInfo};
use crate::caps::TerminalCaps;
use crate::clipboard::Clipboard;
use crate::export::Exporter;
use crate::i18n::Locale;
use crate::solver::Solver;
use crate::storage::Storage;
use crate::theme::UserTheme;
use oxysol_core::{Catalog, Variant};

/// Everything the application needs from the outside world.
pub struct Deps {
    pub storage: Box<dyn Storage>,
    pub audio: Box<dyn Audio>,
    pub clipboard: Box<dyn Clipboard>,
    pub exporter: Box<dyn Exporter>,
    pub caps: TerminalCaps,
    /// Fresh seed for "New game"; a typed seed bypasses it.
    pub seeds: Box<dyn FnMut() -> u64>,
    /// Current UTC time in Unix milliseconds, for the dates of earned achievements; the binary
    /// reads the system clock, a headless run its virtual clock.
    pub unix_ms: Box<dyn FnMut() -> i64>,
    /// Entertainment RNG seed for win celebrations, separate from deal seeds.
    pub celebration_seed: u64,
    /// A seed from the command line: the main menu opens on the games dealt from it.
    pub start_seed: Option<u64>,
    /// A game from the command line: the board opens on this game at once, giving up a saved game.
    pub start_game: Option<Variant>,
    /// A language from the command line: used for this run only, not saved.
    pub start_locale: Option<Locale>,
    /// The sound styles the settings offer, in order; the binary embeds them.
    pub sound_styles: Vec<StyleInfo>,
    /// Optional user theme (`theme.toml` in the data directory), loaded once at startup.
    pub user_theme: UserTheme,
    /// Checks deals off the UI thread: the search for a winnable deal and the check of a typed
    /// seed.
    pub solver: Box<dyn Solver>,
    /// The console switch for full screen and the facts the decision needs.
    pub display: DisplayDeps,
    /// The effective version the main menu shows; the binary computes it at build time.
    pub version: &'static str,
    /// The time zone of the statistics history; the binary reads the system offset at startup.
    pub zone: Zone,
    /// The families the menu and the statistics walk over; the binary hands in the standard list.
    pub catalog: Catalog,
}

/// The time zone the statistics history shows its times in. The binary reads the system's offset
/// from UTC once at startup; when the system cannot give it, the history stays in UTC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Zone {
    /// The system's local time zone, `minutes` east of UTC (negative to the west).
    Local { minutes: i32 },
    /// UTC, because the local offset is unknown.
    #[default]
    Utc,
}

impl Zone {
    /// The offset from UTC in whole minutes; zero for UTC.
    pub const fn minutes(self) -> i32 {
        match self {
            Self::Local { minutes } => minutes,
            Self::Utc => 0,
        }
    }
}
