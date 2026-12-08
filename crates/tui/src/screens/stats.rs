//! The statistics screen: a summary per variant and the list of played games, newest first.
//! Enter replays the seed of the selected game, `c` copies it, `w` checks whether it was winnable
//! and `W` checks every unchecked game; all of them are buttons too. Tab moves the focus through
//! the list and then the buttons, wrapping. The screen never reads storage or the solver itself:
//! `App` hands it the history when the screen opens, submits the checks it asks for and reports the
//! answers and how a copy ended.

mod assist;
mod check;
mod format;
mod list;
mod status;
mod summary;
mod time;
mod view;

pub use self::check::Target;
pub(crate) use self::format::outcome_label;
pub(crate) use self::time::format_date_time;

#[cfg(test)]
mod tests;

use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use self::check::Run;
use self::list::ListState;
use self::summary::{Summary, has_several_modes, summarize};
use super::Effect;
use super::focus::{step, tab_forward};
use crate::action::Action;
use crate::app::{Screen, Zone};
use crate::mouse::{contains, left_press, wheel_action};
use crate::storage::GameRecord;
use crate::widgets::footer::FooterMap;
use crate::widgets::scrollbar::{self, Metrics};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Replay,
    Copy,
    Check,
    CheckAll,
    Back,
}

/// What has the focus: the history list, or one of the buttons.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Stop {
    #[default]
    List,
    Button(Button),
}

/// What happened to the last copy, shown on the status line until the selection moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Copied(u64),
    CopyFailed(u64),
    AlreadyChecked,
    NothingToCheck,
    Finished(usize),
}

/// State of the statistics screen.
#[derive(Debug, Default)]
pub struct StatsScreen {
    records: Vec<GameRecord>,
    summaries: Vec<Summary>,
    show_modes: bool,
    list: ListState,
    load_failed: bool,
    refused: bool,
    notice: Option<Notice>,
    run: Option<Run>,
    stop: Stop,
    buttons: Vec<(Button, Rect)>,
    rows: Vec<(usize, Rect)>,
    footer: FooterMap,
    drag: Option<u16>,
    track: Rect,
    zone: Zone,
}

#[cfg(feature = "dev")]
#[derive(Debug, Clone)]
pub(crate) struct DevStats {
    pub focus_target: &'static str,
    pub focus_index: Option<usize>,
    pub status_line: Option<String>,
    pub last_error: Option<String>,
}

impl StatsScreen {
    /// An empty screen showing its times in `zone`; `App` fills it with [`StatsScreen::show`] when
    /// it opens.
    pub fn new(zone: Zone) -> Self {
        Self {
            zone,
            ..Self::default()
        }
    }

    /// Replaces the history (in any order) and selects the newest game.
    pub fn show(&mut self, mut records: Vec<GameRecord>) {
        records.sort_by_key(|record| std::cmp::Reverse(record.id.0));
        self.summaries = summarize(&records);
        self.show_modes = has_several_modes(&records);
        self.records = records;
        self.list = ListState::default();
        self.stop = Stop::List;
        self.load_failed = false;
        self.refused = false;
        self.notice = None;
        self.run = None;
        self.drag = None;
        self.track = Rect::default();
    }

    /// Shows that the history could not be read, instead of an empty history.
    pub fn show_failure(&mut self) {
        self.show(Vec::new());
        self.load_failed = true;
    }

    /// Records how the last copy of `seed` ended, for the status line.
    pub fn announce_copy(&mut self, seed: u64, copied: bool) {
        self.notice = Some(if copied {
            Notice::Copied(seed)
        } else {
            Notice::CopyFailed(seed)
        });
    }

    /// The selected game, `None` while the history is empty.
    pub fn selected(&self) -> Option<&GameRecord> {
        self.records.get(self.list.selected())
    }

    /// Whether the last input asked for something that cannot be done now; reading it forgets it.
    pub(crate) fn take_refused(&mut self) -> bool {
        std::mem::take(&mut self.refused)
    }

    fn refuse(&mut self) -> Effect {
        self.refused = true;
        Effect::None
    }

    /// The focused element: the history list (section 0) by its selected row, or one button
    /// (section 1) by its position in the button row.
    pub(crate) fn focus_place(&self) -> (usize, usize) {
        let button = match self.stop {
            Stop::List => return (0, self.list.selected()),
            Stop::Button(Button::Replay) => 0,
            Stop::Button(Button::Copy) => 1,
            Stop::Button(Button::Check) => 2,
            Stop::Button(Button::CheckAll) => 3,
            Stop::Button(Button::Back) => 4,
        };
        (1, button)
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self) -> DevStats {
        use crate::i18n::{t, tf};

        let (focus_target, focus_index) = match self.stop {
            Stop::List => ("history_list", Some(self.list.selected())),
            Stop::Button(Button::Replay) => ("button_replay", None),
            Stop::Button(Button::Copy) => ("button_copy", None),
            Stop::Button(Button::Check) => ("button_check", None),
            Stop::Button(Button::CheckAll) => ("button_check_all", None),
            Stop::Button(Button::Back) => ("button_back", None),
        };
        let last_error = if self.load_failed {
            Some(t("stats.load_failed").into_owned())
        } else if let Some(Notice::CopyFailed(seed)) = self.notice {
            Some(tf("stats.copy_failed", &[("seed", &seed.to_string())]))
        } else {
            None
        };
        let status_line = self.progress_text().or_else(|| match self.notice {
            Some(Notice::Copied(seed)) => Some(tf("stats.copied", &[("seed", &seed.to_string())])),
            Some(Notice::AlreadyChecked) => Some(t("stats.check.already").into_owned()),
            Some(Notice::NothingToCheck) => Some(t("stats.check.nothing").into_owned()),
            Some(Notice::Finished(total)) => {
                Some(tf("stats.check.finished", &[("total", &total.to_string())]))
            }
            Some(Notice::CopyFailed(_)) | None => None,
        });
        DevStats {
            focus_target,
            focus_index,
            status_line,
            last_error,
        }
    }

