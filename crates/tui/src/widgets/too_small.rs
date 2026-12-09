//! The notice shown when the terminal is smaller than the minimum grid (decision T-11). It also
//! carries the quit question, drawn as lines instead of a dialog because a dialog has no room
//! under the notice (P7-74).

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use crate::i18n::{t, tf};
use crate::screens::ViewCtx;
use crate::theme::Token;

/// Minimum number of columns.
pub const MIN_WIDTH: u16 = 100;
/// Minimum number of rows.
pub const MIN_HEIGHT: u16 = 30;

/// The localization key of the question whether to quit; the quit layer shows the same text in
/// its dialog.
pub(crate) const QUIT_PROMPT: &str = "board.confirm.quit";

/// The labels of the question's buttons, "Yes" first, reusing the confirm dialog's keys.
const QUIT_BUTTONS: [&str; 2] = ["common.dialog.yes", "common.dialog.no"];

/// Columns a button takes besides its label: one marker and one space on each side.
const BUTTON_CHROME_COLUMNS: u16 = 4;

/// Columns between the two buttons.
const BUTTON_GAP: u16 = 2;

/// Rows of the notice itself: its five lines and a spare one for a hint that wraps at a narrow
/// terminal.
const NOTICE_ROWS: u16 = 6;

/// Rows the open question adds: a blank, the question and the row of its buttons.
const QUIT_ROWS: u16 = 3;

/// The question's row inside the block, counted from its first line.
const QUESTION_ROW: u16 = NOTICE_ROWS + 1;

/// The buttons' row inside the block.
const BUTTON_ROW: u16 = QUESTION_ROW + 1;

/// Whether `area` is smaller than the minimum grid.
pub fn is_too_small(area: Rect) -> bool {
    area.width < MIN_WIDTH || area.height < MIN_HEIGHT
}

/// Draws the notice with the current and the required size. With `quit` it also draws the quit
/// question and its two buttons, `quit` the index of the focused one (0 Yes, 1 No).
pub fn draw(frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>, quit: Option<usize>) {
    let size = |key: &str, width: u16, height: u16| {
        tf(
            key,
            &[
                ("width", &width.to_string()),
                ("height", &height.to_string()),
            ],
        )
    };
    let lines = vec![
        Line::styled(
            t("common.size.title").into_owned(),
            ctx.theme.style(Token::Error, Token::Background),
        ),
        Line::raw(size("common.size.current", area.width, area.height)),
        Line::raw(size("common.size.required", MIN_WIDTH, MIN_HEIGHT)),
        Line::raw(String::new()),
        Line::raw(t("common.size.hint").into_owned()),
    ];
    let rows = NOTICE_ROWS + if quit.is_some() { QUIT_ROWS } else { 0 };
    let middle = middle(area, rows);
    let notice = Rect::new(middle.x, middle.y, middle.width, NOTICE_ROWS);
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .style(ctx.theme.base()),
        notice,
    );
    if let Some(focus) = quit {
        frame.render_widget(
            Paragraph::new(Line::raw(t(QUIT_PROMPT).into_owned()))
                .alignment(Alignment::Center)
                .style(ctx.theme.base()),
            Rect::new(middle.x, middle.y + QUESTION_ROW, middle.width, 1),
        );
        draw_buttons(frame, quit_buttons(area), focus, ctx);
    }
}

/// The two buttons of the question in the notice drawn in `area`, "Yes" first. The same layout
/// answers a click, so the rectangles match what the player sees.
pub(crate) fn quit_buttons(area: Rect) -> [Rect; 2] {
    let middle = middle(area, NOTICE_ROWS + QUIT_ROWS);
    let widths = QUIT_BUTTONS.map(|key| {
        u16::try_from(t(key).chars().count())
            .unwrap_or(u16::MAX)
            .saturating_add(BUTTON_CHROME_COLUMNS)
    });
    let total = widths[0]
        .saturating_add(BUTTON_GAP)
        .saturating_add(widths[1]);
    let y = middle.y.saturating_add(BUTTON_ROW);
    let mut x = middle
        .x
        .saturating_add(middle.width.saturating_sub(total) / 2);
    let mut buttons = [Rect::default(); 2];
    for (rect, width) in buttons.iter_mut().zip(widths) {
        *rect = Rect::new(x, y, width, 1).intersection(middle);
        x = x.saturating_add(width).saturating_add(BUTTON_GAP);
    }
    buttons
}

fn middle(area: Rect, rows: u16) -> Rect {
    let [_, middle, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(rows),
        Constraint::Fill(1),
    ])
    .areas(area);
    middle
}

fn draw_buttons(frame: &mut Frame, buttons: [Rect; 2], focus: usize, ctx: &ViewCtx<'_>) {
    let (left, right) = (ctx.glyphs.focus_left, ctx.glyphs.focus_right);
    for (index, (key, rect)) in QUIT_BUTTONS.into_iter().zip(buttons).enumerate() {
        let label = t(key);
        let (text, style) = if index == focus {
            (
                format!("{left} {label} {right}"),
                ctx.theme.focused_button(),
            )
        } else {
            (format!("  {label}  "), ctx.theme.base())
        };
        frame.render_widget(
            Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
            rect,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_100_by_30() {
        assert!(!is_too_small(Rect::new(0, 0, 100, 30)));
        assert!(is_too_small(Rect::new(0, 0, 99, 30)));
        assert!(is_too_small(Rect::new(0, 0, 100, 29)));
        assert!(is_too_small(Rect::new(0, 0, 0, 0)));
    }
}
