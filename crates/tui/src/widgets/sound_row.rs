//! A combined sound row: On/Off switch, slider track and percentage. Shared by Settings and
//! Quick options so keyboard, mouse and formatting rules stay in one place.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::action::Action;
use crate::audio::ChannelSettings;
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::widgets::slider::{self, STEP, Slider, TRACK_WIDTH};

const SWITCH_GAP: &str = "  ";
const SWITCH_GAP_COLS: u16 = 2;
/// Brackets around the track plus the space and 4-column percentage (`] 100%`).
const TRACK_AND_PERCENT_COLS: u16 = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOutcome {
    Ignored,
    Consumed,
    Changed(ChannelSettings),
    StartTyping(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowOutcome {
    Ignored,
    Handled {
        changed: Option<ChannelSettings>,
        start_typing: bool,
    },
}

/// Hit boxes and drag state of one rendered sound row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoundRow {
    slider: Slider,
    row: Rect,
    switch_end: u16,
    percent_start: u16,
    percent_end: u16,
}

fn switch_word_width() -> usize {
    t("settings.value.on")
        .chars()
        .count()
        .max(t("settings.value.off").chars().count())
}

/// Track width that fits inside `value_budget` columns, capped at [`TRACK_WIDTH`].
pub fn track_width_for(value_budget: u16) -> u16 {
    let switch_cols = u16::try_from(switch_word_width())
        .unwrap_or(u16::MAX)
        .saturating_add(SWITCH_GAP_COLS);
    value_budget
        .saturating_sub(switch_cols.saturating_add(TRACK_AND_PERCENT_COLS))
        .clamp(1, TRACK_WIDTH)
}

/// The value portion of a sound row: switch word, track and percentage (or typed field).
pub fn value_text(
    value: ChannelSettings,
    track_width: u16,
    unicode: bool,
    typed: Option<&str>,
) -> String {
    let on = t("settings.value.on");
    let off = t("settings.value.off");
    let word_width = on.chars().count().max(off.chars().count());
    let word = if value.enabled { &*on } else { &*off };
    let pad = " ".repeat(word_width.saturating_sub(word.chars().count()));
    let level = value.level.min(100);
    let track = slider::track_text(track_width, level, value.enabled, unicode);
    let tail = match typed {
        Some(text) => format!("[{text}_]"),
        None => format!("{level:3}%"),
    };
    format!("{word}{pad}{SWITCH_GAP}{track} {tail}")
}

/// Steps a sound row by 5% when on, or switches it on at its remembered level when off.
pub fn step_value(current: ChannelSettings, forward: bool) -> ChannelSettings {
    let level = current.level.min(100);
    if !current.enabled {
        return ChannelSettings {
            enabled: true,
            level,
        };
    }
    let next = if forward {
        level.saturating_add(STEP).min(100)
    } else {
        level.saturating_sub(STEP)
    };
    ChannelSettings {
        enabled: true,
        level: next,
    }
}

pub fn handle_key(
    key: &KeyEvent,
    action: Option<Action>,
    current: ChannelSettings,
    allow_typing: bool,
) -> KeyOutcome {
    let current = current.clamped();
    if allow_typing
        && let KeyCode::Char(c) = key.code
        && c.is_ascii_digit()
    {
        return KeyOutcome::StartTyping(c.to_string());
    }
    let next = match key.code {
        KeyCode::Home => Some(ChannelSettings {
            enabled: true,
            level: 0,
        }),
        KeyCode::End => Some(ChannelSettings {
            enabled: true,
            level: 100,
        }),
        _ => match action {
            Some(Action::Select) => Some(ChannelSettings {
                enabled: !current.enabled,
                level: current.level,
            }),
            Some(Action::Left) => Some(step_value(current, false)),
            Some(Action::Right) => Some(step_value(current, true)),
            Some(
                Action::Up
                | Action::Down
                | Action::FocusNext
                | Action::FocusPrevious
                | Action::Back
                | Action::PageUp
                | Action::PageDown
                | Action::Home
                | Action::End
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
                | Action::CopySeed
                | Action::Search
                | Action::ToggleFavourite
                | Action::ToggleUndo
                | Action::ToggleWinnable
                | Action::NextTab
                | Action::PrevTab
                | Action::Listen
                | Action::CheckWinnable
                | Action::CheckAllWinnable,
            )
            | None => None,
        },
    };
    match next {
        Some(next) if next != current => KeyOutcome::Changed(next),
        Some(_) => KeyOutcome::Consumed,
        None => KeyOutcome::Ignored,
    }
}

pub fn draw(frame: &mut Frame, area: Rect, text: &str, style: Style) {
    frame.render_widget(Paragraph::new(Line::styled(text, style)), area);
}

impl SoundRow {
    pub fn clear(&mut self) {
        self.slider.clear_track();
        self.forget_row();
    }

    fn forget_row(&mut self) {
        self.row = Rect::default();
        self.switch_end = 0;
        self.percent_start = 0;
        self.percent_end = 0;
    }

    pub fn prepare_draw(&mut self) {
        self.slider.prepare_draw();
        self.forget_row();
    }

    pub fn finish_draw(&mut self) {
        self.slider.finish_draw();
    }

    /// Records the switch, track and percentage hit boxes from the full rendered row `text`.
    pub fn record(&mut self, text: &str, area: Rect) {
        self.forget_row();
        self.row = area;
        self.slider.record_track(text, area);
        let Some(open) = text.find('[') else {
            return;
        };
        let Some(close) = text[open + 1..].find(']').map(|at| open + 1 + at) else {
            return;
        };
        let open_col = u16::try_from(text[..open].chars().count()).unwrap_or(u16::MAX);
        let close_col = u16::try_from(text[..close].chars().count()).unwrap_or(u16::MAX);
        self.switch_end = area
            .x
            .saturating_add(open_col.saturating_sub(SWITCH_GAP_COLS));
        let after = &text[close + 1..];
        if let Some(pct_rel) = after.find('%') {
            let pct_cols = u16::try_from(after[..=pct_rel].chars().count()).unwrap_or(u16::MAX);
            self.percent_start = area.x.saturating_add(close_col).saturating_add(2);
            self.percent_end = area
                .x
                .saturating_add(close_col)
                .saturating_add(1)
                .saturating_add(pct_cols);
        }
    }

    pub fn draw(&mut self, frame: &mut Frame, area: Rect, text: &str, style: Style) {
        self.record(text, area);
        draw(frame, area, text, style);
    }

    pub fn handle_mouse(
        &mut self,
        event: &MouseEvent,
        current: ChannelSettings,
        allow_typing: bool,
    ) -> RowOutcome {
        let current = current.clamped();
        if let Some(level) = self.slider.mouse_value(event) {
            let next = ChannelSettings {
                enabled: true,
                level,
            };
            return RowOutcome::Handled {
                changed: (next != current).then_some(next),
                start_typing: false,
            };
        }
        let Some(cell) = mouse::left_press(event) else {
            return RowOutcome::Ignored;
        };
        if !contains(self.row, cell) {
            return RowOutcome::Ignored;
        }
        if allow_typing && cell.0 >= self.percent_start && cell.0 < self.percent_end {
            return RowOutcome::Handled {
                changed: None,
                start_typing: true,
            };
        }
        if cell.0 < self.switch_end {
            let next = ChannelSettings {
                enabled: !current.enabled,
                level: current.level,
            };
            return RowOutcome::Handled {
                changed: Some(next),
                start_typing: false,
            };
        }
        RowOutcome::Handled {
            changed: None,
            start_typing: false,
        }
    }
}
