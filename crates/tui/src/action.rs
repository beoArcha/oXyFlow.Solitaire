//! The semantic vocabulary between input and application: what the player wants, not which key.
//!
//! Navigation and global commands live in [`Nav`]; screen- and dock-specific commands live in their
//! own enums so every screen and window handler matches exhaustively without dead variants.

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

/// Commands specific to the game board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardCommand {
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
    Guide,
    Moves,
    Options,
    Restart,
    NewGame,
    Pause,
    Menu,
    CopySeed,
}

impl BoardCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            BoardCommand::Stock => "help.action.stock",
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
            BoardCommand::Winnable => "help.action.winnable",
            BoardCommand::Finish => "help.action.finish",
            BoardCommand::Guide => "help.action.guide",
            BoardCommand::Moves => "help.action.moves",
            BoardCommand::Options => "help.action.options",
            BoardCommand::Restart => "help.action.restart",
            BoardCommand::NewGame => "help.action.new_game",
            BoardCommand::Pause => "help.action.pause",
            BoardCommand::Menu => "help.action.menu",
            BoardCommand::CopySeed => "help.action.copy_seed",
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

/// Commands specific to the settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsCommand {
    NextTab,
    PrevTab,
    Listen,
}

impl SettingsCommand {
    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            SettingsCommand::NextTab => "help.action.next_tab",
            SettingsCommand::PrevTab => "help.action.prev_tab",
            SettingsCommand::Listen => "help.action.listen",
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
            StatsCommand::CopySeed => "help.action.copy_seed",
            StatsCommand::CheckWinnable => "help.action.check_winnable",
            StatsCommand::CheckAllWinnable => "help.action.check_all_winnable",
        }
    }
}

/// Input accepted by the board screen: shared navigation or a board command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardInput {
    Nav(Nav),
    Command(BoardCommand),
}

impl BoardInput {
    /// Projects a key-table [`Action`] into board scope.
    pub const fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Nav(nav) => Some(Self::Nav(nav)),
            Action::Board(cmd) => Some(Self::Command(cmd)),
            Action::Dock(_) | Action::GameSelect(_) | Action::Settings(_) | Action::Stats(_) => {
                None
            }
        }
    }
}

/// Input accepted by the game-select screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSelectInput {
    Nav(Nav),
    Command(GameSelectCommand),
}

impl GameSelectInput {
    /// Projects a key-table [`Action`] into game-select scope.
    pub const fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Nav(nav) => Some(Self::Nav(nav)),
            Action::GameSelect(cmd) => Some(Self::Command(cmd)),
            Action::Dock(_) | Action::Board(_) | Action::Settings(_) | Action::Stats(_) => None,
        }
    }
}

/// Input accepted by the settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsInput {
    Nav(Nav),
    Command(SettingsCommand),
}

impl SettingsInput {
    /// Projects a key-table [`Action`] into settings scope.
    pub const fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Nav(nav) => Some(Self::Nav(nav)),
            Action::Settings(cmd) => Some(Self::Command(cmd)),
            Action::Dock(_) | Action::Board(_) | Action::GameSelect(_) | Action::Stats(_) => None,
        }
    }
}

/// Input accepted by the statistics screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatsInput {
    Nav(Nav),
    Command(StatsCommand),
}

impl StatsInput {
    /// Projects a key-table [`Action`] into statistics scope.
    pub const fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Nav(nav) => Some(Self::Nav(nav)),
            Action::Stats(cmd) => Some(Self::Command(cmd)),
            Action::Dock(_) | Action::Board(_) | Action::GameSelect(_) | Action::Settings(_) => {
                None
            }
        }
    }
}

impl From<Nav> for BoardInput {
    fn from(value: Nav) -> Self {
        Self::Nav(value)
    }
}

impl From<BoardCommand> for BoardInput {
    fn from(value: BoardCommand) -> Self {
        Self::Command(value)
    }
}

impl From<Nav> for GameSelectInput {
    fn from(value: Nav) -> Self {
        Self::Nav(value)
    }
}

impl From<GameSelectCommand> for GameSelectInput {
    fn from(value: GameSelectCommand) -> Self {
        Self::Command(value)
    }
}

impl From<Nav> for SettingsInput {
    fn from(value: Nav) -> Self {
        Self::Nav(value)
    }
}

impl From<SettingsCommand> for SettingsInput {
    fn from(value: SettingsCommand) -> Self {
        Self::Command(value)
    }
}

impl From<Nav> for StatsInput {
    fn from(value: Nav) -> Self {
        Self::Nav(value)
    }
}

impl From<StatsCommand> for StatsInput {
    fn from(value: StatsCommand) -> Self {
        Self::Command(value)
    }
}

/// Input accepted by the main menu (items/seed use `Nav`; embedded game select adds `GameSelect`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MainMenuInput {
    Nav(Nav),
    GameSelect(GameSelectCommand),
}

impl MainMenuInput {
    /// Projects a key-table [`Action`] into main-menu scope.
    pub const fn from_action(action: Action) -> Option<Self> {
        match action {
            Action::Nav(nav) => Some(Self::Nav(nav)),
            Action::GameSelect(cmd) => Some(Self::GameSelect(cmd)),
            Action::Dock(_) | Action::Board(_) | Action::Settings(_) | Action::Stats(_) => None,
        }
    }

