//! Screens and what they share with the application shell.
//!
//! A screen never touches the application directly. It receives a read-only [`ViewCtx`], and what
//! it wants done comes back as an [`Effect`] that `App` applies.

pub mod achievements;
pub mod board;
pub mod focus;
pub mod game_select;
pub mod latest;
pub mod main_menu;
pub mod settings;
pub mod stats;

use std::time::{Duration, Instant};

use oxysol_core::Variant;

use crate::audio::{AudioStatus, SoundSample, StyleInfo};
use crate::caps::TerminalCaps;
use crate::console::FontFacts;
pub use crate::effect::Effect;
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
}

/// Declares an enum together with its `ALL`, both from one list of variants in the order they are
/// written. A list written twice drifts: a variant missing from a hand-written `ALL` still
/// compiles, and no check over that `ALL` can see it, so the menu or the tab bar would silently
/// lose an entry. Here the list exists once, and `ALL` cannot disagree with it.
macro_rules! listed_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$variant_meta:meta])* $variant:ident ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $( $(#[$variant_meta])* $variant, )+
        }

        impl $name {
            /// Every variant, in the order it is declared.
            pub const ALL: [Self; [$($name::$variant),+].len()] = [$($name::$variant),+];
        }
    };
}

pub(crate) use listed_enum;
