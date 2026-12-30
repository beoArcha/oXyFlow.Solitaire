//! The key table: every binding of the application, in the order of the help overlay.

use ratatui::crossterm::event::KeyCode;

use crate::action::{
    Action, BoardCommand, DockCommand, GameSelectCommand, HelpGroup, MenuCommand, Nav, Scope,
    Screen, SettingsCommand, StatsCommand, WorkCommand,
};

use super::{Binding, KeySpec};

const BOARD: Scope = Scope::Screens(&[Screen::Board]);
const MAIN_MENU: Scope = Scope::Screens(&[Screen::MainMenu]);
const GAME_SELECT: Scope = Scope::Screens(&[Screen::GameSelect]);
const SETTINGS: Scope = Scope::Screens(&[Screen::Settings]);
const STATS: Scope = Scope::Screens(&[Screen::Stats]);
const WORK: Scope = Scope::Screens(&[Screen::Board, Screen::Stats]);
const LIST_SCREENS: Scope = Scope::Screens(&[
    Screen::GameSelect,
    Screen::Settings,
    Screen::Stats,
    Screen::Achievements,
]);
const DIRECTIONAL: Scope = Scope::Screens(&[
    Screen::MainMenu,
    Screen::GameSelect,
    Screen::Board,
    Screen::Settings,
    Screen::Stats,
]);

const fn nav(action: Nav, scope: Scope, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action: Action::Nav(action),
        keys,
        group: HelpGroup::Navigation,
        scope,
    }
}

const fn board(action: BoardCommand, group: HelpGroup, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action: Action::Board(action),
        keys,
        group,
        scope: BOARD,
    }
}

const fn game_select(action: GameSelectCommand, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action: Action::GameSelect(action),
        keys,
        group: HelpGroup::GameMenu,
        scope: GAME_SELECT,
    }
}

const fn settings(action: SettingsCommand, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action: Action::Settings(action),
        keys,
        group: HelpGroup::Settings,
        scope: SETTINGS,
    }
}

const fn stats(action: StatsCommand, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action: Action::Stats(action),
        keys,
        group: HelpGroup::Stats,
        scope: STATS,
    }
}

const fn work(action: WorkCommand, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action: Action::Work(action),
        keys,
        group: HelpGroup::General,
        scope: WORK,
    }
}

const fn general(action: Action, keys: &'static [KeySpec]) -> Binding {
    Binding {
        action,
        keys,
        group: HelpGroup::General,
        scope: Scope::Global,
    }
}

