//! Drawing of the player window: a table of the pieces with its headings, the rows Timbre and Sound,
//! the line that names what plays or why nothing can be heard, and the buttons. The chosen piece has the focus sign in the
//! first column and the playing one its own sign in the second, so both show without color.

use std::time::Duration;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::super::dialog::{self, BORDER_COLUMNS, Button, Geometry};
use super::super::help::close_button;
use super::key_line::{NEXT_KEY, PLAY_KEY, PREVIOUS_KEY, STOP_KEY, key_line, longest_key_line};
use super::rows::{self, RowAreas};
use super::table::{SIGN_COLUMNS, cells, clock, column_widths, headings, table_line, table_width};
use super::{Focus, PieceRow, PlayerButton, PlayerWindow};
use crate::action::{Nav, SettingsCommand};
use crate::audio::EQ_BANDS;
use crate::i18n::{t, tf};
use crate::layout::{InterfaceSize, Scale};
use crate::text::{pad_right, width as text_width};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::focus::marker;
use crate::widgets::footer::FooterMap;
use crate::widgets::scrollbar;

const STOPPED_KEY: &str = "settings.player.stopped";

const HEADING_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const NOTE_ROWS: u16 = 1;
const STATUS_ROWS: u16 = 1;
const KEY_LINE_ROWS: u16 = 1;
const SETTING_ROWS: u16 = 1;
/// Rows of the body that are not pieces when the custom equalizer sliders are collapsed.
const FIXED_BASE_ROWS: u16 =
    HEADING_ROWS + GAP_ROWS + 5 * SETTING_ROWS + NOTE_ROWS + STATUS_ROWS + KEY_LINE_ROWS;
const EQ_BAND_ROWS: u16 = EQ_BANDS as u16;
/// Rows of the box around the body: the border, the button row and the gap above it.
const FRAME_ROWS: u16 = 4;
/// Rows of the screen that stay free above and below the box.
const FREE_ROWS: u16 = 2;
/// Rows the list keeps when the library has no piece.
const MIN_LIST_ROWS: usize = 1;
/// Columns left and right of the texts inside the box.
const MARGIN_COLUMNS: u16 = 1;
/// Column between the lengths and the scroll bar, which stands in the right margin.
const BAR_GAP_COLUMNS: u16 = 1;
fn fixed_rows(show_bands: bool) -> u16 {
    if show_bands {
        FIXED_BASE_ROWS + EQ_BAND_ROWS
    } else {
        FIXED_BASE_ROWS
    }
}

/// How many of `total` pieces show at once in a window of `area`.
pub(super) fn shown_rows(total: usize, area: Rect, show_bands: bool) -> usize {
    let room = area
        .height
        .saturating_sub(FREE_ROWS + FRAME_ROWS + fixed_rows(show_bands));
    total.min(usize::from(room)).max(MIN_LIST_ROWS)
}

/// The rows of the pieces inside the body of the box.
pub(super) fn list_area(body: Rect, show_bands: bool) -> Rect {
    parts(body, show_bands).list
}

/// The setting rows inside the body of the box.
pub(super) fn row_areas(body: Rect, show_bands: bool) -> RowAreas {
    let parts = parts(body, show_bands);
    let margin = Margin::new(MARGIN_COLUMNS, 0);
    let bands = parts.bands.rows().map(|row| row.inner(margin)).collect();
    RowAreas {
        timbre: parts.timbre.inner(margin),
        sound: parts.sound.inner(margin),
        position: parts.position.inner(margin),
        speed: parts.speed.inner(margin),
        equalizer: parts.equalizer.inner(margin),
        bands,
    }
}

struct BodyParts {
    heading: Rect,
    list: Rect,
    timbre: Rect,
    sound: Rect,
    position: Rect,
    speed: Rect,
    equalizer: Rect,
    bands: Rect,
    note: Rect,
    status: Rect,
    keys: Rect,
}