    /// Converts this main-menu input into the embedded game selector's input type.
    pub const fn into_game_select(self) -> GameSelectInput {
        match self {
            MainMenuInput::Nav(nav) => GameSelectInput::Nav(nav),
            MainMenuInput::GameSelect(cmd) => GameSelectInput::Command(cmd),
        }
    }
}

/// A semantic command binding key used by the key table, footers and help index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Nav(Nav),
    Dock(DockCommand),
    Board(BoardCommand),
    GameSelect(GameSelectCommand),
    Settings(SettingsCommand),
    Stats(StatsCommand),
}

macro_rules! impl_into_action {
    ($($ty:ty => $arm:ident),* $(,)?) => {
        $(
            impl From<$ty> for Action {
                fn from(value: $ty) -> Self {
                    Action::$arm(value)
                }
            }
        )*
    };
}

impl_into_action!(
    Nav => Nav,
    DockCommand => Dock,
    BoardCommand => Board,
    GameSelectCommand => GameSelect,
    SettingsCommand => Settings,
    StatsCommand => Stats,
);

impl From<BoardInput> for Action {
    fn from(value: BoardInput) -> Self {
        match value {
            BoardInput::Nav(nav) => Action::Nav(nav),
            BoardInput::Command(cmd) => Action::Board(cmd),
        }
    }
}

impl From<GameSelectInput> for Action {
    fn from(value: GameSelectInput) -> Self {
        match value {
            GameSelectInput::Nav(nav) => Action::Nav(nav),
            GameSelectInput::Command(cmd) => Action::GameSelect(cmd),
        }
    }
}

impl From<SettingsInput> for Action {
    fn from(value: SettingsInput) -> Self {
        match value {
            SettingsInput::Nav(nav) => Action::Nav(nav),
            SettingsInput::Command(cmd) => Action::Settings(cmd),
        }
    }
}

impl From<StatsInput> for Action {
    fn from(value: StatsInput) -> Self {
        match value {
            StatsInput::Nav(nav) => Action::Nav(nav),
            StatsInput::Command(cmd) => Action::Stats(cmd),
        }
    }
}

impl From<MainMenuInput> for Action {
    fn from(value: MainMenuInput) -> Self {
        match value {
            MainMenuInput::Nav(nav) => Action::Nav(nav),
            MainMenuInput::GameSelect(cmd) => Action::GameSelect(cmd),
        }
    }
}

impl Action {
    /// Every action binding, in the order the help overlay lists them.
    pub const ALL: [Action; 49] = [
        Action::Nav(Nav::Up),
        Action::Nav(Nav::Down),
        Action::Nav(Nav::Left),
        Action::Nav(Nav::Right),
        Action::Nav(Nav::FocusNext),
        Action::Nav(Nav::FocusPrevious),
        Action::Nav(Nav::Select),
        Action::Nav(Nav::Back),
        Action::Nav(Nav::PageUp),
        Action::Nav(Nav::PageDown),
        Action::Nav(Nav::Home),
        Action::Nav(Nav::End),
        Action::Board(BoardCommand::Stock),
        Action::Board(BoardCommand::QuickMove),
        Action::Board(BoardCommand::WasteQuickMove),
        Action::Board(BoardCommand::RunMore),
        Action::Board(BoardCommand::RunLess),
        Action::Board(BoardCommand::ZoomIn),
        Action::Board(BoardCommand::ZoomOut),
        Action::Board(BoardCommand::ZoomAuto),
        Action::Board(BoardCommand::Undo),
        Action::Board(BoardCommand::Redo),
        Action::Board(BoardCommand::Hint),
        Action::Board(BoardCommand::Winnable),
        Action::Board(BoardCommand::Finish),
        Action::Board(BoardCommand::Guide),
        Action::Board(BoardCommand::Moves),
        Action::Board(BoardCommand::Options),
        Action::Board(BoardCommand::Restart),
        Action::Board(BoardCommand::NewGame),
        Action::Board(BoardCommand::Pause),
        Action::Board(BoardCommand::Menu),
        Action::Board(BoardCommand::CopySeed),
        Action::GameSelect(GameSelectCommand::Search),
        Action::GameSelect(GameSelectCommand::ToggleFavourite),
        Action::GameSelect(GameSelectCommand::ToggleUndo),
        Action::GameSelect(GameSelectCommand::ToggleWinnable),
        Action::Settings(SettingsCommand::NextTab),
        Action::Settings(SettingsCommand::PrevTab),
        Action::Settings(SettingsCommand::Listen),
        Action::Stats(StatsCommand::CopySeed),
        Action::Stats(StatsCommand::CheckWinnable),
        Action::Stats(StatsCommand::CheckAllWinnable),
        Action::Nav(Nav::Quit),
        Action::Nav(Nav::ForceQuit),
        Action::Nav(Nav::Help),
        Action::Nav(Nav::Rules),
        Action::Dock(DockCommand::Toggle),
        Action::Dock(DockCommand::Focus),
    ];

    /// Extracts the shared navigation command if this action is one.
    pub const fn nav(self) -> Option<Nav> {
        match self {
            Action::Nav(nav) => Some(nav),
            Action::Dock(_)
            | Action::Board(_)
            | Action::GameSelect(_)
            | Action::Settings(_)
            | Action::Stats(_) => None,
        }
    }

    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            Action::Nav(nav) => nav.label_key(),
            Action::Dock(dock) => dock.label_key(),
            Action::Board(board) => board.label_key(),
            Action::GameSelect(select) => select.label_key(),
            Action::Settings(settings) => settings.label_key(),
            Action::Stats(stats) => stats.label_key(),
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
