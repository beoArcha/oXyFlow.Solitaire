//! Equalizer preset row and five custom band sliders (`-12..=+12` dB each) inside the player
//! window. Every control works by keyboard and by mouse and renders clearly in both Unicode and
//! ASCII without relying on color alone.

use ratatui::Frame;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::{Focus, PlayerRequest, PlayerWindow, rows};
use crate::action::Nav;
use crate::audio::{EQ_BAND_LABELS, EQ_BANDS, EQ_MAX_DB, EQ_MIN_DB, EqualizerPreset, clamp_db};
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::settings::Step;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::focus::marker;
use crate::widgets::slider::Slider;

const EQ_LABEL_KEY: &str = "settings.player.equalizer";
/// One track column per decibel step from `-12` to `+12` (center index 12 is `0 dB`).
pub(super) const EQ_TRACK_WIDTH: usize = (EQ_MAX_DB - EQ_MIN_DB) as usize + 1;
const CENTER_INDEX: usize = (0 - EQ_MIN_DB) as usize;
const BAND_INDENT: &str = "  ";
const DB_VALUE_WIDTH: usize = 6;
const MIN_LEADER_COLUMNS: usize = 2;

pub(super) fn eq_label() -> String {
    t(EQ_LABEL_KEY).into_owned()
}

pub(super) fn preset_text(preset: EqualizerPreset) -> String {
    t(preset.label_key()).into_owned()
}

fn widest_preset_width() -> usize {
    EqualizerPreset::ALL
        .into_iter()
        .map(|preset| text_width(&preset_text(preset)))
        .max()
        .unwrap_or_default()
}

pub(super) fn format_db(db: i8) -> String {
    let clamped = clamp_db(db);
    if clamped == 0 {
        format!("{:>width$}", "0 dB", width = DB_VALUE_WIDTH)
    } else {
        format!("{clamped:+3} dB")
    }
}

/// Center-zero bipolar track so boosts and cuts are readable without color in Unicode and ASCII.
pub(super) fn bipolar_track_text(
    index: usize,
    width: usize,
    center_index: usize,
    active: bool,
    unicode: bool,
) -> String {
    if !active {
        let off = if unicode { '░' } else { ':' };
        let body: String = std::iter::repeat_n(off, width).collect();
        return format!("[{body}]");
    }
    let idx = index.min(width.saturating_sub(1));
    let (full, empty, center) = if unicode {
        ('▬', '─', '│')
    } else {
        ('#', '-', '|')
    };
    let (lo, hi) = (idx.min(center_index), idx.max(center_index));
    let mut body = String::with_capacity(width * 3);
    for col in 0..width {
        let ch = if idx == center_index && col == center_index {
            center
        } else if col == center_index || (idx != center_index && col >= lo && col <= hi) {
            full
        } else {
            empty
        };
        body.push(ch);
    }
    format!("[{body}]")
}

/// Center-zero bipolar track for an equalizer band in dB.
pub(super) fn band_track_text(db: i8, active: bool, unicode: bool) -> String {
    let idx = (clamp_db(db) - EQ_MIN_DB) as usize;
    bipolar_track_text(idx, EQ_TRACK_WIDTH, CENTER_INDEX, active, unicode)
}

fn widest_band_label() -> usize {
    EQ_BAND_LABELS
        .iter()
        .map(|label| text_width(BAND_INDENT) + text_width(label))
        .max()
        .unwrap_or_default()
}

fn band_line(mark: &str, band: usize, db: i8, active: bool, unicode: bool) -> String {
    let raw = EQ_BAND_LABELS[band];
    let label = format!("{BAND_INDENT}{raw}");
    let dots_len = widest_band_label().saturating_sub(text_width(&label)) + MIN_LEADER_COLUMNS;
    let dots = ".".repeat(dots_len);
    let track = band_track_text(db, active, unicode);
    let value = format_db(db);
    format!("{mark} {label} {dots} {track} {value}")
}

/// Widest text of the Equalizer preset row (across all presets so width stays fixed) and the five
/// band sliders.
pub(super) fn row_width(state: &PlayerWindow) -> usize {
    let preset_w = text_width(&rows::row_line(" ", &eq_label(), "")) + widest_preset_width();
    let sample_band = band_line(" ", 0, state.equalizer.bands[0], true, true);
    preset_w.max(text_width(&sample_band))
}

