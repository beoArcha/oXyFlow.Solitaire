//! The console font of the classic Windows console: the contract the application implements and the
//! keys that ask for it. Ctrl+Plus, Ctrl+Minus and Ctrl+0 are the zoom keys of nearly every other
//! terminal, which handles them itself and never sends them on; only a console without a zoom of
//! its own delivers them, and then the game changes the font size. The console calls themselves are
//! made by the application (`oxysol`), never by the TUI.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use super::priority::{PriorityOutcome, VALUE_REFUSED_KEY};
use crate::settings::TerminalKind;

/// What a font key asks of the console.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStep {
    /// A larger font.
    Larger,
    /// A smaller font.
    Smaller,
    /// The font size the game started with.
    Reset,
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
            owns_window: false,
            full_screen_active: false,
        }
    }
}

/// Changes the font of the console window. The application implements it for the classic Windows
/// console; every other terminal uses [`NullConsoleFont`].
pub trait ConsoleFont {
    /// Applies `step`. Returns whether the font changed; a refusal or a limit is not an error.
    fn step(&mut self, step: FontStep) -> bool;

    /// Switches the console to the oXySol card font (`on`) or back to the font it had before. The
    /// face is checked by reading it back; the size never changes and the game never installs the
    /// font.
    fn use_card_font(&mut self, on: bool) -> CardFontState {
        let _ = on;
        CardFontState::Unavailable
    }

    /// Switches the console to the font face `face` (`None`: back to the face it had before). The
    /// card font owns the face while it is in use, then this changes nothing. The face is checked
    /// by reading it back, as for the card font; the game never installs a font.
    fn use_face(&mut self, face: Option<&str>) -> CardFontState {
        let _ = face;
        CardFontState::Unavailable
    }

    /// Sets the font height in pixels (`None`: the size the console had when the game started).
    /// Returns whether the console took it.
    fn use_size(&mut self, height: Option<u16>) -> bool {
        let _ = height;
        false
    }

    /// The size of a character cell in pixels (width, height), or `None` when the console does not
    /// tell it.
    fn cell_size(&self) -> Option<(u16, u16)> {
        None
    }
}

/// A console whose font the game cannot change.
#[derive(Debug, Clone, Copy, Default)]
pub struct NullConsoleFont;

impl ConsoleFont for NullConsoleFont {
    fn step(&mut self, _step: FontStep) -> bool {
        false
    }
}

/// The font step a key press asks for: Ctrl+Plus (also reported as Ctrl+`=`, the same key without
/// Shift), Ctrl+Minus and Ctrl+0. Shift is ignored, as it is for every character key.
pub fn font_step_for_key(key: &KeyEvent) -> Option<FontStep> {
    if key.kind == KeyEventKind::Release
        || key.modifiers - KeyModifiers::SHIFT != KeyModifiers::CONTROL
    {
        return None;
    }
    match key.code {
        KeyCode::Char('+' | '=') => Some(FontStep::Larger),
        KeyCode::Char('-') => Some(FontStep::Smaller),
        KeyCode::Char('0') => Some(FontStep::Reset),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::CONTROL)
    }

    #[test]
    fn ctrl_plus_minus_and_zero_are_the_font_keys() {
        assert_eq!(
            font_step_for_key(&ctrl(KeyCode::Char('+'))),
            Some(FontStep::Larger)
        );
        assert_eq!(
            font_step_for_key(&ctrl(KeyCode::Char('='))),
            Some(FontStep::Larger)
        );
        assert_eq!(
            font_step_for_key(&KeyEvent::new(
                KeyCode::Char('='),
                KeyModifiers::CONTROL | KeyModifiers::SHIFT
            )),
            Some(FontStep::Larger)
        );
        assert_eq!(
            font_step_for_key(&ctrl(KeyCode::Char('-'))),
            Some(FontStep::Smaller)
        );
        assert_eq!(
            font_step_for_key(&ctrl(KeyCode::Char('0'))),
            Some(FontStep::Reset)
        );
    }

    #[test]
    fn the_keys_without_ctrl_and_other_keys_are_not_font_keys() {
        for code in ['+', '=', '-', '0', ']', '[', 'a'] {
            let plain = KeyEvent::new(KeyCode::Char(code), KeyModifiers::NONE);
            assert_eq!(font_step_for_key(&plain), None, "{code}");
        }
        assert_eq!(font_step_for_key(&ctrl(KeyCode::Char('c'))), None);
        assert_eq!(font_step_for_key(&ctrl(KeyCode::Up)), None);
        let alt = KeyEvent::new(
            KeyCode::Char('0'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        );
        assert_eq!(font_step_for_key(&alt), None);
    }

    #[test]
    fn a_key_release_is_not_a_font_key() {
        let release = KeyEvent::new_with_kind(
            KeyCode::Char('0'),
            KeyModifiers::CONTROL,
            KeyEventKind::Release,
        );
        assert_eq!(font_step_for_key(&release), None);
    }

    #[test]
    fn the_null_console_never_changes() {
        let mut console = NullConsoleFont;
        for step in [FontStep::Larger, FontStep::Smaller, FontStep::Reset] {
            assert!(!console.step(step));
        }
    }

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
