//! A combined sound row: On/Off switch, slider track and percentage. Shared by Settings and
//! Quick options so keyboard, mouse and formatting rules stay in one place.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, MouseEvent};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::action::Nav;
use crate::audio::ChannelSettings;
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::settings::{VALUE_OFF_KEY, VALUE_ON_KEY};
use crate::text::{columns_of, pad_right, width as text_width};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::slider::{self, STEP, Slider, TRACK_WIDTH};

const SWITCH_GAP: &str = "  ";
/// Columns of the gap between the switch word and the track.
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
    switch_start: u16,
    switch_end: u16,
    percent_start: u16,
    percent_end: u16,
}

fn switch_word_width() -> usize {
    text_width(&t(VALUE_ON_KEY)).max(text_width(&t(VALUE_OFF_KEY)))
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
    let on = t(VALUE_ON_KEY);
    let off = t(VALUE_OFF_KEY);
    let word_width = switch_word_width();
    let word = if value.enabled { &*on } else { &*off };
    let padded_word = pad_right(word, word_width);
    let level = value.level.min(100);
    let track = slider::track_text(track_width, level, value.enabled, unicode);
    let tail = match typed {
        Some(text) => format!("[{text}_]"),
        None => format!("{level:3}%"),
    };
    format!("{padded_word}{SWITCH_GAP}{track} {tail}")
}

