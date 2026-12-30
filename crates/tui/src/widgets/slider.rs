//! A reusable percentage slider. The owner stores the value; this widget handles its own track
//! geometry and mouse drag state.

use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use crate::mouse::contains;
use crate::text::width as text_width;

/// Percentage points one step of a slider moves.
pub const STEP: u8 = 5;

/// Track cells between `[` and `]` so every 5% step from 0 to 100 has its own column.
pub const TRACK_WIDTH: u16 = 100 / STEP as u16 + 1;

/// Draw state and the last track rectangle of a slider.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slider {
    track: Rect,
    dragging: bool,
}

pub fn track_text(track_width: u16, value: u8, active: bool, unicode: bool) -> String {
    let track_width = track_width.max(1);
    let width = usize::from(track_width);
    if !active {
        let off = if unicode { '░' } else { ':' };
        let track: String = std::iter::repeat_n(off, width).collect();
        return format!("[{track}]");
    }
    let value = value.min(100);
    let filled = (u32::from(value) * u32::from(track_width) + 50) / 100;
    let filled = usize::try_from(filled).unwrap_or_default();
    let (full, empty) = if unicode { ('▬', '─') } else { ('#', '-') };
    let track: String = std::iter::repeat_n(full, filled)
        .chain(std::iter::repeat_n(empty, width.saturating_sub(filled)))
        .collect();
    format!("[{track}]")
}

impl Slider {
    pub fn clear_track(&mut self) {
        self.track = Rect::default();
        self.dragging = false;
    }

    pub fn clear_drag(&mut self) {
        self.dragging = false;
    }

    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub fn prepare_draw(&mut self) {
        self.track = Rect::default();
    }

    pub fn finish_draw(&mut self) {
        if self.track.width == 0 {
            self.dragging = false;
        }
    }

    /// Records the bracketed track in a row that also contains a label and other controls.
    pub fn record_track(&mut self, text: &str, area: Rect) {
        let Some(start) = text.find('[') else {
            self.track = Rect::default();
            return;
        };
        let Some(end) = text[start + 1..].find(']').map(|at| start + 1 + at) else {
            self.track = Rect::default();
            return;
        };
        let column = text_width(&text[..start]);
        let width = text_width(&text[start + 1..end]);
        let (Ok(column), Ok(width)) = (u16::try_from(column), u16::try_from(width)) else {
            self.track = Rect::default();
            return;
        };
        self.track = Rect::new(
            area.x.saturating_add(column).saturating_add(1),
            area.y,
            width,
            1,
        )
        .intersection(area);
    }

    #[cfg(feature = "dev")]
    pub(crate) const fn track(&self) -> Rect {
        self.track
    }

    /// Handles a click or drag on the recorded track and returns the new percentage.
    pub fn mouse_value(&mut self, event: &MouseEvent) -> Option<u8> {
        match event.kind {
            MouseEventKind::Down(MouseButton::Left)
                if contains(self.track, (event.column, event.row)) =>
            {
                self.dragging = true;
                Some(value_at(self.track, event.column))
            }
            MouseEventKind::Drag(MouseButton::Left) if self.dragging => {
                Some(value_at(self.track, event.column))
            }
            MouseEventKind::Up(MouseButton::Left) => {
                self.dragging = false;
                None
            }
            _ => None,
        }
    }
}

/// The percentage at `column` on `track`, rounded to the nearest [`STEP`] percent.
fn value_at(track: Rect, column: u16) -> u8 {
    if track.width <= 1 {
        return 0;
    }
    let offset = column.clamp(track.x, track.right().saturating_sub(1)) - track.x;
    let last = track.width - 1;
    let percent = (u32::from(offset) * 100 + u32::from(last) / 2) / u32::from(last);
    let stepped = (percent + u32::from(STEP) / 2) / u32::from(STEP) * u32::from(STEP);
    u8::try_from(stepped.min(100)).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use ratatui::crossterm::event::KeyModifiers;

    use super::*;

    fn mouse(kind: MouseEventKind, column: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row: 2,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn click_and_drag_snap_to_five_percent_and_clamp_to_the_track() {
        let mut slider = Slider::default();
        let text = track_text(20, 0, true, true);
        slider.record_track(&text, Rect::new(4, 2, 27, 1));
        assert_eq!(
            slider.mouse_value(&mouse(MouseEventKind::Down(MouseButton::Left), 5)),
            Some(0)
        );
        assert_eq!(
            slider.mouse_value(&mouse(MouseEventKind::Drag(MouseButton::Left), 14)),
            Some(45)
        );
        assert_eq!(
            slider.mouse_value(&mouse(MouseEventKind::Drag(MouseButton::Left), 200)),
            Some(100)
        );
        assert_eq!(
            slider.mouse_value(&mouse(MouseEventKind::Up(MouseButton::Left), 200)),
            None
        );
        assert_eq!(
            slider.mouse_value(&mouse(MouseEventKind::Drag(MouseButton::Left), 14)),
            None
        );
    }

    #[test]
    fn every_step_is_reachable_by_mouse_at_full_width() {
        let mut slider = Slider::default();
        let text = track_text(TRACK_WIDTH, 0, true, true);
        slider.record_track(&text, Rect::new(0, 2, TRACK_WIDTH + 2, 1));
        let reached: Vec<u8> = (1..=21)
            .filter_map(|column| {
                slider.mouse_value(&mouse(MouseEventKind::Down(MouseButton::Left), column))
            })
            .collect();
        let steps: Vec<u8> = (0..=100).step_by(usize::from(STEP)).collect();
        assert_eq!(reached, steps);
    }

    #[test]
    fn tracks_on_and_off_differ_by_characters_in_unicode_and_ascii() {
        assert_eq!(track_text(10, 70, true, true), "[▬▬▬▬▬▬▬───]");
        assert_eq!(track_text(10, 70, true, false), "[#######---]");
        assert_eq!(track_text(4, 70, false, true), "[░░░░]");
        assert_eq!(track_text(4, 70, false, false), "[::::]");
    }
}
