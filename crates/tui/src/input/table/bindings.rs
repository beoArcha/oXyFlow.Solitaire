//! The key table: every binding of the application, in the order of the help overlay.

use ratatui::crossterm::event::KeyCode;

use crate::action::{Action, HelpGroup, Scope};
use crate::app::Screen;

use super::{Binding, KeySpec};

const BOARD: Scope = Scope::Screens(&[Screen::Board]);
const GAME_SELECT: Scope = Scope::Screens(&[Screen::GameSelect]);
const SETTINGS: Scope = Scope::Screens(&[Screen::Settings]);
const STATS: Scope = Scope::Screens(&[Screen::Stats]);
const BOARD_AND_STATS: Scope = Scope::Screens(&[Screen::Board, Screen::Stats]);
const LIST_SCREENS: Scope =
    Scope::Screens(&[Screen::GameSelect, Screen::Stats, Screen::Achievements]);
const DIRECTIONAL: Scope = Scope::Screens(&[
    Screen::MainMenu,
    Screen::GameSelect,
    Screen::Board,
    Screen::Settings,
]);

const fn bind(action: Action, group: HelpGroup, scope: Scope, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action,
        keys,
        group,
        scope,
    }
}

/// Every key binding of the application. Order is the order of the help overlay.
pub const KEY_TABLE: [Binding; 48] = [
    bind(
        Action::Up,
        HelpGroup::Navigation,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Up), KeySpec::ch('k')],
    ),
    bind(
        Action::Down,
        HelpGroup::Navigation,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Down), KeySpec::ch('j')],
    ),
    bind(
        Action::Left,
        HelpGroup::Navigation,
        DIRECTIONAL,
        &[KeySpec::plain(KeyCode::Left)],
    ),
    bind(
        Action::Right,
        HelpGroup::Navigation,
        DIRECTIONAL,
        &[KeySpec::plain(KeyCode::Right)],
    ),
    bind(
        Action::FocusNext,
        HelpGroup::Navigation,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Tab)],
    ),
    bind(
        Action::FocusPrevious,
        HelpGroup::Navigation,
        Scope::Global,
        &[KeySpec::plain(KeyCode::BackTab)],
    ),
    bind(
        Action::Select,
        HelpGroup::Navigation,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Enter), KeySpec::ch(' ')],
    ),
    bind(
        Action::Back,
        HelpGroup::Navigation,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Esc)],
    ),
    bind(
        Action::PageUp,
        HelpGroup::Navigation,
        LIST_SCREENS,
        &[KeySpec::plain(KeyCode::PageUp)],
    ),
    bind(
        Action::PageDown,
        HelpGroup::Navigation,
        LIST_SCREENS,
        &[KeySpec::plain(KeyCode::PageDown)],
    ),
    bind(
        Action::Home,
        HelpGroup::Navigation,
        LIST_SCREENS,
        &[KeySpec::plain(KeyCode::Home)],
    ),
    bind(
        Action::End,
        HelpGroup::Navigation,
        LIST_SCREENS,
        &[KeySpec::plain(KeyCode::End)],
    ),
    bind(Action::Stock, HelpGroup::Board, BOARD, &[KeySpec::ch('s')]),
    bind(
        Action::QuickMove,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('a')],
    ),
    bind(
        Action::WasteQuickMove,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('e')],
    ),
    bind(
        Action::RunMore,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('+')],
    ),
    bind(
        Action::RunLess,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('-')],
    ),
    bind(
        Action::ZoomIn,
        HelpGroup::Display,
        BOARD,
        &[KeySpec::ch(']')],
    ),
    bind(
        Action::ZoomOut,
        HelpGroup::Display,
        BOARD,
        &[KeySpec::ch('[')],
    ),
    bind(
        Action::ZoomAuto,
        HelpGroup::Display,
        BOARD,
        &[KeySpec::ch('0')],
    ),
    bind(
        Action::Undo,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('u'), KeySpec::ctrl('z')],
    ),
    bind(
        Action::Redo,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('r'), KeySpec::ctrl('y')],
    ),
    bind(Action::Hint, HelpGroup::Board, BOARD, &[KeySpec::ch('h')]),
    bind(
        Action::Winnable,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('w')],
    ),
    bind(Action::Finish, HelpGroup::Board, BOARD, &[KeySpec::ch('f')]),
    bind(Action::Guide, HelpGroup::Board, BOARD, &[KeySpec::ch('g')]),
    bind(Action::Moves, HelpGroup::Board, BOARD, &[KeySpec::ch('v')]),
    bind(
        Action::Options,
        HelpGroup::Board,
        BOARD,
        &[KeySpec::ch('o')],
    ),
    bind(Action::Restart, HelpGroup::Game, BOARD, &[KeySpec::ch('R')]),
    bind(Action::NewGame, HelpGroup::Game, BOARD, &[KeySpec::ch('n')]),
    bind(Action::Pause, HelpGroup::Game, BOARD, &[KeySpec::ch('p')]),
    bind(Action::Menu, HelpGroup::Game, BOARD, &[KeySpec::ch('m')]),
    bind(
        Action::CopySeed,
        HelpGroup::Game,
        BOARD_AND_STATS,
        &[KeySpec::ch('c')],
    ),
    bind(
        Action::Search,
        HelpGroup::GameMenu,
        GAME_SELECT,
        &[KeySpec::ch('/')],
    ),
    bind(
        Action::ToggleFavourite,
        HelpGroup::GameMenu,
        GAME_SELECT,
        &[KeySpec::ch('f')],
    ),
    bind(
        Action::ToggleUndo,
        HelpGroup::GameMenu,
        GAME_SELECT,
        &[KeySpec::ch('u')],
    ),
    bind(
        Action::ToggleWinnable,
        HelpGroup::GameMenu,
        GAME_SELECT,
        &[KeySpec::ch('w')],
    ),
    bind(
        Action::NextTab,
        HelpGroup::Settings,
        SETTINGS,
        &[KeySpec::ch(']')],
    ),
    bind(
        Action::PrevTab,
        HelpGroup::Settings,
        SETTINGS,
        &[KeySpec::ch('[')],
    ),
    bind(
        Action::Listen,
        HelpGroup::Settings,
        SETTINGS,
        &[KeySpec::ch('p')],
    ),
    bind(
        Action::CheckWinnable,
        HelpGroup::Stats,
        STATS,
        &[KeySpec::ch('w')],
    ),
    bind(
        Action::CheckAllWinnable,
        HelpGroup::Stats,
        STATS,
        &[KeySpec::ch('W')],
    ),
    bind(
        Action::Quit,
        HelpGroup::General,
        Scope::Global,
        &[KeySpec::ch('q')],
    ),
    bind(
        Action::ForceQuit,
        HelpGroup::General,
        Scope::Global,
        &[KeySpec::ctrl('c')],
    ),
    bind(
        Action::Help,
        HelpGroup::General,
        Scope::Global,
        &[KeySpec::ch('?'), KeySpec::plain(KeyCode::F(1))],
    ),
    bind(
        Action::Rules,
        HelpGroup::General,
        Scope::Global,
        &[KeySpec::ch('i')],
    ),
    bind(
        Action::Dock,
        HelpGroup::General,
        Scope::Global,
        &[KeySpec::ch('d')],
    ),
    bind(
        Action::DockFocus,
        HelpGroup::General,
        Scope::Global,
        &[KeySpec::plain(KeyCode::F(6))],
    ),
];
