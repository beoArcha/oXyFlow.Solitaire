//! The scroll the five scrollable windows share: the help window's three tabs, the guide window and
//! the docked help. The same key and the same wheel notch move the text by the same amount, and the
//! offset always stays inside the text.

use ratatui::crossterm::event::MouseEvent;

use crate::action::Action;
use crate::mouse;

/// One move of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scroll {
    /// By this many lines; a negative number goes up.
    Lines(i32),
    /// To the first line.
    Start,
    /// To the last line.
    End,
}

/// The scroll a key asks for: PageUp and PageDown by `page` lines, Home and End to an end, Up and
/// Down by one line. `None` for a key that does not scroll.
pub(super) fn key(action: Option<Action>, page: i32) -> Option<Scroll> {
    match action? {
        Action::PageUp => Some(Scroll::Lines(-page)),
        Action::PageDown => Some(Scroll::Lines(page)),
        Action::Home => Some(Scroll::Start),
        Action::End => Some(Scroll::End),
        Action::Up => Some(Scroll::Lines(-1)),
        Action::Down => Some(Scroll::Lines(1)),
        Action::Left
        | Action::Right
        | Action::FocusNext
        | Action::FocusPrevious
        | Action::Select
        | Action::Back
        | Action::Quit
        | Action::ForceQuit
        | Action::Help
        | Action::Rules
        | Action::Dock
        | Action::DockFocus
        | Action::Guide
        | Action::Moves
        | Action::Options
        | Action::Stock
        | Action::QuickMove
        | Action::WasteQuickMove
        | Action::RunMore
        | Action::RunLess
        | Action::ZoomIn
        | Action::ZoomOut
        | Action::ZoomAuto
        | Action::Undo
        | Action::Redo
        | Action::Hint
        | Action::Winnable
        | Action::Finish
        | Action::Restart
        | Action::NewGame
        | Action::Pause
        | Action::Menu
        | Action::CopySeed
        | Action::Search
        | Action::ToggleFavourite
        | Action::ToggleUndo
        | Action::ToggleWinnable
        | Action::NextTab
        | Action::PrevTab
        | Action::Listen
        | Action::CheckWinnable
        | Action::CheckAllWinnable => None,
    }
}

/// The scroll a mouse wheel asks for, `lines` per notch. `None` for any other mouse event.
pub(super) fn wheel(event: &MouseEvent, lines: i32) -> Option<Scroll> {
    match mouse::wheel_action(event)? {
        Action::Up => Some(Scroll::Lines(-lines)),
        Action::Down => Some(Scroll::Lines(lines)),
        Action::Left
        | Action::Right
        | Action::FocusNext
        | Action::FocusPrevious
        | Action::Select
        | Action::Back
        | Action::Quit
        | Action::ForceQuit
        | Action::Help
        | Action::Rules
        | Action::Dock
        | Action::DockFocus
        | Action::Guide
        | Action::Moves
        | Action::Options
        | Action::Stock
        | Action::QuickMove
        | Action::WasteQuickMove
        | Action::RunMore
        | Action::RunLess
        | Action::ZoomIn
        | Action::ZoomOut
        | Action::ZoomAuto
        | Action::Undo
        | Action::Redo
        | Action::Hint
        | Action::Winnable
        | Action::Finish
        | Action::Restart
        | Action::NewGame
        | Action::Pause
        | Action::Menu
        | Action::CopySeed
        | Action::PageUp
        | Action::PageDown
        | Action::Home
        | Action::End
        | Action::Search
        | Action::ToggleFavourite
        | Action::ToggleUndo
        | Action::ToggleWinnable
        | Action::NextTab
        | Action::PrevTab
        | Action::Listen
        | Action::CheckWinnable
        | Action::CheckAllWinnable => None,
    }
}

/// The offset after `scroll`, inside `0..=max`.
pub(super) fn target(current: u16, max: u16, scroll: Scroll) -> u16 {
    match scroll {
        Scroll::Lines(lines) => {
            let target = i32::from(current).saturating_add(lines);
            u16::try_from(target.clamp(0, i32::from(max))).unwrap_or(0)
        }
        Scroll::Start => 0,
        Scroll::End => max,
    }
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::{KeyModifiers, MouseEvent, MouseEventKind};

    use super::*;
    use crate::action::Action;

    fn wheel_event(kind: MouseEventKind) -> MouseEvent {
        MouseEvent {
            kind,
            column: 0,
            row: 0,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn the_keys_move_by_a_page_a_line_or_to_an_end() {
        const PAGE: i32 = 20;
        assert_eq!(key(Some(Action::PageUp), PAGE), Some(Scroll::Lines(-PAGE)));
        assert_eq!(key(Some(Action::PageDown), PAGE), Some(Scroll::Lines(PAGE)));
        assert_eq!(key(Some(Action::Home), PAGE), Some(Scroll::Start));
        assert_eq!(key(Some(Action::End), PAGE), Some(Scroll::End));
        assert_eq!(key(Some(Action::Up), PAGE), Some(Scroll::Lines(-1)));
        assert_eq!(key(Some(Action::Down), PAGE), Some(Scroll::Lines(1)));
        assert_eq!(key(Some(Action::Select), PAGE), None);
        assert_eq!(key(None, PAGE), None);
    }

    #[test]
    fn the_wheel_moves_by_its_lines_and_other_mouse_events_do_not() {
        const LINES: i32 = 3;
        assert_eq!(
            wheel(&wheel_event(MouseEventKind::ScrollDown), LINES),
            Some(Scroll::Lines(LINES))
        );
        assert_eq!(
            wheel(&wheel_event(MouseEventKind::ScrollUp), LINES),
            Some(Scroll::Lines(-LINES))
        );
        assert_eq!(wheel(&wheel_event(MouseEventKind::Moved), LINES), None);
    }

    #[test]
    fn the_offset_stays_inside_the_text() {
        assert_eq!(target(5, 10, Scroll::Lines(3)), 8);
        assert_eq!(target(5, 10, Scroll::Lines(-9)), 0);
        assert_eq!(target(9, 10, Scroll::Lines(4)), 10);
        assert_eq!(target(5, 10, Scroll::Start), 0);
        assert_eq!(target(5, 10, Scroll::End), 10);
    }
}
