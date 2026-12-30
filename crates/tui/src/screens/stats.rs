//! The statistics screen: a summary per variant and the list of played games, newest first.
//! Enter replays the seed of the selected game, `c` copies it, `w` checks whether it was winnable
//! and `W` checks every unchecked game; all of them are buttons too. Tab moves the focus through
//! the list and then the buttons, wrapping. The screen never reads storage or the solver itself:
//! `App` hands it the history when the screen opens, submits the checks it asks for and reports the
//! answers and how a copy ended. The focus ring is in `stats/focus.rs`, the event handling in
//! `stats/input.rs`.

mod assist;
mod check;
mod focus;
mod format;
mod input;
mod list;
mod status;
mod summary;
#[cfg(feature = "dev")]
mod targets;
mod time;
mod view;

pub(crate) use self::format::outcome_label;
pub(crate) use self::time::format_date_time;

#[cfg(test)]
mod tests;

use ratatui::layout::Rect;

use self::check::Run;
use self::list::ListState;
use self::summary::{Summary, has_several_modes, summarize};
use crate::action::Action;
use crate::clock::Zone;
use crate::effect::Effect;
use crate::storage::GameRecord;
use crate::widgets::footer::FooterMap;
use oxysol_core::{Catalog, Variant};

const TITLE_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const HEADING_ROWS: u16 = 1;
const HEADER_ROWS: u16 = 1;
const LEGEND_ROWS: u16 = 1;
/// The first row of buttons. A second one takes its row from the history list, so the summary keeps
/// its size in every language.
const BUTTONS_ROWS: u16 = 1;
const STATUS_ROWS: u16 = 1;
const FOOTER_ROWS: u16 = 1;

/// Rows of the screen that are not the summary or the history list: title, two gaps, the history
/// heading and column header, the legend, the first row of buttons, the status line and
/// the key line.
const FIXED_ROWS: u16 = TITLE_ROWS
    + HEADING_ROWS
    + HEADER_ROWS
    + LEGEND_ROWS
    + BUTTONS_ROWS
    + STATUS_ROWS
    + FOOTER_ROWS
    + 2 * GAP_ROWS;
/// History rows that always stay visible, one fewer below two rows of buttons. The statistics screen is fitted at 100 × 60: the
/// summary of every game in both undo modes is longer than a 30-row screen leaves room for.
const MIN_LIST_ROWS: u16 = 4;
const BUTTON_GAP: u16 = 2;
/// Columns of the focus marker and the space after it, at the left of every row.
const MARKER_COLUMNS: u16 = 2;
/// Columns of the scroll bar at the right edge of the history table.
const SCROLLBAR_COLUMNS: u16 = 1;
/// Columns between the table content and its scroll bar.
const SCROLLBAR_GAP_COLUMNS: u16 = 1;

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
    Copied(Variant, u64),
    CopyFailed(Variant, u64),
    AlreadyChecked,
    NothingToCheck,
    NoCheck,
    Finished(usize),
}

/// State of the statistics screen.
#[derive(Debug)]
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
    other_pane_focused: bool,
    buttons: Vec<(Button, Rect)>,
    rows: Vec<(usize, Rect)>,
    /// The progress line of a running check as drawn last, a click target that stops it.
    progress_rect: Option<Rect>,
    stop_requested: bool,
    footer: FooterMap,
    drag: Option<u16>,
    track: Rect,
    zone: Zone,
    catalog: Catalog,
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
    /// An empty screen showing its times in `zone` and the summaries of `catalog`; `App` fills
    /// it with [`StatsScreen::show`] when it opens.
    pub fn new(zone: Zone, catalog: Catalog) -> Self {
        Self {
            records: Vec::new(),
            summaries: Vec::new(),
            show_modes: false,
            list: ListState::default(),
            load_failed: false,
            refused: false,
            notice: None,
            run: None,
            stop: Stop::List,
            other_pane_focused: false,
            buttons: Vec::new(),
            rows: Vec::new(),
            progress_rect: None,
            stop_requested: false,
            footer: FooterMap::default(),
            drag: None,
            track: Rect::default(),
            zone,
            catalog,
        }
    }

    /// Records whether a docked pane holds the focus, so the selected row and the focused
    /// button keep their markers but are drawn muted.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    /// Replaces the history (in any order) and selects the newest game.
    pub fn show(&mut self, mut records: Vec<GameRecord>) {
        records.sort_by_key(|record| std::cmp::Reverse(record.id.0));
        self.summaries = summarize(self.catalog, &records);
        self.show_modes = has_several_modes(&records);
        self.records = records;
        self.list = ListState::default();
        self.stop = Stop::List;
        self.load_failed = false;
        self.refused = false;
        self.notice = None;
        self.run = None;
        self.progress_rect = None;
        self.stop_requested = false;
        self.drag = None;
        self.track = Rect::default();
    }

    /// Shows that the history could not be read, instead of an empty history.
    pub fn show_failure(&mut self) {
        self.show(Vec::new());
        self.load_failed = true;
    }

    /// Records how the last copy of `variant` and `seed` ended, for the status line.
    pub fn announce_copy(&mut self, variant: Variant, seed: u64, copied: bool) {
        self.notice = Some(if copied {
            Notice::Copied(variant, seed)
        } else {
            Notice::CopyFailed(variant, seed)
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
        } else if let Some(Notice::CopyFailed(variant, seed)) = self.notice {
            Some(tf(
                "stats.copy_failed",
                &[("deal", &crate::clipboard::format_deal(variant, seed))],
            ))
        } else {
            None
        };
        let status_line = self.progress_text().or_else(|| match self.notice {
            Some(Notice::Copied(variant, seed)) => Some(tf(
                "stats.copied",
                &[("deal", &crate::clipboard::format_deal(variant, seed))],
            )),
            Some(Notice::AlreadyChecked) => Some(t("stats.check.already").into_owned()),
            Some(Notice::NothingToCheck) => Some(t("stats.check.nothing").into_owned()),
            Some(Notice::NoCheck) => Some(t("board.status.winnable_off").into_owned()),
            Some(Notice::Finished(total)) => {
                Some(tf("stats.check.finished", &[("total", &total.to_string())]))
            }
            Some(Notice::CopyFailed(..)) | None => None,
        });
        DevStats {
            focus_target,
            focus_index,
            status_line,
            last_error,
        }
    }

    /// The footer button under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }
}
