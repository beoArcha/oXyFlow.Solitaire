//! Drawing the statistics screen and remembering where its rows and buttons are for the mouse.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::format::{
    LONGEST_STREAK_MIN_WIDTH, RESULT_COLUMN, WINNABLE_TEXT_MIN_WIDTH, history_columns,
    history_header, legend_line, result_token, summary_lines,
};
use super::time;
use super::{
    BUTTON_GAP, Button, FIXED_ROWS, FOOTER_ROWS, GAP_ROWS, HEADER_ROWS, HEADING_ROWS, LEGEND_ROWS,
    MARKER_COLUMNS, MIN_LIST_ROWS, SCROLLBAR_COLUMNS, SCROLLBAR_GAP_COLUMNS, STATUS_ROWS,
    StatsScreen, Stop, TITLE_ROWS,
};
use crate::action::{Nav, StatsCommand};
use crate::i18n::{t, tf};
use crate::text::columns_of as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::heading::{draw_screen_title, draw_section};
use crate::widgets::controls::keys::{BUTTONS_KEY, CHOOSE_KEY, KeyLine};
use crate::widgets::controls::{Ground, button};
use crate::widgets::focus::marker;
use crate::widgets::scrollbar::{self, Metrics};

/// Columns between the heading of the history and the position in it.
const HEADING_GAP_COLUMNS: u16 = 1;

pub(super) fn centered(frame: &mut Frame, area: Rect, text: String, style: Style) {
    frame.render_widget(
        Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
        area,
    );
}

fn block_x(area: Rect, width: u16) -> u16 {
    area.x + area.width.saturating_sub(width) / 2
}

/// One history row: its marker, then the cells; the result cell takes its own style.
fn row_line(marker_text: &str, cells: &[String], plain: Style, result: Style) -> Line<'static> {
    let mut spans = vec![Span::styled(format!("{marker_text} "), plain)];
    for (column, cell) in cells.iter().enumerate() {
        if column > 0 {
            spans.push(Span::styled(" ", plain));
        }
        let style = if column == RESULT_COLUMN {
            result
        } else {
            plain
        };
        spans.push(Span::styled(cell.clone(), style));
    }
    Line::from(spans)
}

/// The keys of the statistics that no button names. When they do not fit, the moving hint goes
/// first and the Tab hint second; both are listed in the help window.
fn key_line(records: usize, stop: Stop) -> KeyLine {
    let mut line = KeyLine::default();
    if records > 1 {
        line = line.several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY));
    }
    line = line.one(Nav::FocusNext, &t(BUTTONS_KEY)).may_drop();
    let pressed = match stop {
        Stop::Button(button) => Some(button),
        Stop::List => (records > 0).then_some(Button::Replay),
    };
    if let Some(button) = pressed {
        line = line.one(Nav::Select, &word(button));
    }
    line.one(Nav::Help, &t(Nav::Help.label_key()))
}

fn word(button: Button) -> String {
    let key = match button {
        Button::Replay => "stats.button.replay",
        Button::Copy => "stats.button.copy",
        Button::Check => "stats.button.check",
        Button::CheckAll => "stats.button.check_all",
        Button::Back => "stats.button.back",
    };
    t(key).into_owned()
}

/// The button with the key that works without the focus. Play again has none: Enter plays the
/// chosen game only while the list has the focus, so the key line names it.
pub(super) fn shown_button(button: Button) -> button::Button {
    let word = word(button);
    match button {
        Button::Replay => button::Button::new(word),
        Button::Copy => button::Button::with_key(StatsCommand::CopySeed, word),
        Button::Check => button::Button::with_key(StatsCommand::CheckWinnable, word),
        Button::CheckAll => button::Button::with_key(StatsCommand::CheckAllWinnable, word),
        Button::Back => button::Button::with_key(Nav::Back, word),
    }
}

impl StatsScreen {
    /// The buttons with their keys, in the order Tab visits them.
    fn shown_buttons(&self) -> Vec<(Button, button::Button)> {
        let visible = self.visible_buttons().into_iter();
        visible.map(|id| (id, shown_button(id))).collect()
    }

    /// Whether the focus shows its place without the reverse video, because a window has the keys.
    fn focus_waits(&self, ctx: &ViewCtx<'_>) -> bool {
        self.other_pane_focused || ctx.keys_covered
    }

    fn summary_height(&self, screen: u16) -> u16 {
        if self.summaries.is_empty() {
            return 0;
        }
        let rows = u16::try_from(self.summaries.len() + 1).unwrap_or(u16::MAX);
        rows.min(screen.saturating_sub(FIXED_ROWS + MIN_LIST_ROWS))
    }