fn parts(body: Rect, show_bands: bool) -> BodyParts {
    let band_height = if show_bands { EQ_BAND_ROWS } else { 0 };
    let [
        heading,
        list,
        _,
        timbre,
        sound,
        position,
        speed,
        equalizer,
        bands,
        note,
        status,
        keys,
    ] = Layout::vertical([
        Constraint::Length(HEADING_ROWS),
        Constraint::Fill(1),
        Constraint::Length(GAP_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(band_height),
        Constraint::Length(NOTE_ROWS),
        Constraint::Length(STATUS_ROWS),
        Constraint::Length(KEY_LINE_ROWS),
    ])
    .areas(body);
    BodyParts {
        heading,
        list,
        timbre,
        sound,
        position,
        speed,
        equalizer,
        bands,
        note,
        status,
        keys,
    }
}

fn not_picked_text(row: &PieceRow) -> Option<String> {
    let reason = row.not_picked?;
    Some(match reason.name {
        Some(name) => tf(reason.key, &[("name", &t(name))]),
        None => t(reason.key).into_owned(),
    })
}

fn note_text(state: &PlayerWindow) -> String {
    state
        .rows
        .get(state.chosen)
        .and_then(not_picked_text)
        .unwrap_or_default()
}

fn note_width(state: &PlayerWindow) -> usize {
    state
        .rows
        .iter()
        .filter_map(not_picked_text)
        .map(|line| text_width(&line))
        .max()
        .unwrap_or_default()
}

fn playing_text(row: &PieceRow, position: Duration) -> String {
    let piece = match row.group_key {
        Some(key) => format!("{} ({})", row.title, t(key)),
        None => row.title.clone(),
    };
    tf(
        "settings.player.playing",
        &[
            ("piece", &piece),
            ("time", &clock(position.min(row.length))),
            ("length", &clock(row.length)),
        ],
    )
}

fn status_text(state: &PlayerWindow) -> String {
    let playing = state.playing.as_ref().zip(
        state
            .playing_index()
            .and_then(|index| state.rows.get(index)),
    );
    match (playing, state.reason()) {
        (Some((now, row)), _) => playing_text(row, now.position),
        (None, Some(reason)) => t(reason).into_owned(),
        (None, None) => t(STOPPED_KEY).into_owned(),
    }
}

/// The widest line under the list, so that starting a piece never changes the box.
fn status_width(state: &PlayerWindow) -> usize {
    let reasons = state
        .rows
        .iter()
        .filter_map(|row| row.silence)
        .chain(state.silence)
        .map(|key| text_width(&t(key)));
    state
        .rows
        .iter()
        .map(|row| text_width(&playing_text(row, row.length)))
        .chain(reasons)
        .max()
        .unwrap_or_default()
        .max(text_width(&t(STOPPED_KEY)))
}

/// The word of the button that plays or stops, as wide as the longer of its two words, so that the
/// buttons keep their places.
fn toggle_word(playing: bool) -> String {
    let words = [PLAY_KEY, STOP_KEY].map(|key| t(key).into_owned());
    let width = words.iter().map(|word| text_width(word)).max().unwrap_or(0);
    pad_right(&words[usize::from(playing)], width)
}

fn shown_button(button: PlayerButton, playing: bool, focused: bool) -> Button {
    match button {
        PlayerButton::Previous => Button::with_key(Nav::Up, t(PREVIOUS_KEY), focused),
        PlayerButton::Toggle => {
            Button::with_key(SettingsCommand::Listen, toggle_word(playing), focused)
        }
        PlayerButton::Next => Button::with_key(Nav::Down, t(NEXT_KEY), focused),
        PlayerButton::Close => close_button(focused),
    }
}

fn buttons(state: &PlayerWindow) -> Vec<Button> {
    let playing = state.playing.is_some();
    PlayerButton::ALL
        .into_iter()
        .enumerate()
        .map(|(index, button)| shown_button(button, playing, state.focus == Focus::Button(index)))
        .collect()
}

/// The box of the window, centred in `area`: as wide as its widest line and as tall as the list,
/// which scrolls when the screen is too low for every piece.
pub(in crate::widgets::overlay) fn geometry_for(
    area: Rect,
    state: &PlayerWindow,
    size: InterfaceSize,
) -> Geometry {
    let buttons = buttons(state);
    let text = u16::try_from(
        table_width(&state.rows)
            .max(note_width(state))
            .max(status_width(state))
            .max(rows::row_width(state))
            .max(longest_key_line(state)),
    )
    .unwrap_or(u16::MAX);
    let content = text.saturating_add(2 * MARGIN_COLUMNS + BAR_GAP_COLUMNS);
    let row_width =
        |scale: &Scale| dialog::buttons_width(&buttons, scale.dialog) + 2 * MARGIN_COLUMNS;
    let resolved = size.fit(|scale| row_width(scale) + BORDER_COLUMNS <= area.width);
    let inner = content.max(row_width(resolved.scale()));
    let show_bands = state.shows_eq_bands();
    let rows = u16::try_from(shown_rows(state.rows.len(), area, show_bands)).unwrap_or(u16::MAX);
    dialog::boxed_for(
        area,
        inner.saturating_add(BORDER_COLUMNS).min(area.width),
        rows.saturating_add(fixed_rows(show_bands)),
        &buttons,
        resolved,
    )
}

fn signs(chosen: bool, playing: bool, ctx: &ViewCtx<'_>) -> String {
    let playing = if playing { ctx.glyphs.now_playing } else { " " };
    format!("{}{playing} ", marker(ctx, chosen))
}

fn row_style(state: &PlayerWindow, chosen: bool, playing: bool, ctx: &ViewCtx<'_>) -> Style {
    let style = if chosen && state.focus == Focus::List && !ctx.keys_covered {
        ctx.theme.focus()
    } else {
        ctx.theme.style(Token::Text, Token::Surface)
    };
    if playing {
        style.add_modifier(Modifier::BOLD)
    } else {
        style
    }
}

fn draw_list(frame: &mut Frame, list: Rect, state: &PlayerWindow, ctx: &ViewCtx<'_>) {
    let widths = column_widths(&state.rows);
    let no_group = if ctx.glyphs.unicode { "–" } else { "-" };
    let playing = state.playing_index();
    let metrics = state.metrics(frame.area());
    let rows = state.rows.iter().enumerate().skip(metrics.offset);
    let lines = list.inner(Margin::new(MARGIN_COLUMNS, 0)).rows();
    for ((index, row), line) in rows.zip(lines) {
        let (chosen, plays) = (index == state.chosen, playing == Some(index));
        let text = table_line(&signs(chosen, plays, ctx), &cells(row, no_group), &widths);
        let style = row_style(state, chosen, plays, ctx);
        frame.render_widget(Paragraph::new(Line::styled(text, style)), line);
    }
    scrollbar::draw(frame, scrollbar::track_of(list), metrics, ctx);
}

/// Draws the window over `area` and returns the mouse targets of its key line.
pub(in crate::widgets::overlay) fn draw(
    frame: &mut Frame,
    area: Rect,
    state: &PlayerWindow,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    let geometry = geometry_for(area, state, ctx.settings.interface_size);
    dialog::draw_box(frame, &geometry, &t("settings.row.player"), ctx);
    let show_bands = state.shows_eq_bands();
    let body = parts(geometry.body, show_bands);
    let margin = Margin::new(MARGIN_COLUMNS, 0);
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    let blank = " ".repeat(SIGN_COLUMNS);
    let titles = table_line(&blank, &headings(), &column_widths(&state.rows));
    frame.render_widget(
        Paragraph::new(Line::styled(titles, muted)),
        body.heading.inner(margin),
    );
    draw_list(frame, body.list, state, ctx);
    let areas = row_areas(geometry.body, show_bands);
    rows::draw(frame, &areas, state, ctx);
    frame.render_widget(
        Paragraph::new(Line::styled(note_text(state), muted)),
        body.note.inner(margin),
    );
    frame.render_widget(
        Paragraph::new(Line::styled(
            status_text(state),
            ctx.theme.style(Token::Text, Token::Surface),
        )),
        body.status.inner(margin),
    );
    dialog::draw_buttons(frame, &geometry, &buttons(state), ctx);
    key_line(state, state.focus).draw(frame, body.keys.inner(margin), Ground::Window, ctx)
}
