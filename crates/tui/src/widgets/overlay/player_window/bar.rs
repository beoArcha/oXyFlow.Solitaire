//! Seeking inside the playing piece: 5-second keyboard steps, percentage mapping, and mouse
//! click/drag on the Position row.

use std::time::Duration;

use ratatui::crossterm::event::MouseEvent;
use ratatui::layout::Rect;

use super::{Focus, PlayerRequest, PlayerWindow, rows};
use crate::mouse::{self, contains};
#[cfg(feature = "dev")]
use crate::widgets::slider::Slider;

/// Seconds one Left or Right press moves inside the playing piece.
pub(super) const SEEK_STEP: Duration = Duration::from_secs(5);

/// Records the clickable `[...]` track of the Position row inside `area`.
#[cfg(feature = "dev")]
pub(super) fn record_bar(slider: &mut Slider, state: &PlayerWindow, area: Rect) {
    let text = rows::position_text(state, area.width, " ", true);
    slider.record_track(&text, area);
}

fn progress_percent(position: Duration, length: Duration) -> u8 {
    let total = length.as_millis();
    if total == 0 {
        return 0;
    }
    let ratio = position.min(length).as_millis().saturating_mul(100) / total;
    u8::try_from(ratio.min(100)).unwrap_or(100)
}

impl PlayerWindow {
    pub(super) fn playing_length(&self) -> Option<Duration> {
        let index = self.playing_index()?;
        self.rows.get(index).map(|row| row.length)
    }

    pub(super) fn playing_percent(&self) -> u8 {
        self.playing
            .as_ref()
            .zip(self.playing_length())
            .map_or(0, |(now, length)| progress_percent(now.position, length))
    }

    pub(super) fn seek_by(&mut self, forward: bool) {
        let Some(now) = &self.playing else {
            self.refused = true;
            return;
        };
        if !forward && now.position == Duration::ZERO {
            return;
        }
        let target = if forward {
            now.position.saturating_add(SEEK_STEP)
        } else {
            now.position.saturating_sub(SEEK_STEP)
        };
        self.request = Some(PlayerRequest::Seek(target));
    }

    fn seek_percent(&mut self, percent: u8) {
        let Some(length) = self.playing_length() else {
            self.refused = true;
            return;
        };
        let target = length
            .saturating_mul(u32::from(percent.min(100)))
            .checked_div(100)
            .unwrap_or(Duration::ZERO);
        self.request = Some(PlayerRequest::Seek(target));
    }

    /// Handles a click or drag on the Position row; returns `true` when the event belongs to it.
    pub(super) fn bar_mouse(&mut self, area: Rect, event: &MouseEvent) -> bool {
        let text = rows::position_text(self, area.width, " ", true);
        self.progress_bar.record_track(&text, area);
        let was_dragging = self.progress_bar.is_dragging();
        if self.playing.is_none() {
            self.progress_bar.clear_drag();
            if let Some(cell) = mouse::left_press(event)
                && contains(area, cell)
            {
                self.focus = Focus::Bar;
                self.refused = true;
                return true;
            }
            return false;
        }
        if let Some(percent) = self.progress_bar.mouse_value(event) {
            self.focus = Focus::Bar;
            self.seek_percent(percent);
            return true;
        }
        if was_dragging {
            return true;
        }
        if let Some(cell) = mouse::left_press(event)
            && contains(area, cell)
        {
            self.focus = Focus::Bar;
            return true;
        }
        false
    }
}
