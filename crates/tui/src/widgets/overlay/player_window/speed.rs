//! Speed slider row (`50..=150 %` in steps of `5 %`, `100 %` at start) inside the player window.
//! Temporary to the open window: not saved, and closing the window resets speed to `100 %`.

use ratatui::Frame;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::{Focus, PlayerRequest, PlayerWindow, eq, rows};
use crate::action::Nav;
use crate::audio::{
    DEFAULT_PIECE_SPEED, MAX_PIECE_SPEED, MIN_PIECE_SPEED, PIECE_SPEED_STEP, clamp_piece_speed,
    step_piece_speed,
};
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::view::ViewCtx;
use crate::widgets::focus::marker;
use crate::widgets::slider::Slider;

const SPEED_LABEL_KEY: &str = "settings.player.speed";
/// Number of 5 % steps from 50 % to 150 % inclusive (21 columns, matching the volume slider).
pub(super) const SPEED_STEPS: usize =
    ((MAX_PIECE_SPEED - MIN_PIECE_SPEED) / PIECE_SPEED_STEP) as usize + 1;
const CENTER_INDEX: usize = ((DEFAULT_PIECE_SPEED - MIN_PIECE_SPEED) / PIECE_SPEED_STEP) as usize;

/// Window-local playback speed and its slider drag state. Defaults to `100 %`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SpeedState {
    pub percent: u8,
    pub slider: Slider,
}

impl Default for SpeedState {
    fn default() -> Self {
        Self {
            percent: DEFAULT_PIECE_SPEED,
            slider: Slider::default(),
        }
    }
}

pub(super) fn speed_label() -> String {
    t(SPEED_LABEL_KEY).into_owned()
}

pub(super) fn speed_track_text(percent: u8, active: bool, unicode: bool) -> String {
    let clamped = clamp_piece_speed(percent);
    let idx = ((clamped - MIN_PIECE_SPEED + PIECE_SPEED_STEP / 2) / PIECE_SPEED_STEP) as usize;
    eq::bipolar_track_text(idx, SPEED_STEPS, CENTER_INDEX, active, unicode)
}

pub(super) fn speed_line(state: &PlayerWindow, pad: &str, mark: &str, unicode: bool) -> String {
    let label = speed_label();
    let track = speed_track_text(state.speed.percent, state.available, unicode);
    let value = format!("{:3}%", clamp_piece_speed(state.speed.percent));
    rows::row_line(mark, &label, &format!("{pad}{track} {value}"))
}

#[cfg(feature = "dev")]
pub(super) fn record_speed(slider: &mut Slider, state: &PlayerWindow, pad: &str, area: Rect) {
    let text = speed_line(state, pad, " ", true);
    slider.record_track(&text, area);
}

fn speed_at(track: Rect, column: u16) -> u8 {
    if track.width <= 1 {
        return DEFAULT_PIECE_SPEED;
    }
    let offset = column.clamp(track.x, track.right().saturating_sub(1)) - track.x;
    let last = u32::from(track.width - 1);
    let span = u32::from(MAX_PIECE_SPEED - MIN_PIECE_SPEED);
    let raw = u32::from(MIN_PIECE_SPEED) + (u32::from(offset) * span + last / 2) / last;
    let step = u32::from(PIECE_SPEED_STEP);
    let offset_steps = (raw - u32::from(MIN_PIECE_SPEED) + step / 2) / step;
    clamp_piece_speed((u32::from(MIN_PIECE_SPEED) + offset_steps * step) as u8)
}

fn speed_mouse_value(slider: &mut Slider, track: Rect, event: &MouseEvent) -> Option<u8> {
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) if contains(track, (event.column, event.row)) => {
            slider.mouse_value(event);
            Some(speed_at(track, event.column))
        }
        MouseEventKind::Drag(MouseButton::Left) if slider.is_dragging() => {
            Some(speed_at(track, event.column))
        }
        MouseEventKind::Up(MouseButton::Left) => {
            slider.clear_drag();
            None
        }
        _ => None,
    }
}

impl PlayerWindow {
    pub(super) fn set_speed(&mut self, percent: u8) {
        if !self.available {
            self.refused = true;
            return;
        }
        let clamped = clamp_piece_speed(percent);
        self.speed.percent = clamped;
        self.request = Some(PlayerRequest::Speed(clamped));
    }

    pub(super) fn speed_key(&mut self, nav: Nav) -> bool {
        let target = match nav {
            Nav::Left => step_piece_speed(self.speed.percent, false),
            Nav::Right => step_piece_speed(self.speed.percent, true),
            Nav::Home => MIN_PIECE_SPEED,
            Nav::End => MAX_PIECE_SPEED,
            Nav::Up
            | Nav::Down
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Select
            | Nav::Back
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => return false,
        };
        self.set_speed(target);
        true
    }

    pub(super) fn speed_mouse(&mut self, area: Rect, pad: &str, event: &MouseEvent) -> bool {
        let text = speed_line(self, pad, " ", true);
        self.speed.slider.record_track(&text, area);
        let track = eq::track_rect(&text, area);
        let was_dragging = self.speed.slider.is_dragging();
        if !self.available {
            self.speed.slider.clear_drag();
            if let Some(cell) = mouse::left_press(event)
                && contains(area, cell)
            {
                self.focus = Focus::Speed;
                self.refused = true;
                return true;
            }
            return false;
        }
        if let Some(percent) = speed_mouse_value(&mut self.speed.slider, track, event) {
            self.focus = Focus::Speed;
            self.set_speed(percent);
            return true;
        }
        if was_dragging {
            return true;
        }
        if let Some(cell) = mouse::left_press(event)
            && contains(area, cell)
        {
            self.focus = Focus::Speed;
            return true;
        }
        false
    }
}

pub(super) fn draw_speed_row(
    frame: &mut Frame,
    area: Rect,
    state: &PlayerWindow,
    pad: &str,
    style: Style,
    ctx: &ViewCtx<'_>,
) {
    let focused = state.focus == Focus::Speed;
    let text = speed_line(state, pad, marker(ctx, focused), ctx.glyphs.unicode);
    let spans = eq::styled_band_line(&text, style, focused, state.available, ctx);
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}
