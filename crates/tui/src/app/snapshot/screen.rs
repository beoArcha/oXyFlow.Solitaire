use oxysol_core::PileRef;

use super::super::screen::Active;
use super::super::{App, Modal};
use super::types::{FocusSnapshot, MENU_AREA, SETTINGS_AREA, ScreenAction};
use crate::action::Action;
use crate::i18n::t;
use crate::screens::game_select::DevGameSelect;
use crate::screens::main_menu::{MENU_ITEMS_MODE, MenuItem};
use crate::screens::settings::tabs::Tab;
use crate::screens::variant_label_key;
use crate::widgets::overlay;

/// Snapshot mode while the game-select list filters by typed text.
const SEARCHING_MODE: &str = "searching";

pub(super) struct ScreenData {
    pub mode: Option<String>,
    pub focus: Option<FocusSnapshot>,
    pub tooltip_visible: bool,
    pub status_line: Option<String>,
    pub last_error: Option<String>,
    pub actions: Option<Vec<ScreenAction>>,
}

impl App {
    pub(super) fn screen_snapshot(&self) -> ScreenData {
        match self.active() {
            Active::MainMenu(menu) => self.main_menu_snapshot(menu),
            Active::GameSelect(select) => {
                let mode = if select.searching() {
                    SEARCHING_MODE
                } else {
                    "play"
                };
                game_select_data(
                    "game_select",
                    mode,
                    select.dev_state(&self.settings.favourites, &self.settings.folded_families),
                )
            }
            Active::Board(board) => self.board_snapshot(board),
            Active::Settings(settings) => self.settings_snapshot(settings),
            Active::Stats(stats) => Self::stats_snapshot(stats),
            Active::Achievements(achievements) => Self::achievements_snapshot(achievements),
        }
    }

    fn main_menu_snapshot(&self, menu: &crate::screens::main_menu::MainMenu) -> ScreenData {
        let m = menu.dev_state(
            self.saved.is_some(),
            &self.settings.favourites,
            &self.settings.folded_families,
        );
        if let Some(gs) = m.game_select {
            let mode = if gs.searching { SEARCHING_MODE } else { m.mode };
            return game_select_data(MENU_AREA, mode, gs);
        }
        ScreenData {
            mode: Some(m.mode.to_owned()),
            focus: Some(FocusSnapshot {
                area: MENU_AREA.to_owned(),
                target: m.focus_target.to_owned(),
                index: m.focus_index,
                label: m.label_key.map(|k| t(k).into_owned()),
            }),
            tooltip_visible: m.tooltip_visible,
            status_line: m.notice_key.map(|k| t(k).into_owned()),
            last_error: m.error_key.map(|k| t(k).into_owned()),
            actions: (m.mode == MENU_ITEMS_MODE).then(|| menu_actions(self.saved.is_some())),
        }
    }

    fn board_snapshot(&self, board: &crate::screens::board::BoardScreen) -> ScreenData {
        let b = board.dev_state();
        let mode = if b.covered {
            "paused"
        } else if board.is_won() {
            "won"
        } else if b.finishing {
            "finishing"
        } else if board.carrying() {
            "carrying"
        } else {
            "browsing"
        };
        let (status_line, last_error) = match b.event {
            Some((text, true)) => (b.now, Some(text)),
            Some((text, false)) => (Some(text), None),
            None => (b.now, None),
        };
        ScreenData {
            mode: Some(mode.to_owned()),
            focus: Self::board_focus(board, b.panel_focus),
            tooltip_visible: false,
            status_line,
            last_error,
            actions: None,
        }
    }

    fn board_focus(
        board: &crate::screens::board::BoardScreen,
        panel_focus: Option<usize>,
    ) -> Option<FocusSnapshot> {
        if let Some(index) = panel_focus {
            let entries = board.move_entries();
            let entry = entries.get(index);
            return Some(FocusSnapshot {
                area: "board_moves_panel".to_owned(),
                target: entry
                    .map(|e| action_name(e.action.into()).to_owned())
                    .unwrap_or_else(|| "entry".to_owned()),
                index: Some(index),
                label: entry.map(|e| e.label.clone()),
            });
        }
        let variant = board.session()?.variant();
        let f = board.marks().focus?;
        Some(FocusSnapshot {
            area: "board".to_owned(),
            target: pile_name_id(f.pile),
            index: Some(f.index),
            label: Some(crate::announce::pile_name(variant, f.pile)),
        })
    }

