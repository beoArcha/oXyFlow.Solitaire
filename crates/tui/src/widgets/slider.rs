//! A reusable percentage slider. The owner stores the value; this widget handles its own track
//! geometry and mouse drag state.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::mouse::contains;
use crate::theme::Theme;

pub const STEP: u8 = 5;
const VALUE_COLUMNS: u16 = 7;

/// Track cells between `[` and `]` so every 5% step from 0 to 100 has its own column.
pub const TRACK_WIDTH: u16 = 100 / STEP as u16 + 1;

/// The narrowest content whose track has one cell for each of the 21 values from 0 to 100, so the
/// mouse reaches every step.
pub const FULL_WIDTH: u16 = TRACK_WIDTH + VALUE_COLUMNS;

/// Draw state and the last track rectangle of a slider.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slider {
    track: Rect,
    dragging: bool,
}

/// The value after a keyboard action, or `None` when the key does not belong to the slider.
pub fn key_value(key: &KeyEvent, current: u8) -> Option<u8> {
    let current = current.min(100);
    match key.code {
        KeyCode::Left => Some(current.saturating_sub(STEP)),
        KeyCode::Right => Some(current.saturating_add(STEP).min(100)),
        KeyCode::Home => Some(0),
        KeyCode::End => Some(100),
        _ => None,
    }
}

/// The bracketed slider track: filled and empty cells when active, a light track when off.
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
    let (full, empty) = if unicode { ('█', '─') } else { ('#', '-') };
    let track: String = std::iter::repeat_n(full, filled)
        .chain(std::iter::repeat_n(empty, width.saturating_sub(filled)))
        .collect();
    format!("[{track}]")
}

/// The slider content: a bracketed track and a right-aligned percentage.
pub fn content_text(width: u16, value: u8, unicode: bool) -> String {
    let track_width = width.saturating_sub(VALUE_COLUMNS).max(1);
    let value = value.min(100);
    let track = track_text(track_width, value, true, unicode);
    format!("{track} {value:3}%")
}

impl Slider {
    pub fn clear_track(&mut self) {
        self.track = Rect::default();
        self.dragging = false;
    }

    pub fn prepare_draw(&mut self) {
        self.track = Rect::default();
    }

    pub fn finish_draw(&mut self) {
        if self.track.width == 0 {
            self.dragging = false;
        }
    }

    /// Draws the slider and records its track for later mouse events. Focus adds a `>` marker.
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        value: u8,
        focused: bool,
        unicode: bool,
        theme: &Theme,
    ) {
        let prefix = if focused { ">" } else { " " };
        let content_width = area.width.saturating_sub(1);
        let content = content_text(content_width, value, unicode);
        self.record_track(
            &content,
            Rect {
                x: area.x.saturating_add(1),
                ..area
            },
        );
        let style = if focused { theme.focus() } else { theme.base() };
        frame.render_widget(
            Paragraph::new(Line::styled(format!("{prefix}{content}"), style)),
            area,
        );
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
        let column = text[..start].chars().count();
        let width = text[start + 1..end].chars().count();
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
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::KeyModifiers;

    use super::*;
    use crate::caps::ColorDepth;
    use crate::theme::ThemeId;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn mouse(kind: MouseEventKind, column: u16) -> MouseEvent {
        MouseEvent {
            kind,
            column,
            row: 2,
            modifiers: KeyModifiers::NONE,
        }
    }

    #[test]
    fn keys_step_by_five_and_home_end_reach_the_bounds() {
        assert_eq!(key_value(&key(KeyCode::Left), 70), Some(65));
        assert_eq!(key_value(&key(KeyCode::Right), 70), Some(75));
        assert_eq!(key_value(&key(KeyCode::Left), 3), Some(0));
        assert_eq!(key_value(&key(KeyCode::Right), 98), Some(100));
        assert_eq!(key_value(&key(KeyCode::Home), 70), Some(0));
        assert_eq!(key_value(&key(KeyCode::End), 70), Some(100));
        assert_eq!(key_value(&key(KeyCode::Enter), 70), None);
    }

    #[test]
    fn click_and_drag_snap_to_five_percent_and_clamp_to_the_track() {
        let mut slider = Slider::default();
        let text = content_text(27, 0, true);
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
        let text = content_text(FULL_WIDTH, 0, true);
        slider.record_track(&text, Rect::new(0, 2, FULL_WIDTH, 1));
        let reached: Vec<u8> = (1..=21)
            .filter_map(|column| {
                slider.mouse_value(&mouse(MouseEventKind::Down(MouseButton::Left), column))
            })
            .collect();
        let steps: Vec<u8> = (0..=100).step_by(usize::from(STEP)).collect();
        assert_eq!(reached, steps);
    }

    #[test]
    fn unicode_and_ascii_tracks_have_a_percentage_and_focus_marker() {
        let backend = TestBackend::new(32, 3);
        let mut terminal = match Terminal::new(backend) {
            Ok(terminal) => terminal,
            Err(_) => return,
        };
        let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
        let mut slider = Slider::default();
        let drawn = terminal.draw(|frame| {
            slider.draw(frame, Rect::new(0, 0, 28, 1), 70, true, true, &theme);
            slider.draw(frame, Rect::new(0, 1, 28, 1), 70, true, false, &theme);
        });
        assert!(drawn.is_ok());
        let buffer = terminal.backend().buffer();
        let row = |y| (0..28).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert!(row(0).starts_with(">["));
        assert!(row(0).contains('█'));
        assert!(row(0).contains("70%"));
        assert!(row(1).contains('#'));
        assert!(row(1).is_ascii());
    }
}
