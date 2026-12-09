//! The key table and bindings: mapping keys to actions, help display and footer labels.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::action::{Action, HelpGroup, Scope};
use crate::app::Screen;
use crate::i18n::t;

/// A key together with the modifiers that must be held. Shift is ignored for character keys and
/// for Shift+Tab, which terminals report with or without the Shift flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySpec {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeySpec {
    pub const fn plain(code: KeyCode) -> Self {
        Self {
            code,
            modifiers: KeyModifiers::NONE,
        }
    }

    pub const fn ch(c: char) -> Self {
        Self::plain(KeyCode::Char(c))
    }

    pub const fn ctrl(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            modifiers: KeyModifiers::CONTROL,
        }
    }

    /// Plain-text name of the key for help and footer, for example `Enter`, `Shift+R` or
    /// `Ctrl+Z`. The names of the keys are localized through `help.key.*`.
    pub fn display(&self) -> String {
        let name = match self.code {
            KeyCode::Char(' ') => t("help.key.space").into_owned(),
            KeyCode::Char(c) if c.is_uppercase() => format!("{}+{c}", t("help.key.shift")),
            KeyCode::Char(c) => c.to_string(),
            KeyCode::Enter => t("help.key.enter").into_owned(),
            KeyCode::Esc => t("help.key.esc").into_owned(),
            KeyCode::Up => t("help.key.up").into_owned(),
            KeyCode::Down => t("help.key.down").into_owned(),
            KeyCode::Left => t("help.key.left").into_owned(),
            KeyCode::Right => t("help.key.right").into_owned(),
            KeyCode::Tab => t("help.key.tab").into_owned(),
            KeyCode::BackTab => format!("{}+{}", t("help.key.shift"), t("help.key.tab")),
            KeyCode::PageUp => t("help.key.page_up").into_owned(),
            KeyCode::PageDown => t("help.key.page_down").into_owned(),
            KeyCode::Home => t("help.key.home").into_owned(),
            KeyCode::End => t("help.key.end").into_owned(),
            KeyCode::F(n) => format!("F{n}"),
            other => format!("{other:?}"),
        };
        if self.modifiers.contains(KeyModifiers::CONTROL) {
            format!("{}+{}", t("help.key.ctrl"), name.to_uppercase())
        } else {
            name
        }
    }

    pub(crate) fn matches(&self, key: &KeyEvent) -> bool {
        let modifiers = match key.code {
            KeyCode::Char(_) | KeyCode::BackTab => key.modifiers - KeyModifiers::SHIFT,
            _ => key.modifiers,
        };
        self.code == key.code && self.modifiers == modifiers
    }
}

/// One row of the key table: an action, its keys, where help lists it and where it applies.
#[derive(Debug, Clone, Copy)]
pub struct Binding {
    pub action: Action,
    pub keys: &'static [KeySpec],
    pub group: HelpGroup,
    pub scope: Scope,
}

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

/// The action bound to a key press on `screen`, if any. Key releases never map to an action.
pub fn action_for_key_in(key: &KeyEvent, screen: Screen) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    KEY_TABLE
        .iter()
        .filter(|binding| binding.scope.matches(screen))
        .find(|binding| binding.keys.iter().any(|spec| spec.matches(key)))
        .map(|binding| binding.action)
}

/// The action bound to a key press while a modal holds focus over `screen`. Adds overlay
/// navigation keys (`PageUp`, `PageDown`, `Home`, `End`, `Left`, `Right`) even when the
/// underlying screen does not list them in its own help.
pub fn action_for_overlay_key(key: &KeyEvent, screen: Screen) -> Option<Action> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    action_for_key_in(key, screen).or_else(|| {
        KEY_TABLE
            .iter()
            .filter(|binding| {
                matches!(
                    binding.action,
                    Action::PageUp
                        | Action::PageDown
                        | Action::Home
                        | Action::End
                        | Action::Left
                        | Action::Right
                )
            })
            .find(|binding| binding.keys.iter().any(|spec| spec.matches(key)))
            .map(|binding| binding.action)
    })
}

/// The action bound to a key press on the board, if any. Key releases never map to an action.
pub fn action_for_key(key: &KeyEvent) -> Option<Action> {
    action_for_key_in(key, Screen::Board)
}

/// Whether a key press types a character: a character key without Ctrl. Such a key is text for a
/// text field, so it must not reach the global shortcuts.
pub fn is_text_key(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char(_)) && !key.modifiers.contains(KeyModifiers::CONTROL)
}

/// The binding of an action in the key table.
pub fn binding_for(action: Action) -> Option<&'static Binding> {
    KEY_TABLE.iter().find(|binding| binding.action == action)
}

/// The primary key name of an action, for example `Enter` for [`Action::Select`].
pub fn primary_key(action: Action) -> Option<String> {
    binding_for(action)
        .and_then(|binding| binding.keys.first())
        .map(KeySpec::display)
}

/// The key press that performs `action` through its primary key: what a click on its footer
/// button sends through the same path as the key. An upper-case letter comes with Shift.
pub fn primary_key_event(action: Action) -> Option<KeyEvent> {
    binding_for(action)
        .and_then(|binding| binding.keys.first())
        .map(|spec| {
            let shift = match spec.code {
                KeyCode::Char(c) if c.is_uppercase() => KeyModifiers::SHIFT,
                _ => KeyModifiers::NONE,
            };
            KeyEvent::new(spec.code, spec.modifiers | shift)
        })
}
