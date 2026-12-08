//! The semantic vocabulary between input and application: what the player wants, not which key.

use crate::app::Screen;

/// Where a key binding applies and appears in the Help window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Global,
    Screens(&'static [Screen]),
}

impl Scope {
    /// Whether this binding applies on `screen`.
    pub fn matches(self, screen: Screen) -> bool {
        match self {
            Scope::Global => true,
            Scope::Screens(screens) => screens.contains(&screen),
        }
    }

    /// Whether two scopes share at least one screen.
    pub fn overlaps(self, other: Scope) -> bool {
        match (self, other) {
            (Scope::Global, _) | (_, Scope::Global) => true,
            (Scope::Screens(left), Scope::Screens(right)) => {
                left.iter().any(|screen| right.contains(screen))
            }
        }
    }
}

/// A semantic command. Keys and mouse gestures are both translated into these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    FocusNext,
    FocusPrevious,
    Select,
    Back,
    PageUp,
    PageDown,
    Home,
    End,
    Quit,
    ForceQuit,
    Help,
    Rules,
    Dock,
    DockFocus,
    Guide,
    Moves,
    Options,
    Stock,
    QuickMove,
    WasteQuickMove,
    RunMore,
    RunLess,
    ZoomIn,
    ZoomOut,
    ZoomAuto,
    Undo,
    Redo,
    Hint,
    Winnable,
    Finish,
    Restart,
    NewGame,
    Pause,
    Menu,
    CopySeed,
    Search,
    ToggleFavourite,
    ToggleUndo,
    ToggleWinnable,
    NextTab,
    PrevTab,
    Listen,
    CheckWinnable,
    CheckAllWinnable,
}

impl Action {
    /// Every action, in the order the help overlay lists them.
    pub const ALL: [Action; 48] = [
        Action::Up,
        Action::Down,
        Action::Left,
        Action::Right,
        Action::FocusNext,
        Action::FocusPrevious,
        Action::Select,
        Action::Back,
        Action::PageUp,
        Action::PageDown,
        Action::Home,
        Action::End,
        Action::Stock,
        Action::QuickMove,
        Action::WasteQuickMove,
        Action::RunMore,
        Action::RunLess,
        Action::ZoomIn,
        Action::ZoomOut,
        Action::ZoomAuto,
        Action::Undo,
        Action::Redo,
        Action::Hint,
        Action::Winnable,
        Action::Finish,
        Action::Guide,
        Action::Moves,
        Action::Options,
        Action::Restart,
        Action::NewGame,
        Action::Pause,
        Action::Menu,
        Action::CopySeed,
        Action::Search,
        Action::ToggleFavourite,
        Action::ToggleUndo,
        Action::ToggleWinnable,
        Action::NextTab,
        Action::PrevTab,
        Action::Listen,
        Action::CheckWinnable,
        Action::CheckAllWinnable,
        Action::Quit,
        Action::ForceQuit,
        Action::Help,
        Action::Rules,
        Action::Dock,
        Action::DockFocus,
    ];

    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            Action::Up => "help.action.up",
            Action::Down => "help.action.down",
            Action::Left => "help.action.left",
            Action::Right => "help.action.right",
            Action::FocusNext => "help.action.focus_next",
            Action::FocusPrevious => "help.action.focus_previous",
            Action::Select => "help.action.select",
            Action::Back => "help.action.back",
            Action::PageUp => "help.action.page_up",
            Action::PageDown => "help.action.page_down",
            Action::Home => "help.action.home",
            Action::End => "help.action.end",
            Action::Quit => "help.action.quit",
            Action::ForceQuit => "help.action.force_quit",
            Action::Help => "help.action.help",
            Action::Rules => "help.action.rules",
            Action::Dock => "help.action.dock",
            Action::DockFocus => "help.action.dock_focus",
            Action::Guide => "help.action.guide",
            Action::Moves => "help.action.moves",
            Action::Options => "help.action.options",
            Action::Stock => "help.action.stock",
            Action::QuickMove => "help.action.quick_move",
            Action::WasteQuickMove => "help.action.waste_quick_move",
            Action::RunMore => "help.action.run_more",
            Action::RunLess => "help.action.run_less",
            Action::ZoomIn => "help.action.zoom_in",
            Action::ZoomOut => "help.action.zoom_out",
            Action::ZoomAuto => "help.action.zoom_auto",
            Action::Undo => "help.action.undo",
            Action::Redo => "help.action.redo",
            Action::Hint => "help.action.hint",
            Action::Winnable => "help.action.winnable",
            Action::Finish => "help.action.finish",
            Action::Restart => "help.action.restart",
            Action::NewGame => "help.action.new_game",
            Action::Pause => "help.action.pause",
            Action::Menu => "help.action.menu",
            Action::CopySeed => "help.action.copy_seed",
            Action::Search => "help.action.search",
            Action::ToggleFavourite => "help.action.favorite",
            Action::ToggleUndo => "help.action.toggle_undo",
            Action::ToggleWinnable => "help.action.toggle_winnable",
            Action::NextTab => "help.action.next_tab",
            Action::PrevTab => "help.action.prev_tab",
            Action::Listen => "help.action.listen",
            Action::CheckWinnable => "help.action.check_winnable",
            Action::CheckAllWinnable => "help.action.check_all_winnable",
        }
    }
}

