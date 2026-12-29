//! The console font of the classic Windows console: the contract the application implements and the
//! keys that ask for it. Ctrl+Plus, Ctrl+Minus and Ctrl+0 are the zoom keys of nearly every other
//! terminal, which handles them itself and never sends them on; only a console without a zoom of
//! its own delivers them, and then the game changes the font size. The console calls themselves are
//! made by the application (`oxysol`), never by the TUI.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::console::CardFontState;
use crate::settings::CONSOLE_FONT_SIZES;
use crate::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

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

    /// How many cells (columns, rows) the screen would hold with a font of `height` pixels, or
    /// `None` when the console does not tell it.
    fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> {
        let _ = height;
        None
    }
}

/// The largest offered font size that leaves at least the smallest grid of cells, when `asked`
/// would leave fewer. `cells_for` tells the cells a size would leave, or `None` when unknown;
/// then (and when `asked` fits, or is `0`) `asked` stands. When no offered size fits, the
/// smallest offered size stands.
pub fn fitted_font_size(asked: u16, cells_for: impl Fn(u16) -> Option<(u16, u16)>) -> u16 {
    if asked == 0 {
        return asked;
    }
    let Some(cells) = cells_for(asked) else {
        return asked;
    };
    if cells.0 >= MIN_WIDTH && cells.1 >= MIN_HEIGHT {
        return asked;
    }
    for size in CONSOLE_FONT_SIZES.iter().rev() {
        let offered = u16::from(*size);
        if offered == 0 {
            continue;
        }
        if let Some(cells) = cells_for(offered)
            && cells.0 >= MIN_WIDTH
            && cells.1 >= MIN_HEIGHT
        {
            return offered;
        }
    }
    CONSOLE_FONT_SIZES
        .iter()
        .copied()
        .filter(|size| *size > 0)
        .min()
        .map_or(asked, u16::from)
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

    fn cells_at(largest_at_16: (u16, u16)) -> impl Fn(u16) -> Option<(u16, u16)> {
        move |height| {
            let columns = u32::from(largest_at_16.0) * 16 / u32::from(height);
            let rows = u32::from(largest_at_16.1) * 16 / u32::from(height);
            Some((
                u16::try_from(columns).unwrap_or(u16::MAX),
                u16::try_from(rows).unwrap_or(u16::MAX),
            ))
        }
    }

    #[test]
    fn a_large_screen_keeps_every_offered_size() {
        for size in CONSOLE_FONT_SIZES.iter().copied().filter(|size| *size > 0) {
            assert_eq!(
                fitted_font_size(u16::from(size), cells_at((320, 120))),
                u16::from(size),
                "{size}"
            );
        }
    }

    #[test]
    fn a_small_screen_takes_the_largest_size_that_fits() {
        assert_eq!(fitted_font_size(32, cells_at((120, 36))), 18);
        assert_eq!(fitted_font_size(28, cells_at((120, 36))), 18);
        assert_eq!(fitted_font_size(20, cells_at((120, 36))), 18);
        assert_eq!(fitted_font_size(18, cells_at((120, 36))), 18);
    }

    #[test]
    fn an_unknown_screen_changes_nothing() {
        assert_eq!(fitted_font_size(32, |_| None), 32);
        assert_eq!(fitted_font_size(0, |_| None), 0);
    }

    #[test]
    fn when_nothing_fits_the_smallest_offered_size_stands() {
        assert_eq!(fitted_font_size(32, cells_at((60, 20))), 12);
    }

    #[test]
    fn the_null_console_never_changes() {
        let mut console = NullConsoleFont;
        for step in [FontStep::Larger, FontStep::Smaller, FontStep::Reset] {
            assert!(!console.step(step));
        }
    }
}
