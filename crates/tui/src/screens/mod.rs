//! Screens and what they share with the application shell.
//!
//! A screen never touches the application directly. It receives a read-only [`ViewCtx`], and what
//! it wants done comes back as an [`Effect`] that `App` applies.

pub mod achievements;
pub mod board;
pub mod focus;
pub mod game_select;
pub mod game_ui;
pub mod latest;
pub mod main_menu;
pub mod option_ui;
pub mod settings;
pub mod stats;
pub mod variant_ui;

use std::time::{Duration, Instant};

use oxysol_core::{GameOptions, Variant};

pub use game_ui::{family_title_key, rules_name_key, variant_label_key};
pub use variant_ui::{VariantUi, variant_ui};

use crate::action::{BoardInput, Screen, SearchCommand};
use crate::audio::{AudioStatus, SoundSample, StyleInfo};
use crate::caps::TerminalCaps;
use crate::console::FontFacts;
use crate::dialog::DialogRequest;
use crate::events::{LatestAchievement, Notice};
use crate::glyphs::Glyphs;
use crate::settings::{CardSizeSetting, Settings};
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
    pub field: settings::options::Field,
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

/// A request from a screen or a dialog to the application.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    None,
    Goto(Screen),
    /// Deal `variant`; `None` asks the application for a fresh seed. `undo_allowed` is the undo
    /// mode of the new game.
    Start {
        variant: Variant,
        seed: Option<u64>,
        undo_allowed: bool,
    },
    /// Deal `variant` from `seed` with the rule options it was played with (a replay from the
    /// history), whatever the settings say for the next game.
    Replay {
        variant: Variant,
        seed: u64,
        options: GameOptions,
        undo_allowed: bool,
    },
    /// A button of the search dialog for a winnable deal.
    SearchStep(SearchCommand),
    /// Restore the saved game.
    Resume,
    /// Deal the game that was just played again from its seed (a button of the win dialog).
    SameSeed,
    /// Deal the running game again from its seed, with an empty history.
    Restart,
    /// Replace the settings; the application applies and saves them.
    Apply(Settings),
    /// Show `Settings` at once without saving them: a change of the Interface section. It is kept
    /// or undone when the player leaves the settings screen.
    Preview(Settings),
    /// Leave the settings screen for `to`, keeping the previewed interface changes (`keep`) or
    /// undoing them.
    LeaveSettings {
        keep: bool,
        to: Screen,
    },
    Open(DialogRequest<Effect>),
    /// Set the card size and save it with the settings (the zoom keys of the board).
    CardSize(CardSizeSetting),
    /// Run a board input as its key would, after a dialog closed (a button of the moves window).
    Board(BoardInput),
    /// Open the "How to play" window on the game being played, or on Klondike.
    HowToPlay,
    /// Play the sample of the focused Sound row, or stop the one that plays.
    Listen,
    /// Copy the seed to the clipboard and announce the result.
    CopySeed(u64),
    /// Write the export of the running game and announce the file it wrote.
    Export,
    /// Ask the solver whether the running deal and the position in play can be won.
    Winnable,
    /// Ask the solver for the best move from the current position (`b`).
    BestMove,
    /// Ask the solver for a full-knowledge hint (`h` with full knowledge), sharing the same path
    /// as [`Effect::BestMove`].
    FullHint,
    /// Ask the solver whether these games of the history were winnable; the answers are stored.
    CheckWinnable(Vec<stats::Target>),
    /// Soft-delete the game history and statistics while keeping any saved game.
    ClearHistory,
    Quit,
}

impl Effect {
    /// Whether this effect makes no menu sound of its own: nothing happened, only settings or a
    /// preview changed, a sample toggled, or a background search was cancelled.
    pub const fn is_silent(&self) -> bool {
        match self {
            Effect::None | Effect::Apply(_) | Effect::Preview(_) | Effect::Listen => true,
            Effect::SearchStep(command) => match command {
                SearchCommand::Cancel => true,
                SearchCommand::More | SearchCommand::PlayUnproven => false,
            },
            Effect::Goto(_)
            | Effect::Start { .. }
            | Effect::Replay { .. }
            | Effect::Resume
            | Effect::SameSeed
            | Effect::Restart
            | Effect::LeaveSettings { .. }
            | Effect::Open(_)
            | Effect::CardSize(_)
            | Effect::Board(_)
            | Effect::HowToPlay
            | Effect::CopySeed(_)
            | Effect::Export
            | Effect::Winnable
            | Effect::BestMove
            | Effect::FullHint
            | Effect::CheckWinnable(_)
            | Effect::ClearHistory
            | Effect::Quit => false,
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Locale, set_locale, t};

    #[test]
    fn every_variant_has_its_hints_and_goal_in_every_locale() {
        for locale in Locale::offered() {
            set_locale(locale);
            for variant in Variant::ALL {
                let ui = variant_ui(variant);
                for key in [ui.difficulty_key, ui.hint_key, ui.goal_key] {
                    let text = t(key);
                    assert_ne!(text.as_ref(), key, "{locale:?} {variant:?} {key}");
                    assert!(!text.is_empty(), "{locale:?} {variant:?} {key}");
                }
            }
        }
        set_locale(Locale::EnUs);
    }

    #[test]
    fn effect_is_silent_is_explicit_for_every_effect_and_search_command() {
        assert!(Effect::None.is_silent());
        assert!(Effect::Apply(Settings::default()).is_silent());
        assert!(Effect::Preview(Settings::default()).is_silent());
        assert!(Effect::Listen.is_silent());
        assert!(Effect::SearchStep(SearchCommand::Cancel).is_silent());
        assert!(!Effect::SearchStep(SearchCommand::More).is_silent());
        assert!(!Effect::SearchStep(SearchCommand::PlayUnproven).is_silent());
        assert!(
            !Effect::Board(BoardInput::Command(crate::action::BoardCommand::Stock)).is_silent()
        );
        assert!(!Effect::Export.is_silent());
        assert!(!Effect::Quit.is_silent());
        assert!(!Effect::Goto(Screen::Board).is_silent());
    }
}
