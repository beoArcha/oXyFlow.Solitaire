//! The input type of each screen: shared navigation or that screen's own commands.

use super::{Action, BoardCommand, GameSelectCommand, Nav, SettingsCommand, StatsCommand};

macro_rules! screen_input {
    ($doc:literal, $name:ident, $cmd:ty, $action_arm:ident, $variant:ident, [$($other:ident),+]) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            Nav(Nav),
            $variant($cmd),
        }

        impl $name {
            /// Projects a key-table [`Action`] into this screen's scope.
            pub const fn from_action(action: Action) -> Option<Self> {
                match action {
                    Action::Nav(nav) => Some(Self::Nav(nav)),
                    Action::$action_arm(cmd) => Some(Self::$variant(cmd)),
                    $(Action::$other(_))|+ => None,
                }
            }
        }

        impl From<Nav> for $name {
            fn from(value: Nav) -> Self {
                Self::Nav(value)
            }
        }

        impl From<$cmd> for $name {
            fn from(value: $cmd) -> Self {
                Self::$variant(value)
            }
        }

        impl From<$name> for Action {
            fn from(value: $name) -> Self {
                match value {
                    $name::Nav(nav) => Action::Nav(nav),
                    $name::$variant(cmd) => Action::$action_arm(cmd),
                }
            }
        }
    };
}

screen_input!(
    "Input accepted by the board screen: shared navigation or a board command.",
    BoardInput,
    BoardCommand,
    Board,
    Command,
    [Dock, GameSelect, Settings, Stats, Menu, Work]
);
screen_input!(
    "Input accepted by the game-select screen.",
    GameSelectInput,
    GameSelectCommand,
    GameSelect,
    Command,
    [Dock, Board, Settings, Stats, Menu, Work]
);
screen_input!(
    "Input accepted by the settings screen.",
    SettingsInput,
    SettingsCommand,
    Settings,
    Command,
    [Dock, Board, GameSelect, Stats, Menu, Work]
);
screen_input!(
    "Input accepted by the statistics screen.",
    StatsInput,
    StatsCommand,
    Stats,
    Command,
    [Dock, Board, GameSelect, Settings, Menu, Work]
);
screen_input!(
    "Input accepted by the main menu (items/seed use `Nav`; embedded game select adds `GameSelect`).",
    MainMenuInput,
    GameSelectCommand,
    GameSelect,
    GameSelect,
    [Dock, Board, Settings, Stats, Menu, Work]
);

impl MainMenuInput {
    /// Converts this main-menu input into the embedded game selector's input type.
    pub const fn into_game_select(self) -> GameSelectInput {
        match self {
            MainMenuInput::Nav(nav) => GameSelectInput::Nav(nav),
            MainMenuInput::GameSelect(cmd) => GameSelectInput::Command(cmd),
        }
    }
}