    /// Draws the title, the summary, the history, the buttons, the status line and the key line.
    pub fn draw(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        self.sync_work(ctx.now, ctx.glyphs.unicode, ctx.settings.reduced_motion);
        let buttons = self.shown_buttons();
        let widths: Vec<u16> = buttons.iter().map(|(_, button)| button.width()).collect();
        let button_rows = button::split_rows(&widths, BUTTON_GAP, area.width);
        let button_height = u16::try_from(button_rows.len()).unwrap_or(1);
        let summary_rows = self.summary_height(area.height);
        let fixed_rows = FIXED_ROWS + summary_rows + button_height.saturating_sub(1);
        let available = area.height.saturating_sub(fixed_rows);
        let wanted = if self.records.is_empty() {
            1
        } else {
            u16::try_from(self.records.len())
                .unwrap_or(u16::MAX)
                .min(available)
        };
        let mut spare = available.saturating_sub(wanted);
        let note_shown =
            !self.records.is_empty() && self.records.iter().any(|record| record.outcome.is_none());
        let mut note_gap = 0;
        if note_shown && spare > 0 {
            note_gap = GAP_ROWS;
            spare = spare.saturating_sub(GAP_ROWS);
        }
        let mut legend_gap = 0;
        if !self.records.is_empty() && spare > 0 {
            legend_gap = GAP_ROWS;
            spare = spare.saturating_sub(GAP_ROWS);
        }
        let mut buttons_gap = 0;
        if !self.records.is_empty() && spare > 0 {
            buttons_gap = GAP_ROWS;
            spare = spare.saturating_sub(GAP_ROWS);
        }
        let [
            title_area,
            _,
            _,
            summary_area,
            note_area,
            _,
            heading_area,
            header_area,
            list_area,
            _,
            legend_area,
            _,
            buttons_area,
            status_area,
            _,
            footer_area,
        ] = Layout::vertical([
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(spare / 2),
            Constraint::Length(summary_rows),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(note_gap),
            Constraint::Length(HEADING_ROWS),
            Constraint::Length(HEADER_ROWS),
            Constraint::Length(wanted),
            Constraint::Length(legend_gap),
            Constraint::Length(LEGEND_ROWS),
            Constraint::Length(buttons_gap),
            Constraint::Length(button_height),
            Constraint::Length(STATUS_ROWS),
            Constraint::Fill(1),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);
        draw_screen_title(frame, title_area, &t("stats.title"), ctx);
        self.rows.clear();
        if self.records.is_empty() {
            self.draw_empty(frame, list_area, ctx);
        } else {
            if summary_area.height > 0 {
                self.draw_summary(frame, summary_area, ctx);
            }
            self.draw_note(frame, note_area, ctx);
            self.draw_history(frame, [heading_area, header_area, list_area], ctx);
            self.draw_legend(frame, legend_area, ctx);
        }
        let places = button::place(buttons_area, &button_rows, BUTTON_GAP);
        self.draw_buttons(frame, buttons.into_iter().zip(places), ctx);
        self.draw_status(frame, status_area, ctx);
        self.footer =
            key_line(self.records.len(), self.stop).draw(frame, footer_area, Ground::Screen, ctx);
        #[cfg(feature = "dev")]
        crate::trace::record(
            crate::trace::TraceEntry::new(
                crate::trace::TraceRole::Pane,
                area,
                area.width,
                !self.other_pane_focused
                    && (matches!(self.stop, Stop::Button(_)) || !self.records.is_empty()),
            )
            .with_tag("stats"),
        );
    }

    fn draw_empty(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let (key, token) = if self.load_failed {
            ("stats.load_failed", Token::Error)
        } else {
            ("stats.empty", Token::Text)
        };
        let style = ctx.theme.style(token, Token::Background);
        centered(
            frame,
            Rect { height: 1, ..area },
            t(key).into_owned(),
            style,
        );
    }

    fn draw_summary(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let with_longest = area.width >= LONGEST_STREAK_MIN_WIDTH;
        let lines = summary_lines(&self.summaries, self.show_modes, with_longest);
        let width = lines.first().map_or(0, |line| text_width(line));
        let x = block_x(area, width);
        for (offset, line) in lines.into_iter().take(usize::from(area.height)).enumerate() {
            let Ok(row) = u16::try_from(offset) else {
                break;
            };
            let style = if offset == 0 {
                ctx.theme.style(Token::TextMuted, Token::Background)
            } else {
                ctx.theme.base()
            };
            let cell = Rect::new(x, area.y + row, width.min(area.width), 1);
            frame.render_widget(Paragraph::new(Line::styled(line, style)), cell);
        }
    }

    fn draw_history(&mut self, frame: &mut Frame, areas: [Rect; 3], ctx: &ViewCtx<'_>) {
        let [heading_area, header_area, list_area] = areas;
        let zone = self.zone;
        let position = tf(
            "stats.position",
            &[
                ("current", &(self.list.selected() + 1).to_string()),
                ("total", &self.records.len().to_string()),
            ],
        );
        let short = list_area.width < WINNABLE_TEXT_MIN_WIDTH;
        let header = history_header(ctx.glyphs, short);
        let content = text_width(&header) + MARKER_COLUMNS;
        let gap = if content + SCROLLBAR_GAP_COLUMNS + SCROLLBAR_COLUMNS > list_area.width {
            0
        } else {
            SCROLLBAR_GAP_COLUMNS
        };
        let width = content + gap + SCROLLBAR_COLUMNS;
        let x = block_x(list_area, width);
        let header_cell = Rect::new(x, header_area.y, width.min(header_area.width), 1);
        let muted = ctx.theme.style(Token::TextMuted, Token::Background);
        let heading_row = Rect::new(
            x + MARKER_COLUMNS,
            heading_area.y,
            content.saturating_sub(MARKER_COLUMNS),
            heading_area.height,
        )
        .intersection(heading_area);
        let [heading_cell, _, position_cell] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(HEADING_GAP_COLUMNS),
            Constraint::Length(text_width(&position)),
        ])
        .areas(heading_row);
        frame.render_widget(Paragraph::new(Line::styled(position, muted)), position_cell);
        let heading = t(time::heading_key(self.zone));
        draw_section(frame, heading_cell, &heading, Ground::Screen, ctx);
        let lead = " ".repeat(usize::from(MARKER_COLUMNS));
        let trail = " ".repeat(usize::from(gap + SCROLLBAR_COLUMNS));
        let header_line = Line::styled(format!("{lead}{header}{trail}"), muted);
        frame.render_widget(Paragraph::new(header_line), header_cell);
        self.track = Rect::new(
            x + width.saturating_sub(SCROLLBAR_COLUMNS),
            list_area.y,
            SCROLLBAR_COLUMNS,
            list_area.height,
        );
        let window = self
            .list
            .visible(usize::from(list_area.height), self.records.len());
        let list_focused = self.stop == Stop::List;
        let row_width = width.saturating_sub(SCROLLBAR_COLUMNS).min(list_area.width);
        for (offset, index) in window.enumerate() {
            let (Some(record), Ok(row)) = (self.records.get(index), u16::try_from(offset)) else {
                break;
            };
            let selected = index == self.list.selected();
            let focused = list_focused && selected;
            let (plain, result) = if focused && !self.focus_waits(ctx) {
                (ctx.theme.focus(), ctx.theme.focus())
            } else if focused {
                let muted = ctx.theme.style(Token::TextMuted, Token::Background);
                (muted, muted)
            } else {
                (
                    ctx.theme.base(),
                    ctx.theme
                        .style(result_token(record.outcome), Token::Background),
                )
            };
            let cell = Rect::new(x, list_area.y + row, row_width, 1);
            let cells = history_columns(record, ctx.glyphs, short, zone);
            let mark = if selected && !list_focused {
                ctx.glyphs.selected
            } else {
                marker(ctx, focused)
            };
            let line = row_line(mark, &cells, plain, result);
            frame.render_widget(Paragraph::new(line), cell);
            self.rows.push((index, cell));
        }
        let metrics = Metrics {
            total: self.records.len(),
            view: usize::from(list_area.height),
            offset: self.list.offset(),
        };
        scrollbar::draw(frame, self.track, metrics, ctx);
    }

    fn draw_note(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        if area.height == 0 || !self.records.iter().any(|record| record.outcome.is_none()) {
            return;
        }
        let style = ctx.theme.style(Token::TextMuted, Token::Background);
        centered(frame, area, t("stats.position_note").into_owned(), style);
    }

    fn draw_legend(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        if area.height == 0 {
            return;
        }
        let text = legend_line(ctx.glyphs);
        let style = ctx.theme.style(Token::TextMuted, Token::Background);
        centered(frame, area, text, style);
    }

    fn draw_buttons(
        &mut self,
        frame: &mut Frame,
        placed: impl Iterator<Item = ((Button, button::Button), Rect)>,
        ctx: &ViewCtx<'_>,
    ) {
        self.buttons.clear();
        for ((id, button), rect) in placed {
            let focus = button::Focus::given(self.stop == Stop::Button(id));
            button.draw(frame, rect, focus, Ground::Screen, ctx);
            self.buttons.push((id, rect));
        }
    }
}
