//! The achievements screen: lists every achievement with its sign, name, condition and earned
//! date (or "not yet"), supports keyboard and mouse navigation, and scrolls when the list is
//! taller than the viewport.

use std::collections::BTreeMap;
use std::ops::Range;

use oxysol_core::achievements::REGISTRY;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::action::Action;
use crate::clock::Zone;
#[cfg(feature = "dev")]
use crate::events::achievement_name_key;
#[cfg(feature = "dev")]
use crate::i18n::t;
use crate::storage::EarnedAchievement;
use crate::widgets::footer::FooterMap;

mod input;
mod render;
mod table;
#[cfg(feature = "dev")]
mod targets;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Stop {
    #[default]
    List,
    Back,
}

/// State of the achievements screen.
#[derive(Debug, Default)]
pub struct AchievementsScreen {
    earned: BTreeMap<String, i64>,
    load_failed: bool,
    refused: bool,
    stop: Stop,
    other_pane_focused: bool,
    selected: usize,
    offset: usize,
    page: usize,
    rows: Vec<(usize, Rect)>,
    back_rect: Option<Rect>,
    track: Rect,
    footer: FooterMap,
    drag: Option<u16>,
    zone: Zone,
}

#[cfg(feature = "dev")]
#[derive(Debug, Clone)]
pub(crate) struct DevAchievements {
    pub focus_target: &'static str,
    pub focus_index: Option<usize>,
    pub focus_label: Option<String>,
    pub last_error: Option<String>,
}

fn centered(frame: &mut Frame, area: Rect, text: String, style: Style) {
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        area,
    );
}

impl AchievementsScreen {
    /// Creates an empty screen formatting earned timestamps in `zone`.
    pub fn new(zone: Zone) -> Self {
        Self {
            zone,
            ..Self::default()
        }
    }

    /// Records whether a docked pane holds the focus, so the selected row and the Back
    /// button keep their markers but are drawn muted.
    pub fn set_other_pane_focused(&mut self, focused: bool) {
        self.other_pane_focused = focused;
    }

    /// Replaces the displayed earned timestamps and resets focus and scroll to the top.
    pub fn show(&mut self, earned: Vec<EarnedAchievement>) {
        self.earned = earned
            .into_iter()
            .map(|entry| (entry.id, entry.earned_at_ms))
            .collect();
        self.load_failed = false;
        self.refused = false;
        self.stop = Stop::List;
        self.selected = 0;
        self.offset = 0;
        self.drag = None;
        self.track = Rect::default();
    }

    /// Marks that reading earned achievements from storage failed.
    pub fn show_failure(&mut self) {
        self.show(Vec::new());
        self.load_failed = true;
    }

    /// Whether the last input asked for an inert action; reading clears the flag.
    pub(crate) fn take_refused(&mut self) -> bool {
        std::mem::take(&mut self.refused)
    }

    /// Current focus section and row for menu-cue comparison.
    pub(crate) fn focus_place(&self) -> (usize, usize) {
        match self.stop {
            Stop::List => (0, self.selected),
            Stop::Back => (1, 0),
        }
    }

    #[cfg(feature = "dev")]
    pub(crate) fn dev_state(&self) -> DevAchievements {
        let (focus_target, focus_index, focus_label) = match self.stop {
            Stop::List => {
                let label = REGISTRY.get(self.selected).map(|entry| {
                    achievement_name_key(entry.id())
                        .map_or_else(|| entry.id().to_owned(), |key| t(&key).into_owned())
                });
                ("achievement_list", Some(self.selected), label)
            }
            Stop::Back => (
                "button_back",
                None,
                Some(t("achievements.button.back").into_owned()),
            ),
        };
        let last_error = self
            .load_failed
            .then(|| t("achievements.load_failed").into_owned());
        DevAchievements {
            focus_target,
            focus_index,
            focus_label,
            last_error,
        }
    }

    /// Returns the footer action under `cell`, if any.
    pub fn footer_action_at(&self, cell: (u16, u16)) -> Option<Action> {
        self.footer.action_at(cell)
    }

    fn select(&mut self, index: usize) {
        self.stop = Stop::List;
        self.selected = index.min(REGISTRY.len().saturating_sub(1));
    }

    fn step(&mut self, delta: isize) {
        self.select(self.selected.saturating_add_signed(delta));
    }

    fn page_by(&mut self, up: bool) {
        let page = isize::try_from(self.page.max(1)).unwrap_or(isize::MAX);
        self.step(if up { -page } else { page });
    }

    fn scroll_to_offset(&mut self, new_offset: usize) {
        let len = REGISTRY.len();
        let page = self.page.max(1);
        self.offset = new_offset.min(len.saturating_sub(page));
        let max_selected = (self.offset + page)
            .saturating_sub(1)
            .min(len.saturating_sub(1));
        self.selected = self.selected.clamp(self.offset, max_selected);
        self.stop = Stop::List;
    }

    fn visible(&mut self, height: usize) -> Range<usize> {
        let len = REGISTRY.len();
        self.page = height;
        self.selected = self.selected.min(len.saturating_sub(1));
        if height == 0 {
            return 0..0;
        }
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + height {
            self.offset = self.selected + 1 - height;
        }
        self.offset = self.offset.min(len.saturating_sub(height));
        self.offset..(self.offset + height).min(len)
    }
}

#[cfg(test)]
mod tests;