#[cfg(feature = "dev")]
pub(super) fn record_band(slider: &mut Slider, state: &PlayerWindow, band: usize, area: Rect) {
    let text = band_line(
        " ",
        band,
        state.equalizer.bands[band],
        state.available,
        true,
    );
    slider.record_track(&text, area);
}

pub(super) fn track_rect(text: &str, area: Rect) -> Rect {
    let Some(start) = text.find('[') else {
        return Rect::default();
    };
    let Some(end) = text[start + 1..].find(']').map(|at| start + 1 + at) else {
        return Rect::default();
    };
    let column = text_width(&text[..start]);
    let width = text_width(&text[start + 1..end]);
    let (Ok(column), Ok(width)) = (u16::try_from(column), u16::try_from(width)) else {
        return Rect::default();
    };
    Rect::new(
        area.x.saturating_add(column).saturating_add(1),
        area.y,
        width,
        1,
    )
    .intersection(area)
}

fn db_at(track: Rect, column: u16) -> i8 {
    if track.width <= 1 {
        return 0;
    }
    let offset = column.clamp(track.x, track.right().saturating_sub(1)) - track.x;
    let last = i32::from(track.width - 1);
    let span = i32::from(EQ_MAX_DB - EQ_MIN_DB);
    let scaled = (i32::from(offset) * span + last / 2) / last;
    clamp_db((i32::from(EQ_MIN_DB) + scaled) as i8)
}

fn band_mouse_value(slider: &mut Slider, track: Rect, event: &MouseEvent) -> Option<i8> {
    match event.kind {
        MouseEventKind::Down(MouseButton::Left) if contains(track, (event.column, event.row)) => {
            slider.mouse_value(event);
            Some(db_at(track, event.column))
        }
        MouseEventKind::Drag(MouseButton::Left) if slider.is_dragging() => {
            Some(db_at(track, event.column))
        }
        MouseEventKind::Up(MouseButton::Left) => {
            slider.clear_drag();
            None
        }
        _ => None,
    }
}

impl PlayerWindow {
    pub(super) fn shows_eq_bands(&self) -> bool {
        self.equalizer.preset == EqualizerPreset::Custom
    }

    pub(super) fn step_equalizer(&mut self, step: Step) {
        if !self.available {
            self.refused = true;
            return;
        }
        let next_preset = match step {
            Step::Next => self.equalizer.preset.next(),
            Step::Previous => self.equalizer.preset.previous(),
        };
        let mut next = self.equalizer;
        next.preset = next_preset;
        self.equalizer = next;
        if next_preset != EqualizerPreset::Custom && matches!(self.focus, Focus::EqBand(_)) {
            self.focus = Focus::Equalizer;
        }
        self.request = Some(PlayerRequest::Equalizer(next));
    }

    pub(super) fn set_eq_band(&mut self, band: usize, db: i8) {
        if !self.available {
            self.refused = true;
            return;
        }
        let next = self.equalizer.with_band(band, db);
        self.equalizer = next;
        self.request = Some(PlayerRequest::Equalizer(next));
    }

    pub(super) fn eq_key(&mut self, nav: Nav) -> bool {
        let step = match nav {
            Nav::Left => Step::Previous,
            Nav::Right | Nav::Select => Step::Next,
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
            | Nav::Rules => return false,
        };
        self.step_equalizer(step);
        true
    }