    fn replay(&mut self) -> Effect {
        let Some(record) = self.selected() else {
            return self.refuse();
        };
        Effect::Replay {
            variant: record.variant,
            seed: record.seed,
            options: record.options,
            undo_allowed: record.undo_allowed,
        }
    }

    fn copy(&mut self) -> Effect {
        match self.selected() {
            Some(record) => Effect::CopySeed(record.seed),
            None => self.refuse(),
        }
    }

    /// The buttons in the order Tab visits them: the game buttons only when a game can be acted on.
    fn visible_buttons(&self) -> Vec<Button> {
        let mut buttons = Vec::with_capacity(5);
        if !self.records.is_empty() {
            buttons.extend([
                Button::Replay,
                Button::Copy,
                Button::Check,
                Button::CheckAll,
            ]);
        }
        buttons.push(Button::Back);
        buttons
    }

    fn stops(&self) -> Vec<Stop> {
        std::iter::once(Stop::List)
            .chain(self.visible_buttons().into_iter().map(Stop::Button))
            .collect()
    }

    fn step_focus(&mut self, forward: bool) {
        let stops = self.stops();
        let at = stops
            .iter()
            .position(|stop| *stop == self.stop)
            .unwrap_or(0);
        if let Some(stop) = stops.get(step(at, stops.len(), forward)) {
            self.stop = *stop;
        }
    }

    fn press(&mut self, button: Button) -> Effect {
        match button {
            Button::Replay => self.replay(),
            Button::Copy => self.copy(),
            Button::Check => self.check(false),
            Button::CheckAll => self.check(true),
            Button::Back => Effect::Goto(Screen::MainMenu),
        }
    }

    /// Enter: replays the selected game when the list has the focus, else presses the button.
    fn activate(&mut self) -> Effect {
        match self.stop {
            Stop::List => self.replay(),
            Stop::Button(button) => self.press(button),
        }
    }

    fn move_selection(&mut self, step: impl FnOnce(&mut ListState, usize)) {
        self.stop = Stop::List;
        let before = self.list.selected();
        step(&mut self.list, self.records.len());
        if self.list.selected() != before {
            self.notice = None;
        }
    }

    /// Handles a key press mapped to `action`: Tab and Shift+Tab move the focus, Up and Down (and
    /// Home, End, PgUp, PgDn) move through the list, Enter activates the focused element, `c`
    /// copies the seed, `w` and `W` check winnability, Esc goes back.
    pub fn handle(&mut self, _key: &KeyEvent, action: Option<Action>) -> Effect {
        if let Some(forward) = action.and_then(tab_forward) {
            self.step_focus(forward);
            return Effect::None;
        }
        let Some(action) = action else {
            return Effect::None;
        };
        match action {
            Action::Back => return Effect::Goto(Screen::MainMenu),
            Action::Select => return self.activate(),
            Action::Up => self.move_selection(|list, len| list.step(-1, len)),
            Action::Down => self.move_selection(|list, len| list.step(1, len)),
            Action::PageUp => self.move_selection(|list, len| list.page_by(true, len)),
            Action::PageDown => self.move_selection(|list, len| list.page_by(false, len)),
            Action::Home => self.move_selection(|list, len| list.select(0, len)),
            Action::End => self.move_selection(|list, len| list.select(len, len)),
            Action::CopySeed => return self.copy(),
            Action::CheckWinnable => return self.check(false),
            Action::CheckAllWinnable => return self.check(true),
            Action::Left
            | Action::Right
            | Action::FocusNext
            | Action::FocusPrevious
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::RunMore
            | Action::RunLess
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen => {}
        }
        Effect::None
    }

    /// The footer button under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }

    /// Handles a mouse event: the wheel moves the selection, a click selects a row or presses a
    /// button, which takes the focus.
    pub fn handle_mouse(&mut self, event: &MouseEvent) -> Effect {
        if let Some(action) = wheel_action(event) {
            let delta = if action == Action::Up { -1 } else { 1 };
            self.move_selection(|list, len| list.step(delta, len));
            return Effect::None;
        }
        let metrics = Metrics {
            total: self.records.len(),
            view: usize::from(self.track.height),
            offset: self.list.offset(),
        };
        if let Some(line) = scrollbar::handle_mouse(event, self.track, metrics, &mut self.drag) {
            self.move_selection(|list, len| list.scroll_to_offset(line, len));
            return Effect::None;
        }
        let Some(cell) = left_press(event) else {
            return Effect::None;
        };
        if let Some(button) = self
            .buttons
            .iter()
            .find(|(_, area)| contains(*area, cell))
            .map(|(button, _)| *button)
        {
            self.stop = Stop::Button(button);
            return self.press(button);
        }
        if let Some(index) = self
            .rows
            .iter()
            .find(|(_, area)| contains(*area, cell))
            .map(|(index, _)| *index)
        {
            self.move_selection(|list, len| list.select(index, len));
        }
        Effect::None
    }
}