/// Every key binding of the application. Order is the order of the help overlay.
pub const KEY_TABLE: [Binding; 60] = [
    nav(
        Nav::Up,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Up), KeySpec::ch('k')],
    ),
    nav(
        Nav::Down,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Down), KeySpec::ch('j')],
    ),
    nav(Nav::Left, DIRECTIONAL, &[KeySpec::plain(KeyCode::Left)]),
    nav(Nav::Right, DIRECTIONAL, &[KeySpec::plain(KeyCode::Right)]),
    nav(
        Nav::FocusNext,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Tab)],
    ),
    nav(
        Nav::FocusPrevious,
        Scope::Global,
        &[KeySpec::plain(KeyCode::BackTab)],
    ),
    nav(
        Nav::Select,
        Scope::Global,
        &[KeySpec::plain(KeyCode::Enter), KeySpec::ch(' ')],
    ),
    nav(Nav::Back, Scope::Global, &[KeySpec::plain(KeyCode::Esc)]),
    nav(
        Nav::PageUp,
        LIST_SCREENS,
        &[KeySpec::plain(KeyCode::PageUp)],
    ),
    nav(
        Nav::PageDown,
        LIST_SCREENS,
        &[KeySpec::plain(KeyCode::PageDown)],
    ),
    nav(Nav::Home, LIST_SCREENS, &[KeySpec::plain(KeyCode::Home)]),
    nav(Nav::End, LIST_SCREENS, &[KeySpec::plain(KeyCode::End)]),
    board(
        BoardCommand::RowUp,
        HelpGroup::Navigation,
        &[KeySpec::shift(KeyCode::Up), KeySpec::plain(KeyCode::PageUp)],
    ),
    board(
        BoardCommand::RowDown,
        HelpGroup::Navigation,
        &[
            KeySpec::shift(KeyCode::Down),
            KeySpec::plain(KeyCode::PageDown),
        ],
    ),
    board(
        BoardCommand::RowStart,
        HelpGroup::Navigation,
        &[KeySpec::plain(KeyCode::Home)],
    ),
    board(
        BoardCommand::RowEnd,
        HelpGroup::Navigation,
        &[KeySpec::plain(KeyCode::End)],
    ),
    board(BoardCommand::Stock, HelpGroup::Board, &[KeySpec::ch('s')]),
    board(BoardCommand::Redeal, HelpGroup::Board, &[KeySpec::ch('D')]),
    board(
        BoardCommand::QuickMove,
        HelpGroup::Board,
        &[KeySpec::ch('a')],
    ),
    board(
        BoardCommand::WasteQuickMove,
        HelpGroup::Board,
        &[KeySpec::ch('e')],
    ),
    board(BoardCommand::RunMore, HelpGroup::Board, &[KeySpec::ch('+')]),
    board(BoardCommand::RunLess, HelpGroup::Board, &[KeySpec::ch('-')]),
    board(
        BoardCommand::ZoomIn,
        HelpGroup::Display,
        &[KeySpec::ch(']')],
    ),
    board(
        BoardCommand::ZoomOut,
        HelpGroup::Display,
        &[KeySpec::ch('[')],
    ),
    board(
        BoardCommand::ZoomAuto,
        HelpGroup::Display,
        &[KeySpec::ch('0')],
    ),
    board(
        BoardCommand::Undo,
        HelpGroup::Board,
        &[KeySpec::ch('u'), KeySpec::ctrl('z')],
    ),
    board(
        BoardCommand::Redo,
        HelpGroup::Board,
        &[KeySpec::ch('r'), KeySpec::ctrl('y')],
    ),
    board(BoardCommand::Hint, HelpGroup::Board, &[KeySpec::ch('h')]),
    board(
        BoardCommand::BestMove,
        HelpGroup::Board,
        &[KeySpec::ch('b')],
    ),
    board(
        BoardCommand::Winnable,
        HelpGroup::Board,
        &[KeySpec::ch('w')],
    ),
    board(BoardCommand::Finish, HelpGroup::Board, &[KeySpec::ch('f')]),
    board(BoardCommand::Guide, HelpGroup::Board, &[KeySpec::ch('g')]),
    board(BoardCommand::Moves, HelpGroup::Board, &[KeySpec::ch('v')]),
    board(BoardCommand::Options, HelpGroup::Board, &[KeySpec::ch('o')]),
    board(BoardCommand::Restart, HelpGroup::Game, &[KeySpec::ch('R')]),
    board(BoardCommand::NewGame, HelpGroup::Game, &[KeySpec::ch('n')]),
    board(BoardCommand::Pause, HelpGroup::Game, &[KeySpec::ch('p')]),
    board(BoardCommand::Menu, HelpGroup::Game, &[KeySpec::ch('m')]),
    board(BoardCommand::CopySeed, HelpGroup::Game, &[KeySpec::ch('c')]),
    board(BoardCommand::Export, HelpGroup::Game, &[KeySpec::ch('x')]),
    game_select(GameSelectCommand::Search, &[KeySpec::ch('/')]),
    game_select(
        GameSelectCommand::ToggleFavourite,
        &[KeySpec::ch('f'), KeySpec::ctrl('f')],
    ),
    game_select(GameSelectCommand::ToggleUndo, &[KeySpec::ch('u')]),
    game_select(GameSelectCommand::ToggleWinnable, &[KeySpec::ch('w')]),
    Binding {
        action: Action::Menu(MenuCommand::AcceptSeason),
        keys: &[KeySpec::ch('y')],
        group: HelpGroup::General,
        scope: MAIN_MENU,
    },
    settings(SettingsCommand::NextTab, &[KeySpec::ch(']')]),
    settings(SettingsCommand::PrevTab, &[KeySpec::ch('[')]),
    settings(SettingsCommand::Listen, &[KeySpec::ch('p')]),
    settings(SettingsCommand::Timbre, &[KeySpec::ch('t')]),
    settings(
        SettingsCommand::ResetRow,
        &[KeySpec::plain(KeyCode::Backspace)],
    ),
    stats(StatsCommand::CopySeed, &[KeySpec::ch('c')]),
    stats(StatsCommand::CheckWinnable, &[KeySpec::ch('w')]),
    stats(StatsCommand::CheckAllWinnable, &[KeySpec::ch('W')]),
    work(WorkCommand::Stop, &[KeySpec::ch('t')]),
    general(Action::Nav(Nav::Quit), &[KeySpec::ch('q')]),
    general(Action::Nav(Nav::ForceQuit), &[KeySpec::ctrl('c')]),
    general(
        Action::Nav(Nav::Help),
        &[KeySpec::ch('?'), KeySpec::plain(KeyCode::F(1))],
    ),
    general(Action::Nav(Nav::Rules), &[KeySpec::ch('i')]),
    general(Action::Dock(DockCommand::Toggle), &[KeySpec::ch('d')]),
    general(
        Action::Dock(DockCommand::Focus),
        &[KeySpec::plain(KeyCode::F(6))],
    ),
];
