//! What a screen or a dialog asks of the application, as a value that `App` applies.

use oxysol_core::{GameOptions, Variant};

use crate::action::{BoardInput, Screen, SearchCommand};
use crate::dialog::DialogRequest;
use crate::settings::seasons::SeasonDue;
use crate::settings::{CardSizeSetting, Settings};
use crate::storage::{GameId, GameRecord};

/// A game the statistics screen asks the solver about: its history row and its deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckTarget {
    pub game: GameId,
    pub variant: Variant,
    pub seed: u64,
    pub options: GameOptions,
}

impl CheckTarget {
    pub(crate) fn of(record: &GameRecord) -> Self {
        Self {
            game: record.id,
            variant: record.variant,
            seed: record.seed,
            options: record.options,
        }
    }
}

/// A request from a screen or a dialog to the application.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "an effect is made for one input and moved once to the application; no collection holds effects, so boxing the settings would save nothing"
)]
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
    /// The player agreed to give up the unfinished game: deal as the boxed `Start`, `Replay` or
    /// `SameSeed` asks, without the question.
    GiveUp(Box<Effect>),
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
    /// The answer to the question about a season: `agreed` turns it on or off as asked.
    AnswerSeason {
        due: SeasonDue,
        agreed: bool,
    },
    /// Reset every setting to its first-start default while keeping language, low vision and
    /// non-preference state.
    ResetSettings,
    Open(DialogRequest<Effect>),
    /// Set the card size and save it with the settings (the zoom keys of the board).
    CardSize(CardSizeSetting),
    /// Run a board input as its key would, after a dialog closed (a button of the moves window).
    Board(BoardInput),
    /// Open the "How to play" window on the game being played, or on Klondike.
    HowToPlay,
    /// Play the sample of the focused Sound row, or stop the one that plays.
    Listen,
    /// Copy the game and seed to the clipboard and announce the result.
    CopySeed {
        variant: Variant,
        seed: u64,
    },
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
    CheckWinnable(Vec<CheckTarget>),
    /// Soft-delete the game history and statistics while keeping any saved game.
    ClearHistory,
    Quit,
}

impl Effect {
    /// Whether this effect makes no menu sound of its own: nothing happened, only settings
    /// changed, a sample toggled, or a background search was cancelled.
    pub const fn is_silent(&self) -> bool {
        match self {
            Effect::None
            | Effect::Apply(_)
            | Effect::AnswerSeason { .. }
            | Effect::ResetSettings
            | Effect::Listen => true,
            Effect::SearchStep(command) => match command {
                SearchCommand::Cancel => true,
                SearchCommand::More | SearchCommand::PlayUnproven => false,
            },
            Effect::Goto(_)
            | Effect::Start { .. }
            | Effect::Replay { .. }
            | Effect::GiveUp(_)
            | Effect::Resume
            | Effect::SameSeed
            | Effect::Restart
            | Effect::Open(_)
            | Effect::CardSize(_)
            | Effect::Board(_)
            | Effect::HowToPlay
            | Effect::CopySeed { .. }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_is_silent_is_explicit_for_every_effect_and_search_command() {
        assert!(Effect::None.is_silent());
        assert!(Effect::Apply(Settings::default()).is_silent());
        assert!(Effect::ResetSettings.is_silent());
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
