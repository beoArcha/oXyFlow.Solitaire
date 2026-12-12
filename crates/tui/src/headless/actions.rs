//! Reaching a menu entry or a settings tab by its id, along the keys a player presses (O-165).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use thiserror::Error;

use super::Headless;
use super::lint::LayoutWarning;
use crate::app::snapshot::{
    MENU_AREA, MENU_ITEM_TARGET, SETTINGS_AREA, ScreenAction, ScreenKind, UiSnapshot,
};
use crate::input::Input;

/// The screen as the errors name it.
fn screen_name(snapshot: &UiSnapshot) -> &'static str {
    match snapshot.screen {
        ScreenKind::MainMenu => "the main menu",
        ScreenKind::GameSelect => "the game picker",
        ScreenKind::Board => "the board",
        ScreenKind::Settings => "the settings screen",
        ScreenKind::Stats => "the statistics screen",
        ScreenKind::Achievements => "the achievements screen",
    }
}

/// What a failure to open an action by its id means for the caller.
#[derive(Debug, Error)]
pub enum ActionError {
    #[error("unknown action `{id}` on {screen}; the ids are: {valid}")]
    Unknown {
        id: String,
        screen: &'static str,
        valid: String,
    },
    #[error("action `{id}` is not available on {screen} now")]
    Unavailable { id: String, screen: &'static str },
    #[error("{screen} offers no action ids in this state")]
    NoActions { screen: &'static str },
    #[error("the keyboard focus is not on the entries of {screen}")]
    FocusElsewhere { screen: &'static str },
    #[error("the keys did not reach `{id}`")]
    NotReached { id: String },
    #[error("headless step failed")]
    Step(#[source] std::io::Error),
}

/// How the plan finishes: a menu entry is activated with Enter, a tab is open once the presses
/// land on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Finish {
    Entry { index: usize },
    Tab,
}

/// The keys that reach `id`, and where the presses must land.
#[derive(Debug)]
struct Plan {
    keys: Vec<KeyCode>,
    finish: Finish,
}

/// The ids a script may name now, in the order the screen shows them.
fn offered(actions: &[ScreenAction]) -> Vec<&str> {
    actions
        .iter()
        .filter(|action| action.available)
        .map(|action| action.id.as_str())
        .collect()
}

/// The key presses that select and open `id` on the screen `snapshot` shows.
fn plan(snapshot: &UiSnapshot, id: &str) -> Result<Plan, ActionError> {
    let screen = screen_name(snapshot);
    let actions = snapshot.actions.as_deref().unwrap_or_default();
    if actions.is_empty() {
        return Err(ActionError::NoActions { screen });
    }
    let Some(action) = actions.iter().find(|action| action.id == id) else {
        return Err(ActionError::Unknown {
            id: id.to_owned(),
            screen,
            valid: offered(actions).join(", "),
        });
    };
    if !action.available {
        return Err(ActionError::Unavailable {
            id: id.to_owned(),
            screen,
        });
    }
    match snapshot.screen {
        ScreenKind::MainMenu => plan_menu(snapshot, actions, id),
        ScreenKind::Settings => plan_tab(snapshot, id),
        ScreenKind::GameSelect
        | ScreenKind::Board
        | ScreenKind::Stats
        | ScreenKind::Achievements => Err(ActionError::NoActions { screen }),
    }
}

/// Down or Up from the entry that has the focus to `id`, then Enter.
fn plan_menu(
    snapshot: &UiSnapshot,
    actions: &[ScreenAction],
    id: &str,
) -> Result<Plan, ActionError> {
    let screen = screen_name(snapshot);
    let focused = snapshot
        .focus
        .as_ref()
        .filter(|focus| focus.area == MENU_AREA && focus.target == MENU_ITEM_TARGET)
        .and_then(|focus| focus.index)
        .ok_or(ActionError::FocusElsewhere { screen })?;
    let offered = offered(actions);
    let target =
        offered
            .iter()
            .position(|offered| *offered == id)
            .ok_or(ActionError::Unavailable {
                id: id.to_owned(),
                screen,
            })?;
    let mut keys = crate::screens::main_menu::move_keys(focused, target);
    keys.push(KeyCode::Enter);
    Ok(Plan {
        keys,
        finish: Finish::Entry { index: target },
    })
}

/// Tab to the right of the open tab until `id` is the open one, wrapping at the last.
fn plan_tab(snapshot: &UiSnapshot, id: &str) -> Result<Plan, ActionError> {
    let screen = screen_name(snapshot);
    let on_settings = snapshot
        .focus
        .as_ref()
        .is_some_and(|focus| focus.area == SETTINGS_AREA);
    if !on_settings {
        return Err(ActionError::FocusElsewhere { screen });
    }
    let tabs = offered(snapshot.actions.as_deref().unwrap_or_default());
    let Some(current) = snapshot
        .mode
        .as_deref()
        .and_then(|mode| tabs.iter().position(|tab| *tab == mode))
    else {
        return Err(ActionError::FocusElsewhere { screen });
    };
    let Some(target) = tabs.iter().position(|tab| *tab == id) else {
        return Err(ActionError::Unavailable {
            id: id.to_owned(),
            screen,
        });
    };
    Ok(Plan {
        keys: crate::screens::settings::tabs::tab_keys(current, target),
        finish: Finish::Tab,
    })
}

impl Headless {
    /// Selects and opens the entry `id` of the current screen the way a player does: Down or Up to
    /// a menu entry and Enter, or Tab to a settings tab. Every press goes through
    /// [`Headless::step_all`], so the session cannot do anything a key could not, and the layout
    /// warnings of every frame it draws are appended to `warnings`, including the frames drawn
    /// before a failure. Fails without pressing anything when the id is unknown, not offered now,
    /// or the keyboard focus is not on the entries.
    pub fn open_action(
        &mut self,
        id: &str,
        warnings: &mut Vec<LayoutWarning>,
    ) -> Result<(), ActionError> {
        let route = plan(&self.app.snapshot(), id)?;
        let not_reached = || ActionError::NotReached { id: id.to_owned() };
        match route.finish {
            Finish::Tab => {
                for key in route.keys {
                    self.press(key, warnings)?;
                }
                if self.app.snapshot().mode.as_deref() == Some(id) || self.takes_no_keys() {
                    Ok(())
                } else {
                    Err(not_reached())
                }
            }
            Finish::Entry { index } => {
                let Some((enter, moves)) = route.keys.split_last() else {
                    return Err(not_reached());
                };
                for key in moves {
                    self.press(*key, warnings)?;
                }
                let reached = self
                    .app
                    .snapshot()
                    .focus
                    .is_some_and(|focus| focus.index == Some(index));
                if !reached {
                    if self.takes_no_keys() {
                        self.press(*enter, warnings)?;
                        return Ok(());
                    }
                    return Err(not_reached());
                }
                let before = self.app.snapshot();
                self.press(*enter, warnings)?;
                if opened(&before, &self.app.snapshot()) {
                    Ok(())
                } else {
                    Err(not_reached())
                }
            }
        }
    }

    /// Whether the terminal is below the minimum grid, where the game takes no key at all: a
    /// player's presses do nothing there, and so do the command's.
    fn takes_no_keys(&self) -> bool {
        crate::widgets::too_small::is_too_small(self.buffer().area)
    }

    fn press(
        &mut self,
        key: KeyCode,
        warnings: &mut Vec<LayoutWarning>,
    ) -> Result<(), ActionError> {
        self.step_all(
            [Input::Key(KeyEvent::new(key, KeyModifiers::NONE))],
            warnings,
        )
        .map_err(ActionError::Step)
    }
}

/// Whether the application left the screen, page or window it was on: what every menu entry does
/// when it is activated, including the ones that open a window over the menu.
fn opened(before: &UiSnapshot, after: &UiSnapshot) -> bool {
    before.screen != after.screen
        || before.mode != after.mode
        || before.active_overlay != after.active_overlay
}
