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
    BUTTON_GAP, BUTTONS_ROWS, Button, FIXED_ROWS, FOOTER_ROWS, GAP_ROWS, HEADER_ROWS, HEADING_ROWS,
    LEGEND_ROWS, MARKER_COLUMNS, MIN_LIST_ROWS, SCROLLBAR_COLUMNS, SCROLLBAR_GAP_COLUMNS,
    SEGMENT_GAP, STATUS_ROWS, StatsScreen, Stop, TITLE_ROWS,
};
use crate::action::{Action, Nav, StatsCommand};
use crate::i18n::{t, t_keys, tf};
use crate::screens::ViewCtx;
use crate::text::columns_of as text_width;
use crate::theme::Token;
use crate::widgets::focus::{button_style, marker};
use crate::widgets::footer::{self, Segment};
use crate::widgets::scrollbar::{self, Metrics};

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

/// The key line of the statistics footer: the moving hint, the Tab hint, the action buttons,
/// Esc and Help. Enter is named after what it does at `stop`. When the whole row does not fit in `width` columns, the moving hint goes first and
/// the Tab hint second; the buttons always stay, and the keys of the hints are listed in the help
/// window that the last button opens.
fn key_line(has_records: bool, stop: Stop, width: u16) -> Vec<Segment> {
    let mut entries: Vec<Segment> = Vec::new();
    let mut droppable = 0;
    if has_records {
        entries.push(Segment::plain(t_keys("stats.footer_list")));
        droppable += 1;
    }
    if let Some(tab) = footer::key_button(Nav::FocusNext, "stats.footer_focus") {
        entries.push(tab);
        droppable += 1;
    }
    if (has_records || stop != Stop::List)
        && let Some(enter) = footer::key_button(Nav::Select, enter_label(stop))
    {
        entries.push(enter);
    }
    if has_records {
        for (action, label) in [
            (Action::Stats(StatsCommand::CopySeed), "stats.footer_copy"),
            (
                Action::Stats(StatsCommand::CheckWinnable),
                "stats.footer_check",
            ),
            (
                Action::Stats(StatsCommand::CheckAllWinnable),
                "stats.footer_check_all",
            ),
        ] {
            if let Some(segment) = footer::key_button(action, label) {
                entries.push(segment);
            }
        }
    }
    if let Some(back) = footer::key_button(Nav::Back, "stats.footer_back") {
        entries.push(back);
    }
    if let Some(help) = footer::key_button(Nav::Help, "help.action.help") {
        entries.push(help);
    }
    footer::fit_row(entries, droppable, width, SEGMENT_GAP)
}

const fn enter_label(stop: Stop) -> &'static str {
    match stop {
        Stop::List | Stop::Button(Button::Replay) => "stats.footer_replay",
        Stop::Button(Button::Copy) => "stats.footer_copy",
        Stop::Button(Button::Check) => "stats.footer_check",
        Stop::Button(Button::CheckAll) => "stats.footer_check_all",
        Stop::Button(Button::Back) => "stats.footer_back",
    }
}

fn button_label(button: Button) -> String {
    let key = match button {
        Button::Replay => "stats.button.replay",
        Button::Copy => "stats.button.copy",
        Button::Check => "stats.button.check",
        Button::CheckAll => "stats.button.check_all",
        Button::Back => "stats.button.back",
    };
    t(key).into_owned()
}

impl StatsScreen {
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
        let [
            title_area,
            _,
            summary_area,
            _,
            heading_area,
            header_area,
            list_area,
            legend_area,
            buttons_area,
            status_area,
            footer_area,
        ] = Layout::vertical([
            Constraint::Length(TITLE_ROWS),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(self.summary_height(area.height)),
            Constraint::Length(GAP_ROWS),
            Constraint::Length(HEADING_ROWS),
            Constraint::Length(HEADER_ROWS),
            Constraint::Fill(1),
            Constraint::Length(LEGEND_ROWS),
            Constraint::Length(BUTTONS_ROWS),
            Constraint::Length(STATUS_ROWS),
            Constraint::Length(FOOTER_ROWS),
        ])
        .areas(area);
        let accent = ctx.theme.style(Token::Accent, Token::Background);
        centered(frame, title_area, t("stats.title").into_owned(), accent);
        self.rows.clear();
        if self.records.is_empty() {
            self.draw_empty(frame, list_area, ctx);
        } else {
            if summary_area.height > 0 {
                self.draw_summary(frame, summary_area, ctx);
            }
            self.draw_history(frame, [heading_area, header_area, list_area], ctx);
            self.draw_legend(frame, legend_area, ctx);
        }
        self.draw_buttons(frame, buttons_area, ctx);
        self.draw_status(frame, status_area, ctx);
        self.footer = footer::draw(
            frame,
            footer_area,
            &key_line(!self.records.is_empty(), self.stop, footer_area.width),
            Alignment::Center,
            footer::key_style(ctx),
            ctx,
        );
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
                ctx.theme.style(Token::Accent, Token::Background)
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
        let heading = format!("{}   {position}", t(time::heading_key(self.zone)));
        let accent = ctx.theme.style(Token::Accent, Token::Background);
        centered(frame, heading_area, heading, accent);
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
            let (plain, result) = if focused && !self.other_pane_focused {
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

    fn draw_legend(&self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        if area.height == 0 {
            return;
        }
        let text = legend_line(ctx.glyphs);
        let style = ctx.theme.style(Token::TextMuted, Token::Background);
        centered(frame, area, text, style);
    }

    fn draw_buttons(&mut self, frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>) {
        let labels: Vec<(Button, String)> = self
            .visible_buttons()
            .into_iter()
            .map(|button| {
                let focused = self.stop == Stop::Button(button);
                let text = format!("{} [ {} ]", marker(ctx, focused), button_label(button));
                (button, text)
            })
            .collect();
        let gaps = BUTTON_GAP * u16::try_from(labels.len().saturating_sub(1)).unwrap_or(0);
        let total: u16 = labels
            .iter()
            .map(|(_, label)| text_width(label))
            .sum::<u16>()
            + gaps;
        let mut x = block_x(area, total);
        self.buttons.clear();
        let mut spans = Vec::new();
        for (index, (button, label)) in labels.into_iter().enumerate() {
            let width = text_width(&label);
            if index > 0 {
                spans.push(Span::raw(" ".repeat(usize::from(BUTTON_GAP))));
                x += BUTTON_GAP;
            }
            self.buttons.push((button, Rect::new(x, area.y, width, 1)));
            let focused = self.stop == Stop::Button(button);
            spans.push(Span::styled(
                label,
                button_style(ctx, focused && !self.other_pane_focused),
            ));
            x += width;
        }
        frame.render_widget(
            Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
            area,
        );
    }
}