    fn settings_snapshot(&self, settings: &crate::screens::settings::SettingsScreen) -> ScreenData {
        let (tab, index, field, previewing) = settings.dev_state();
        let mode = tab.id();
        let focus = field.map(|f| {
            (
                SETTINGS_AREA,
                f.label_key(),
                Some(index),
                Some(t(f.label_key()).into_owned()),
            )
        });
        let status = previewing.then(|| t("settings.preview.note").into_owned());
        let mut data = simple_screen(mode, focus, (status, None));
        data.actions = Some(tab_actions());
        data
    }

    fn stats_snapshot(stats: &crate::screens::stats::StatsScreen) -> ScreenData {
        let s = stats.dev_state();
        simple_screen(
            "history",
            Some(("stats", s.focus_target, s.focus_index, None)),
            (s.status_line, s.last_error),
        )
    }

    fn achievements_snapshot(
        achievements: &crate::screens::achievements::AchievementsScreen,
    ) -> ScreenData {
        let s = achievements.dev_state();
        simple_screen(
            "achievements",
            Some(("achievements", s.focus_target, s.focus_index, s.focus_label)),
            (None, s.last_error),
        )
    }
}

fn simple_screen(
    mode: &str,
    focus: Option<(&str, &str, Option<usize>, Option<String>)>,
    messages: (Option<String>, Option<String>),
) -> ScreenData {
    ScreenData {
        mode: Some(mode.to_owned()),
        focus: focus.map(|(area, target, index, label)| FocusSnapshot {
            area: area.to_owned(),
            target: target.to_owned(),
            index,
            label,
        }),
        tooltip_visible: false,
        status_line: messages.0,
        last_error: messages.1,
        actions: None,
    }
}

/// The main menu's entries, named; Resume is listed even while it waits for a saved game.
fn menu_actions(has_saved_game: bool) -> Vec<ScreenAction> {
    MenuItem::ALL
        .into_iter()
        .map(|item| ScreenAction {
            id: item.id().to_owned(),
            label: t(item.label_key()).into_owned(),
            available: item.offered(has_saved_game),
        })
        .collect()
}

/// The settings tabs, left to right; all of them are offered at every size and in every state.
fn tab_actions() -> Vec<ScreenAction> {
    Tab::ALL
        .into_iter()
        .map(|tab| ScreenAction {
            id: tab.id().to_owned(),
            label: t(tab.label_key()).into_owned(),
            available: true,
        })
        .collect()
}

fn game_select_data(area: &str, mode: &str, state: DevGameSelect) -> ScreenData {
    let label = state
        .variant
        .map(|v| t(&variant_label_key(v)).into_owned())
        .or(state.label);
    simple_screen(
        mode,
        Some((area, state.focus_target, state.focus_index, label)),
        (None, None),
    )
}

pub(super) fn modal_focus(modal: &Modal) -> FocusSnapshot {
    let (target, index) = overlay::dev_focus(modal);
    FocusSnapshot {
        area: "overlay".to_owned(),
        target: target.to_owned(),
        index,
        label: None,
    }
}

fn pile_name_id(pile: PileRef) -> String {
    match pile {
        PileRef::Stock => "stock".to_owned(),
        PileRef::Waste => "waste".to_owned(),
        PileRef::Foundation(i) => format!("foundation_{i}"),
        PileRef::Tableau(i) => format!("tableau_{i}"),
        PileRef::Cell(i) => format!("cell_{i}"),
        PileRef::Pyramid { row, index } => format!("pyramid_{row}_{index}"),
    }
}

pub(super) fn action_name(action: Action) -> &'static str {
    action
        .label_key()
        .strip_prefix("help.action.")
        .unwrap_or_default()
}
