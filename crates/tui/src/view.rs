//! What a screen or a dialog may read of the application while it draws or handles input.

use std::time::Duration;

use oxysol_core::Variant;

use crate::audio::{AudioStatus, SoundSample, StyleInfo};
use crate::caps::TerminalCaps;
use crate::clock::Instant;
use crate::console::FontFacts;
use crate::events::{LatestAchievement, Notice};
use crate::glyphs::Glyphs;
use crate::settings::{Settings, SoundField};
use crate::theme::Theme;

/// The saved game as the main menu names it in its Resume row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavedSummary {
    pub variant: Variant,
    pub elapsed: Duration,
    pub moves: usize,
}

/// The Sound row sample that plays now, and the piece it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayingSample<'a> {
    pub field: SoundField,
    pub sample: SoundSample,
    pub piece: Option<&'a PlayingPiece>,
}

/// The piece named by the playing sample: its English title, the localization key of its genre or
/// win family, and its one-based place among the pieces of that group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayingPiece {
    pub title: String,
    pub group_key: &'static str,
    pub index: usize,
    pub count: usize,
}

/// Everything a screen may read while drawing or handling input.
pub struct ViewCtx<'a> {
    pub theme: &'a Theme,
    pub glyphs: &'a Glyphs,
    pub settings: &'a Settings,
    pub caps: &'a TerminalCaps,
    pub audio_status: AudioStatus,
    pub sound_styles: &'a [StyleInfo],
    /// The saved game, if any; `None` hides the Resume row.
    pub saved: Option<SavedSummary>,
    /// Every game variant that has an unfinished deal waiting to be resumed.
    pub waiting_games: &'a [Variant],
    /// The last cell the mouse reported; a footer button under it is drawn as hovered.
    pub pointer: Option<(u16, u16)>,
    pub now: Instant,
    /// The terminal and the state of the oXySol console font.
    pub font: FontFacts,
    /// The active notification to display in the status area, if any.
    pub notice: Option<&'a Notice>,
    /// The latest earned achievement, for the corner of the menu and the board; `None` before
    /// the first one is earned.
    pub latest_achievement: Option<&'a LatestAchievement>,
    /// The Sound row and sample that play now, owned by `App`; `None` while silent.
    pub playing_sample: Option<PlayingSample<'a>>,
    /// Whether a window takes the keys of the screen: one over it, or a docked one with the focus. The
    /// key line of the screen and the `Do:` row of the board then stay empty, because their keys do
    /// something else or nothing, and a click on them runs nothing.
    pub keys_covered: bool,
}
