//! Shared navigation and the command enums of each screen and of the dock.

/// Shared navigation, scrolling, focus and global commands used across screens and windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Nav {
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
}

impl Nav {
    /// Every navigation command, in help order.
    pub const ALL: [Nav; 16] = [
        Nav::Up,
        Nav::Down,
        Nav::Left,
        Nav::Right,
        Nav::FocusNext,
        Nav::FocusPrevious,
        Nav::Select,
        Nav::Back,
        Nav::PageUp,
        Nav::PageDown,
        Nav::Home,
        Nav::End,
        Nav::Quit,
        Nav::ForceQuit,
        Nav::Help,
        Nav::Rules,
    ];

    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            Nav::Up => "help.action.up",
            Nav::Down => "help.action.down",
            Nav::Left => "help.action.left",
            Nav::Right => "help.action.right",
            Nav::FocusNext => "help.action.focus_next",
            Nav::FocusPrevious => "help.action.focus_previous",
            Nav::Select => "help.action.select",
            Nav::Back => "help.action.back",
            Nav::PageUp => "help.action.page_up",
            Nav::PageDown => "help.action.page_down",
            Nav::Home => "help.action.home",
            Nav::End => "help.action.end",
            Nav::Quit => "help.action.quit",
            Nav::ForceQuit => "help.action.force_quit",
            Nav::Help => "help.action.help",
            Nav::Rules => "help.action.rules",
        }
    }
}

/// Commands that dock/undock or focus the side dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DockCommand {
    Toggle,
    Focus,
}

impl DockCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            DockCommand::Toggle => "help.action.dock",
            DockCommand::Focus => "help.action.dock_focus",
        }
    }
}

const COPY_SEED_KEY: &str = "help.action.copy_seed";

/// Commands specific to the game board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardCommand {
    RowUp,
    RowDown,
    RowStart,
    RowEnd,
    Stock,
    Redeal,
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
    BestMove,
    Winnable,
    Finish,
    Guide,
    Moves,
    Options,
    Restart,
    NewGame,
    Pause,
    Menu,
    CopySeed,
    Export,
}

impl BoardCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            BoardCommand::RowUp => "help.action.row_up",
            BoardCommand::RowDown => "help.action.row_down",
            BoardCommand::RowStart => "help.action.row_start",
            BoardCommand::RowEnd => "help.action.row_end",
            BoardCommand::Stock => "help.action.stock",
            BoardCommand::Redeal => "help.action.redeal",
            BoardCommand::QuickMove => "help.action.quick_move",
            BoardCommand::WasteQuickMove => "help.action.waste_quick_move",
            BoardCommand::RunMore => "help.action.run_more",
            BoardCommand::RunLess => "help.action.run_less",
            BoardCommand::ZoomIn => "help.action.zoom_in",
            BoardCommand::ZoomOut => "help.action.zoom_out",
            BoardCommand::ZoomAuto => "help.action.zoom_auto",
            BoardCommand::Undo => "help.action.undo",
            BoardCommand::Redo => "help.action.redo",
            BoardCommand::Hint => "help.action.hint",
            BoardCommand::BestMove => "help.action.best_move",
            BoardCommand::Winnable => "help.action.winnable",
            BoardCommand::Finish => "help.action.finish",
            BoardCommand::Guide => "help.action.guide",
            BoardCommand::Moves => "help.action.moves",
            BoardCommand::Options => "help.action.options",
            BoardCommand::Restart => "help.action.restart",
            BoardCommand::NewGame => "help.action.new_game",
            BoardCommand::Pause => "help.action.pause",
            BoardCommand::Menu => "help.action.menu",
            BoardCommand::CopySeed => COPY_SEED_KEY,
            BoardCommand::Export => "help.action.export",
        }
    }
}

/// Commands specific to the game selector (and main-menu embedded game list).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSelectCommand {
    Search,
    ToggleFavourite,
    ToggleUndo,
    ToggleWinnable,
}

impl GameSelectCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            GameSelectCommand::Search => "help.action.search",
            GameSelectCommand::ToggleFavourite => "help.action.favorite",
            GameSelectCommand::ToggleUndo => "help.action.toggle_undo",
            GameSelectCommand::ToggleWinnable => "help.action.toggle_winnable",
        }
    }
}

/// Commands specific to the item page of the main menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuCommand {
    /// Agree to the question about a season that the menu asks now.
    AcceptSeason,
}

impl MenuCommand {
    /// Localization key of the short name shown in help.
    pub const fn label_key(self) -> &'static str {
        match self {
            MenuCommand::AcceptSeason => "help.action.accept_season",
        }
    }
}

/// Commands specific to the settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsCommand {
    NextTab,
    PrevTab,
    Listen,
    Timbre,
    ResetRow,
}

impl SettingsCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            SettingsCommand::NextTab => "help.action.next_tab",
            SettingsCommand::PrevTab => "help.action.prev_tab",
            SettingsCommand::Listen => "help.action.listen",
            SettingsCommand::Timbre => "help.action.timbre",
            SettingsCommand::ResetRow => "help.action.reset_row",
        }
    }
}

/// Commands specific to the statistics screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatsCommand {
    CopySeed,
    CheckWinnable,
    CheckAllWinnable,
}

impl StatsCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            StatsCommand::CopySeed => COPY_SEED_KEY,
            StatsCommand::CheckWinnable => "help.action.check_winnable",
            StatsCommand::CheckAllWinnable => "help.action.check_all_winnable",
        }
    }
}

/// Commands shared by the board and statistics screens where the solver works.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkCommand {
    Stop,
}

impl WorkCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            WorkCommand::Stop => "help.action.stop_solver",
        }
    }
}
