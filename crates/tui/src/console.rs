//! What the game knows about its console: the state of the card font, the font facts the screens
//! show and the outcome of asking for a process priority.

use crate::settings::TerminalKind;

/// Localization key for a system or console refusal note shown beside a settings value.
const VALUE_REFUSED_KEY: &str = "settings.value.refused";

/// What came of asking the system for a priority.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PriorityOutcome {
    /// The system took the level, or nothing was asked yet.
    #[default]
    Applied,
    /// Raising the priority needs privileges the game does not have; the priority stays as it was.
    NeedsPrivileges,
    /// The system refused for another reason.
    Failed,
}

impl PriorityOutcome {
    /// Localization key of the note shown beside the value, `None` when all is well.
    pub const fn note_key(self) -> Option<&'static str> {
        match self {
            PriorityOutcome::Applied => None,
            PriorityOutcome::NeedsPrivileges => Some("settings.value.needs_privileges"),
            PriorityOutcome::Failed => Some(VALUE_REFUSED_KEY),
        }
    }
}

/// Whether the console shows the oXySol card font (the option "Use the oXySol font in this
/// console").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CardFontState {
    /// The option is off, or the console font is as the game found it.
    Off,
    /// The console shows the card font.
    Active,
    /// The console does not have the font: it is not installed.
    NotRegistered,
    /// The console would not take the font, or its font could not be read.
    Refused,
    /// The console cannot be switched: it is not the classic Windows console.
    #[default]
    Unavailable,
}

impl CardFontState {
    /// Localization key of the failure note shown next to a font option when it did not take.
    pub const fn note_key(self) -> Option<&'static str> {
        match self {
            Self::NotRegistered => Some("settings.value.not_installed"),
            Self::Refused => Some(VALUE_REFUSED_KEY),
            Self::Off | Self::Active | Self::Unavailable => None,
        }
    }
}

/// What the screens know about the console font: the kind of terminal and the state of the card
/// font option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontFacts {
    pub terminal: TerminalKind,
    pub card_font: CardFontState,
    /// The state of the font face the player chose in Settings (`Off` when none is asked for).
    pub face: CardFontState,
    /// The size of a character cell in pixels, where the console tells it.
    pub cell_px: Option<(u16, u16)>,
    /// Whether the chosen font size was replaced by the largest size that fits this screen.
    pub size_fitted: bool,
    /// What the system answered when the process priority was last asked for; the Settings row of
    /// the priority shows a refusal.
    pub priority: PriorityOutcome,
    /// Whether the game owns its console window (a double-click or `--new-window`).
    pub owns_window: bool,
    /// Whether full screen is currently active in the console.
    pub full_screen_active: bool,
}

impl Default for FontFacts {
    fn default() -> Self {
        Self {
            priority: PriorityOutcome::Applied,
            terminal: TerminalKind::Linux,
            card_font: CardFontState::Unavailable,
            face: CardFontState::Unavailable,
            cell_px: None,
            size_fitted: false,
            owns_window: false,
            full_screen_active: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_font_state_note_keys_match_every_variant() {
        let all = [
            CardFontState::Off,
            CardFontState::Active,
            CardFontState::NotRegistered,
            CardFontState::Refused,
            CardFontState::Unavailable,
        ];
        for state in all {
            let expected = match state {
                CardFontState::NotRegistered => Some("settings.value.not_installed"),
                CardFontState::Refused => Some("settings.value.refused"),
                CardFontState::Off | CardFontState::Active | CardFontState::Unavailable => None,
            };
            assert_eq!(state.note_key(), expected, "{state:?}");
        }
    }
}
