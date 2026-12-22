use oxysol_core::Variant;
use ratatui::layout::Rect;
use serde::Serialize;

use super::super::Modal;
use crate::screens::game_select::DevGameSelect;
use crate::settings::DockSide;

pub(crate) struct DevMainMenu {
    pub mode: &'static str,
    pub focus_target: &'static str,
    pub focus_index: Option<usize>,
    pub label_key: Option<&'static str>,
    pub tooltip_visible: bool,
    pub notice_key: Option<&'static str>,
    pub error_key: Option<&'static str>,
    pub game_select: Option<DevGameSelect>,
}

impl DevMainMenu {
    pub(crate) fn items(
        (picker_open, selector_focus, banner_yes): (bool, bool, Option<bool>),
        index: usize,
        label_key: Option<&'static str>,
        tooltip_visible: bool,
    ) -> Self {
        let (mode, focus_target, focus_index, key) = if picker_open {
            ("language_picker", "language_selector_list", None, None)
        } else if selector_focus {
            (MENU_ITEMS_MODE, "language_selector", None, None)
        } else if let Some(yes) = banner_yes {
            let target = if yes { "banner_yes" } else { "banner_not_now" };
            (MENU_ITEMS_MODE, target, None, None)
        } else {
            (MENU_ITEMS_MODE, MENU_ITEM_TARGET, Some(index), label_key)
        };
        Self {
            mode,
            focus_target,
            focus_index,
            label_key: key,
            tooltip_visible,
            notice_key: None,
            error_key: None,
            game_select: None,
        }
    }

    pub(crate) fn game(mode: &'static str, state: DevGameSelect) -> Self {
        Self {
            mode,
            focus_target: state.focus_target,
            focus_index: state.focus_index,
            label_key: None,
            tooltip_visible: false,
            notice_key: None,
            error_key: None,
            game_select: Some(state),
        }
    }

    pub(crate) fn seed(
        (mode, focus_target, focus_index, notice_key, error_key): (
            &'static str,
            &'static str,
            Option<usize>,
            Option<&'static str>,
            Option<&'static str>,
        ),
    ) -> Self {
        Self {
            mode,
            focus_target,
            focus_index,
            label_key: None,
            tooltip_visible: false,
            notice_key,
            error_key,
            game_select: None,
        }
    }
}

/// Serializable mirror of [`Screen`](crate::action::Screen).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenKind {
    MainMenu,
    GameSelect,
    Board,
    Settings,
    Stats,
    Achievements,
}

/// Which modal dialog is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayKind {
    Help,
    HowToPlay,
    CommandLine,
    Guide,
    Moves,
    Quick,
    Player,
    Pause,
    Confirm,
    GraphicsCheck,
    Alert,
    Search,
    Win,
    NoMoves,
    NoWin,
}

impl OverlayKind {
    pub(super) fn of(modal: &Modal) -> Self {
        match modal {
            Modal::Help(help) => match help.tab {
                crate::widgets::overlay::HelpTab::Keys => Self::Help,
                crate::widgets::overlay::HelpTab::Rules => Self::HowToPlay,
                crate::widgets::overlay::HelpTab::CommandLine => Self::CommandLine,
            },
            Modal::Guide(_) => Self::Guide,
            Modal::Moves(_) => Self::Moves,
            Modal::Quick(_) => Self::Quick,
            Modal::Player(_) => Self::Player,
            Modal::Win(_) => Self::Win,
            Modal::Text(dialog) => match dialog {
                crate::widgets::overlay::TextDialog::Pause { .. } => Self::Pause,
                crate::widgets::overlay::TextDialog::Confirm { .. } => Self::Confirm,
                crate::widgets::overlay::TextDialog::GraphicsCheck(_) => Self::GraphicsCheck,
                crate::widgets::overlay::TextDialog::Alert { .. } => Self::Alert,
                crate::widgets::overlay::TextDialog::Search(_) => Self::Search,
                crate::widgets::overlay::TextDialog::NoMoves { .. } => Self::NoMoves,
                crate::widgets::overlay::TextDialog::NoWin { .. } => Self::NoWin,
            },
        }
    }
}

/// Rectangle in terminal cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RectSnapshot {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl From<Rect> for RectSnapshot {
    fn from(r: Rect) -> Self {
        Self {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        }
    }
}

/// Cell coordinate on the terminal grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellPos {
    pub x: u16,
    pub y: u16,
}

/// Docked help window placement and focus state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DockSnapshot {
    pub side: DockSide,
    pub docked: bool,
    pub focused: bool,
}

/// Which element currently holds keyboard focus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FocusSnapshot {
    pub area: String,
    pub target: String,
    pub index: Option<usize>,
    pub label: Option<String>,
}

/// The `focus.area` of the main menu.
pub(crate) const MENU_AREA: &str = "main_menu";
/// The `focus.area` of the settings screen.
pub(crate) const SETTINGS_AREA: &str = "settings";
/// The `focus.target` of the main menu's item list, where its entries are chosen.
pub(crate) const MENU_ITEM_TARGET: &str = "menu_item";
/// The snapshot `mode` while the main menu shows its top-level item list.
pub(super) const MENU_ITEMS_MODE: &str = "items";

/// Active board game counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GameStats {
    pub variant: Variant,
    pub seed: u64,
    pub moves: usize,
    pub elapsed_ms: u64,
    pub undo_allowed: bool,
    pub restarts: u32,
    pub won: bool,
}

/// Summary of one board action from the board's move list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LegalAction {
    pub action: String,
    pub label: String,
    pub key: String,
    pub active: bool,
    pub reason: Option<String>,
}

/// One entry a screen offers by name: a menu entry or a settings tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScreenAction {
    /// The stable id, in the vocabulary of the board's action names; it is what a script names.
    pub id: String,
    pub label: String,
    /// Whether the screen offers the entry now; a menu entry is unavailable while it waits for a
    /// saved game.
    pub available: bool,
}

/// Complete read-only snapshot of the application's UI state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UiSnapshot {
    pub screen: ScreenKind,
    pub mode: Option<String>,
    pub active_overlay: Option<OverlayKind>,
    pub overlay_rect: Option<RectSnapshot>,
    pub dock_mode: Option<DockSnapshot>,
    pub focus: Option<FocusSnapshot>,
    pub hover: Option<CellPos>,
    pub tooltip_visible: bool,
    pub status_line: Option<String>,
    pub last_error: Option<String>,
    pub game_stats: Option<GameStats>,
    pub legal_actions: Option<Vec<LegalAction>>,
    pub actions: Option<Vec<ScreenAction>>,
}