/// Topic under which the help overlay lists an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HelpGroup {
    Navigation,
    Board,
    Display,
    Game,
    GameMenu,
    Settings,
    Stats,
    General,
}

impl HelpGroup {
    /// Groups in display order.
    pub const ALL: [HelpGroup; 8] = [
        HelpGroup::Navigation,
        HelpGroup::Board,
        HelpGroup::Display,
        HelpGroup::Game,
        HelpGroup::GameMenu,
        HelpGroup::Settings,
        HelpGroup::Stats,
        HelpGroup::General,
    ];

    /// Localization key of the group heading.
    pub const fn title_key(self) -> &'static str {
        match self {
            HelpGroup::Navigation => "help.group.navigation",
            HelpGroup::Board => "help.group.board",
            HelpGroup::Display => "help.group.display",
            HelpGroup::Game => "help.group.game",
            HelpGroup::GameMenu => "help.group.game_menu",
            HelpGroup::Settings => "help.group.settings",
            HelpGroup::Stats => "help.group.stats",
            HelpGroup::General => "help.group.general",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const fn action_tag(action: Action) -> usize {
        match action {
            Action::Up => 0,
            Action::Down => 1,
            Action::Left => 2,
            Action::Right => 3,
            Action::FocusNext => 4,
            Action::FocusPrevious => 5,
            Action::Select => 6,
            Action::Back => 7,
            Action::PageUp => 8,
            Action::PageDown => 9,
            Action::Home => 10,
            Action::End => 11,
            Action::Stock => 12,
            Action::QuickMove => 13,
            Action::WasteQuickMove => 14,
            Action::RunMore => 15,
            Action::RunLess => 16,
            Action::ZoomIn => 17,
            Action::ZoomOut => 18,
            Action::ZoomAuto => 19,
            Action::Undo => 20,
            Action::Redo => 21,
            Action::Hint => 22,
            Action::Winnable => 23,
            Action::Finish => 24,
            Action::Guide => 25,
            Action::Moves => 26,
            Action::Options => 27,
            Action::Restart => 28,
            Action::NewGame => 29,
            Action::Pause => 30,
            Action::Menu => 31,
            Action::CopySeed => 32,
            Action::Search => 33,
            Action::ToggleFavourite => 34,
            Action::ToggleUndo => 35,
            Action::ToggleWinnable => 36,
            Action::NextTab => 37,
            Action::PrevTab => 38,
            Action::Listen => 39,
            Action::CheckWinnable => 40,
            Action::CheckAllWinnable => 41,
            Action::Quit => 42,
            Action::ForceQuit => 43,
            Action::Help => 44,
            Action::Rules => 45,
            Action::Dock => 46,
            Action::DockFocus => 47,
        }
    }

    const fn group_tag(group: HelpGroup) -> usize {
        match group {
            HelpGroup::Navigation => 0,
            HelpGroup::Board => 1,
            HelpGroup::Display => 2,
            HelpGroup::Game => 3,
            HelpGroup::GameMenu => 4,
            HelpGroup::Settings => 5,
            HelpGroup::Stats => 6,
            HelpGroup::General => 7,
        }
    }

    #[test]
    fn all_lists_every_action_once() {
        let unique: HashSet<_> = Action::ALL.iter().collect();
        assert_eq!(unique.len(), Action::ALL.len());
        let tags: HashSet<_> = Action::ALL.iter().map(|a| action_tag(*a)).collect();
        assert_eq!(tags.len(), Action::ALL.len());
    }

    #[test]
    fn all_lists_every_help_group_once() {
        let unique: HashSet<_> = HelpGroup::ALL.iter().collect();
        assert_eq!(unique.len(), HelpGroup::ALL.len());
        let tags: HashSet<_> = HelpGroup::ALL.iter().map(|g| group_tag(*g)).collect();
        assert_eq!(tags.len(), HelpGroup::ALL.len());
    }
}
