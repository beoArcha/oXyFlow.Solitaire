//! The semantic vocabulary between input and application: what the player wants, not which key.
//!
//! Navigation and global commands live in [`Nav`]; screen- and dock-specific commands live in their
//! own enums so every screen and window handler matches exhaustively without dead variants.

mod commands;
mod screen_input;

pub use commands::{
    BoardCommand, DockCommand, GameSelectCommand, MenuCommand, Nav, SettingsCommand, StatsCommand,
    WorkCommand,
};
pub use screen_input::{BoardInput, GameSelectInput, MainMenuInput, SettingsInput, StatsInput};

/// The screen behind the modal layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    MainMenu,
    GameSelect,
    Board,
    Settings,
    Stats,
    Achievements,
}

/// What a button of the search dialog asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchCommand {
    /// Try another batch of seeds.
    More,
    /// Play the best candidate, a deal whose winnability is unknown.
    PlayUnproven,
    /// Stop searching and keep what was on the screen.
    Cancel,
}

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

/// A semantic command binding key used by the key table, footers and help index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Nav(Nav),
    Dock(DockCommand),
    Board(BoardCommand),
    GameSelect(GameSelectCommand),
    Menu(MenuCommand),
    Settings(SettingsCommand),
    Stats(StatsCommand),
    Work(WorkCommand),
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
    MenuCommand => Menu,
    SettingsCommand => Settings,
    StatsCommand => Stats,
    WorkCommand => Work,
);

impl Action {
    /// Every action binding, in the order the help overlay lists them.
    pub const ALL: [Action; 60] = [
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
        Action::Board(BoardCommand::RowUp),
        Action::Board(BoardCommand::RowDown),
        Action::Board(BoardCommand::RowStart),
        Action::Board(BoardCommand::RowEnd),
        Action::Board(BoardCommand::Stock),
        Action::Board(BoardCommand::Redeal),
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
        Action::Board(BoardCommand::BestMove),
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
        Action::Board(BoardCommand::Export),
        Action::GameSelect(GameSelectCommand::Search),
        Action::GameSelect(GameSelectCommand::ToggleFavourite),
        Action::GameSelect(GameSelectCommand::ToggleUndo),
        Action::GameSelect(GameSelectCommand::ToggleWinnable),
        Action::Menu(MenuCommand::AcceptSeason),
        Action::Settings(SettingsCommand::NextTab),
        Action::Settings(SettingsCommand::PrevTab),
        Action::Settings(SettingsCommand::Listen),
        Action::Settings(SettingsCommand::Timbre),
        Action::Settings(SettingsCommand::ResetRow),
        Action::Stats(StatsCommand::CopySeed),
        Action::Stats(StatsCommand::CheckWinnable),
        Action::Stats(StatsCommand::CheckAllWinnable),
        Action::Work(WorkCommand::Stop),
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
            | Action::Menu(_)
            | Action::Settings(_)
            | Action::Stats(_)
            | Action::Work(_) => None,
        }
    }

    /// Localization key of the short name shown in help and in the footer.
    pub const fn label_key(self) -> &'static str {
        match self {
            Action::Nav(nav) => nav.label_key(),
            Action::Dock(dock) => dock.label_key(),
            Action::Board(board) => board.label_key(),
            Action::GameSelect(select) => select.label_key(),
            Action::Menu(menu) => menu.label_key(),
            Action::Settings(settings) => settings.label_key(),
            Action::Stats(stats) => stats.label_key(),
            Action::Work(work) => work.label_key(),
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