    pub(super) fn band_key(&mut self, band: usize, nav: Nav) -> bool {
        let current = self.equalizer.bands.get(band).copied().unwrap_or(0);
        let target = match nav {
            Nav::Left => current.saturating_sub(1),
            Nav::Right => current.saturating_add(1),
            Nav::Home => EQ_MIN_DB,
            Nav::End => EQ_MAX_DB,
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
        self.set_eq_band(band, clamp_db(target));
        true
    }

    pub(super) fn eq_mouse(&mut self, eq_area: Rect, bands: &[Rect], event: &MouseEvent) -> bool {
        if self.shows_eq_bands() {
            for (index, &area) in bands.iter().take(EQ_BANDS).enumerate() {
                if self.band_mouse(index, area, event) {
                    return true;
                }
            }
        }
        let Some(cell) = mouse::left_press(event) else {
            return false;
        };
        if !contains(eq_area, cell) {
            return false;
        }
        self.focus = Focus::Equalizer;
        self.step_equalizer(Step::Next);
        true
    }

    fn band_mouse(&mut self, band: usize, area: Rect, event: &MouseEvent) -> bool {
        let text = band_line(" ", band, self.equalizer.bands[band], self.available, true);
        let slider = &mut self.eq_sliders[band];
        slider.record_track(&text, area);
        let track = track_rect(&text, area);
        let was_dragging = slider.is_dragging();
        if !self.available {
            slider.clear_drag();
            if let Some(cell) = mouse::left_press(event)
                && contains(area, cell)
            {
                self.focus = Focus::EqBand(band);
                self.refused = true;
                return true;
            }
            return false;
        }
        if let Some(db) = band_mouse_value(slider, track, event) {
            self.focus = Focus::EqBand(band);
            self.set_eq_band(band, db);
            return true;
        }
        if was_dragging {
            return true;
        }
        if let Some(cell) = mouse::left_press(event)
            && contains(area, cell)
        {
            self.focus = Focus::EqBand(band);
            return true;
        }
        false
    }
}

pub(super) fn draw_eq_row(
    frame: &mut Frame,
    area: Rect,
    state: &PlayerWindow,
    style: Style,
    ctx: &ViewCtx<'_>,
) {
    let focused = state.focus == Focus::Equalizer;
    let value = preset_text(state.equalizer.preset);
    let text = rows::row_line(marker(ctx, focused), &eq_label(), &value);
    frame.render_widget(Paragraph::new(Line::styled(text, style)), area);
}

pub(super) fn draw_bands(
    frame: &mut Frame,
    bands: &[Rect],
    state: &PlayerWindow,
    ctx: &ViewCtx<'_>,
) {
    if !state.shows_eq_bands() {
        return;
    }
    for (index, &area) in bands.iter().take(EQ_BANDS).enumerate() {
        let focused = state.focus == Focus::EqBand(index);
        let style = if focused && !ctx.keys_covered {
            ctx.theme.focus()
        } else if state.available {
            ctx.theme.style(Token::Text, Token::Surface)
        } else {
            ctx.theme.style(Token::TextMuted, Token::Surface)
        };
        let text = band_line(
            marker(ctx, focused),
            index,
            state.equalizer.bands[index],
            state.available,
            ctx.glyphs.unicode,
        );
        let spans = styled_band_line(&text, style, focused, state.available, ctx);
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
    }
}

pub(super) fn styled_band_line<'a>(
    text: &'a str,
    row_style: Style,
    focused: bool,
    live: bool,
    ctx: &ViewCtx<'_>,
) -> Vec<ratatui::text::Span<'a>> {
    use ratatui::text::Span;
    let Some(open) = text.find('[') else {
        return vec![Span::styled(text, row_style)];
    };
    let Some(rel_close) = text[open + 1..].find(']') else {
        return vec![Span::styled(text, row_style)];
    };
    let close = open + 1 + rel_close;
    let (track_bg, fill_fg, empty_fg) = if focused && !ctx.keys_covered {
        let fill = if live { Token::Text } else { Token::TextMuted };
        (Token::Surface, fill, Token::Border)
    } else if live {
        (Token::Surface, Token::Accent, Token::TextMuted)
    } else {
        return vec![Span::styled(text, row_style)];
    };
    let fill_style = ctx.theme.style(fill_fg, track_bg);
    let empty_style = ctx.theme.style(empty_fg, track_bg);
    let mut spans = vec![Span::styled(&text[..open], row_style)];
    if focused && !ctx.keys_covered {
        spans.push(Span::styled(&text[open..=open], empty_style));
    } else {
        spans.push(Span::styled(&text[open..=open], row_style));
    }
    let inner = &text[open + 1..close];
    let mut run_start = 0;
    let mut run_filled: Option<bool> = None;
    for (byte_idx, ch) in inner.char_indices() {
        let is_filled = matches!(ch, '▬' | '#' | '│' | '|');
        if run_filled != Some(is_filled) {
            if let Some(prev) = run_filled {
                spans.push(Span::styled(
                    &inner[run_start..byte_idx],
                    if prev { fill_style } else { empty_style },
                ));
            }
            run_start = byte_idx;
            run_filled = Some(is_filled);
        }
    }
    if let Some(prev) = run_filled {
        spans.push(Span::styled(
            &inner[run_start..],
            if prev { fill_style } else { empty_style },
        ));
    }
    if focused && !ctx.keys_covered {
        spans.push(Span::styled(&text[close..=close], empty_style));
    } else {
        spans.push(Span::styled(&text[close..=close], row_style));
    }
    spans.push(Span::styled(&text[close + 1..], row_style));
    spans
}

#[cfg(test)]
#[path = "eq_tests.rs"]
mod tests;