/// Steps a sound row by 5% when on, switches it on at its remembered level on Right when off,
/// and leaves it muted on Left when off.
pub fn step_value(current: ChannelSettings, forward: bool) -> ChannelSettings {
    let level = current.level.min(100);
    if !current.enabled {
        return ChannelSettings {
            enabled: forward,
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
    action: Option<Nav>,
    current: ChannelSettings,
    allow_typing: bool,
) -> KeyOutcome {
    handle_key_with_ends(key, action, current, allow_typing, true)
}

pub fn handle_key_with_ends(
    key: &KeyEvent,
    action: Option<Nav>,
    current: ChannelSettings,
    allow_typing: bool,
    allow_ends: bool,
) -> KeyOutcome {
    let current = current.clamped();
    if allow_typing
        && let KeyCode::Char(c) = key.code
        && c.is_ascii_digit()
    {
        return KeyOutcome::StartTyping(c.to_string());
    }
    let next = match key.code {
        KeyCode::Home if allow_ends => Some(ChannelSettings {
            enabled: true,
            level: 0,
        }),
        KeyCode::End if allow_ends => Some(ChannelSettings {
            enabled: true,
            level: 100,
        }),
        _ => match action {
            Some(Nav::Select) => Some(ChannelSettings {
                enabled: !current.enabled,
                level: current.level,
            }),
            Some(Nav::Left) => Some(step_value(current, false)),
            Some(Nav::Right) => Some(step_value(current, true)),
            Some(
                Nav::Up
                | Nav::Down
                | Nav::FocusNext
                | Nav::FocusPrevious
                | Nav::Back
                | Nav::PageUp
                | Nav::PageDown
                | Nav::Home
                | Nav::End
                | Nav::Quit
                | Nav::ForceQuit
                | Nav::Help
                | Nav::Rules,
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

/// The styles of the parts of a track.
#[derive(Debug, Clone, Copy)]
struct TrackStyle {
    brackets: Style,
    filled: Style,
    empty: Style,
}

/// The styles of the track in a row drawn in `style`; `live` says that the row can be used now.
///
/// On the focus bar the whole track, brackets included, stands on `Surface`, so it reads as a slot
/// set into the bar. The brackets belong to the slot because in the monochrome color vision the
/// filled part has nearly the color of the bar: their two cells keep it apart from the bar.
fn track_style(style: Style, live: bool, ctx: &ViewCtx<'_>) -> TrackStyle {
    let on_surface = |token| ctx.theme.style(token, Token::Surface);
    if style == ctx.theme.focus() {
        let line = on_surface(Token::Border);
        return TrackStyle {
            brackets: line,
            filled: on_surface(if live { Token::Text } else { Token::TextMuted }),
            empty: line,
        };
    }
    TrackStyle {
        brackets: style,
        filled: if live {
            on_surface(Token::Accent)
        } else {
            style
        },
        empty: style,
    }
}

/// Draws the row `text` in `style`; `live` says that the row can be used now.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    text: &str,
    style: Style,
    live: bool,
    ctx: &ViewCtx<'_>,
) {
    let line = styled_line(text, style, track_style(style, live, ctx));
    frame.render_widget(Paragraph::new(line), area);
}

fn styled_line(text: &str, style: Style, track: TrackStyle) -> Line<'static> {
    let parts = text.split_once('[').and_then(|(label, rest)| {
        let (cells, tail) = rest.split_once(']')?;
        Some((label, cells, tail))
    });
    let Some((label, cells, tail)) = parts else {
        return Line::styled(text.to_owned(), style);
    };
    let empty = cells.trim_start_matches(['▬', '#']);
    let filled = &cells[..cells.len() - empty.len()];
    Line::from(vec![
        Span::styled(label.to_owned(), style),
        Span::styled("[", track.brackets),
        Span::styled(filled.to_owned(), track.filled),
        Span::styled(empty.to_owned(), track.empty),
        Span::styled("]", track.brackets),
        Span::styled(tail.to_owned(), style),
    ])
}

impl SoundRow {
    pub fn clear(&mut self) {
        self.slider.clear_track();
        self.forget_row();
    }

    fn forget_row(&mut self) {
        self.row = Rect::default();
        self.switch_start = 0;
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
        let open_col = columns_of(&text[..open]);
        let close_col = columns_of(&text[..close]);
        let switch_end_col = open_col.saturating_sub(SWITCH_GAP_COLS);
        let word_cols = u16::try_from(switch_word_width()).unwrap_or(u16::MAX);
        self.switch_start = area
            .x
            .saturating_add(switch_end_col.saturating_sub(word_cols));
        self.switch_end = area.x.saturating_add(switch_end_col);
        let after = &text[close + 1..];
        if let Some(pct_rel) = after.find('%') {
            let pct_cols = columns_of(&after[..=pct_rel]);
            self.percent_start = area.x.saturating_add(close_col).saturating_add(2);
            self.percent_end = area
                .x
                .saturating_add(close_col)
                .saturating_add(1)
                .saturating_add(pct_cols);
        }
    }

    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        text: &str,
        style: Style,
        live: bool,
        ctx: &ViewCtx<'_>,
    ) {
        self.record(text, area);
        draw(frame, area, text, style, live, ctx);
    }

    /// Names the parts of the row that react to a click: the track `id`, the switch and, where a
    /// percentage can be typed, the percentage.
    #[cfg(feature = "dev")]
    pub(crate) fn dev_regions(
        &self,
        id: &str,
        allow_typing: bool,
        regions: &mut crate::click_targets::Regions,
    ) {
        let part = |from: u16, to: u16| {
            let columns = Rect::new(from, self.row.y, to.saturating_sub(from), self.row.height);
            columns.intersection(self.row)
        };
        regions.slider(id, self.slider.track());
        if allow_typing {
            let percent = part(self.percent_start, self.percent_end);
            regions.button(format!("{id}.percent"), percent);
        }
        regions.button(
            format!("{id}.switch"),
            part(self.switch_start, self.switch_end),
        );
        regions.cover(self.row);
    }

    pub fn handle_mouse(
        &mut self,
        event: &MouseEvent,
        current: ChannelSettings,
        allow_typing: bool,
    ) -> RowOutcome {
        self.handle_mouse_opts(event, current, allow_typing, true)
    }

    pub fn handle_mouse_opts(
        &mut self,
        event: &MouseEvent,
        current: ChannelSettings,
        allow_typing: bool,
        label_toggles: bool,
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
        let on_switch = if label_toggles {
            cell.0 < self.switch_end
        } else {
            cell.0 >= self.switch_start && cell.0 < self.switch_end
        };
        if on_switch {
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

#[cfg(test)]
mod tests;
