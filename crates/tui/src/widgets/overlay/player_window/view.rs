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
use super::table::{SIGN_COLUMNS, cells, clock, column_widths, headings, table_line, table_width};
use super::{Focus, PieceRow, PlayerButton, PlayerWindow, key_line, rows};
use crate::action::{Nav, SettingsCommand};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::layout::InterfaceSize;
use crate::screens::ViewCtx;
use crate::screens::focus::marker;
use crate::theme::Token;
use crate::widgets::scrollbar;
use crate::widgets::text::{pad_right, width as text_width};

const HEADING_ROWS: u16 = 1;
const GAP_ROWS: u16 = 1;
const STATUS_ROWS: u16 = 1;
const KEY_LINE_ROWS: u16 = 1;
const SETTING_ROWS: u16 = 1;
/// Rows of the body that are not pieces.
const FIXED_ROWS: u16 =
    HEADING_ROWS + GAP_ROWS + 2 * SETTING_ROWS + GAP_ROWS + STATUS_ROWS + KEY_LINE_ROWS;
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
/// How many of `total` pieces show at once in a window of `area`.
pub(super) fn shown_rows(total: usize, area: Rect) -> usize {
    let room = area
        .height
        .saturating_sub(FREE_ROWS + FRAME_ROWS + FIXED_ROWS);
    total.min(usize::from(room)).max(MIN_LIST_ROWS)
}

/// The rows of the pieces inside the body of the box.
pub(super) fn list_area(body: Rect) -> Rect {
    let [_, list, ..] = parts(body);
    list
}

/// The rows Timbre and Sound inside the body of the box.
pub(super) fn row_areas(body: Rect) -> (Rect, Rect) {
    let [_, _, _, timbre, sound, ..] = parts(body);
    let margin = Margin::new(MARGIN_COLUMNS, 0);
    (timbre.inner(margin), sound.inner(margin))
}

fn parts(body: Rect) -> [Rect; 8] {
    Layout::vertical([
        Constraint::Length(HEADING_ROWS),
        Constraint::Fill(1),
        Constraint::Length(GAP_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(SETTING_ROWS),
        Constraint::Length(GAP_ROWS),
        Constraint::Length(STATUS_ROWS),
        Constraint::Length(KEY_LINE_ROWS),
    ])
    .areas(body)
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
        (None, None) => t("settings.player.stopped").into_owned(),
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
        .max(text_width(&t("settings.player.stopped")))
}

fn keyed(label: &str, key: &str) -> String {
    tf("board.options.button", &[("label", label), ("key", key)])
}

/// The label of the button that plays or stops, as wide as the longer of its two words, so that
/// the buttons keep their places.
fn toggle_label(playing: bool) -> String {
    let words = ["settings.player.play", "settings.footer.stop"].map(|key| t(key).into_owned());
    let width = words.iter().map(|word| text_width(word)).max().unwrap_or(0);
    let key = primary_key(SettingsCommand::Listen).unwrap_or_default();
    let label = keyed(&words[usize::from(playing)], &key);
    let wanted = width + text_width(&keyed("", &key));
    pad_right(&label, wanted)
}

fn button_label(button: PlayerButton, playing: bool) -> String {
    match button {
        PlayerButton::Previous => {
            let key = primary_key(Nav::Up).unwrap_or_default();
            keyed(&t("settings.player.previous"), &key)
        }
        PlayerButton::Toggle => toggle_label(playing),
        PlayerButton::Next => {
            let key = primary_key(Nav::Down).unwrap_or_default();
            keyed(&t("settings.player.next"), &key)
        }
        PlayerButton::Close => {
            let key = primary_key(Nav::Back).unwrap_or_default();
            tf("help.rules.close", &[("key", &key)])
        }
    }
}

fn buttons(state: &PlayerWindow) -> Vec<Button> {
    PlayerButton::ALL
        .into_iter()
        .enumerate()
        .map(|(index, button)| Button {
            label: button_label(button, state.playing.is_some()),
            focused: state.focus == Focus::Button(index),
        })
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
            .max(status_width(state))
            .max(rows::row_width(state))
            .max(key_line::width(state)),
    )
    .unwrap_or(u16::MAX);
    let content = text.saturating_add(2 * MARGIN_COLUMNS + BAR_GAP_COLUMNS);
    let resolved = size
        .fit(|scale| dialog::buttons_width(&buttons, scale.dialog) + BORDER_COLUMNS <= area.width);
    let inner = content.max(dialog::buttons_width(&buttons, resolved.scale().dialog));
    let rows = u16::try_from(shown_rows(state.rows.len(), area)).unwrap_or(u16::MAX);
    dialog::boxed_for(
        area,
        inner.saturating_add(BORDER_COLUMNS).min(area.width),
        rows.saturating_add(FIXED_ROWS),
        &buttons,
        resolved,
    )
}

fn signs(chosen: bool, playing: bool, ctx: &ViewCtx<'_>) -> String {
    let playing = if playing { ctx.glyphs.listen_stop } else { " " };
    format!("{}{playing} ", marker(ctx, chosen))
}

fn row_style(state: &PlayerWindow, chosen: bool, playing: bool, ctx: &ViewCtx<'_>) -> Style {
    let style = if chosen && state.focus == Focus::List {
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

/// Draws the window over `area`.
pub(in crate::widgets::overlay) fn draw(
    frame: &mut Frame,
    area: Rect,
    state: &PlayerWindow,
    ctx: &ViewCtx<'_>,
) {
    let geometry = geometry_for(area, state, ctx.settings.interface_size);
    dialog::draw_box(frame, &geometry, &t("settings.row.player"), ctx);
    let [heading, list, .., status, keys] = parts(geometry.body);
    let margin = Margin::new(MARGIN_COLUMNS, 0);
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    let blank = " ".repeat(SIGN_COLUMNS);
    let titles = table_line(&blank, &headings(), &column_widths(&state.rows));
    frame.render_widget(
        Paragraph::new(Line::styled(titles, muted)),
        heading.inner(margin),
    );
    draw_list(frame, list, state, ctx);
    let (timbre, sound) = row_areas(geometry.body);
    rows::draw(frame, timbre, sound, state, ctx);
    frame.render_widget(
        Paragraph::new(Line::styled(
            status_text(state),
            ctx.theme.style(Token::Text, Token::Surface),
        )),
        status.inner(margin),
    );
    key_line::draw(frame, keys.inner(margin), state, ctx);
    dialog::draw_buttons(frame, &geometry, &buttons(state), ctx);
}
