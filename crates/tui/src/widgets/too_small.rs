//! The notice shown when the terminal is smaller than the minimum grid (decision T-11). It also
//! carries the quit question, drawn as lines instead of a dialog because a dialog has no room
//! under the notice (P7-74).

use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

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

/// Rows the open question always takes: the question itself and the row of its buttons.
const QUESTION_ROWS: u16 = 2;

/// The question's gap goes first when the block has to lose rows.
const GAP_RANK: u8 = 0;
/// Then the blank line between the sizes and the hint.
const BLANK_RANK: u8 = 1;
/// Then the hint.
const HINT_RANK: u8 = 2;
/// Then the required size.
const REQUIRED_RANK: u8 = 3;
/// Then the current size.
const CURRENT_RANK: u8 = 4;
/// The title is dropped last.
const TITLE_RANK: u8 = 5;

/// The order in which the notice gives up rows to the question, which is always kept.
const DROP_ORDER: [u8; 6] = [
    GAP_RANK,
    BLANK_RANK,
    HINT_RANK,
    REQUIRED_RANK,
    CURRENT_RANK,
    TITLE_RANK,
];

/// Whether `area` is smaller than the minimum grid.
pub fn is_too_small(area: Rect) -> bool {
    area.width < MIN_WIDTH || area.height < MIN_HEIGHT
}

/// One line the notice shows; only the title has a color of its own.
struct Row {
    text: String,
    title: bool,
}

/// A part of the notice that is kept or dropped as a whole.
struct Unit {
    rows: Vec<Row>,
    /// The rank in [`DROP_ORDER`]: a lower rank is dropped first.
    rank: u8,
}

/// Where the notice, the question and its buttons go. Both the drawing and the mouse use it, so
/// a click always lands on the button that is drawn.
struct Placement {
    rows: Vec<Row>,
    notice: Rect,
    question: Option<Rect>,
    buttons: [Rect; 2],
}

impl Row {
    fn plain(text: String) -> Self {
        Row { text, title: false }
    }

    fn blank() -> Self {
        Row::plain(String::new())
    }
}

/// Draws the notice with the current and the required size. With `quit` it also draws the quit
/// question and its two buttons, `quit` the index of the focused one (0 Yes, 1 No).
pub fn draw(frame: &mut Frame, area: Rect, ctx: &ViewCtx<'_>, quit: Option<usize>) {
    let placement = layout(area, quit.is_some());
    let lines: Vec<Line> = placement
        .rows
        .iter()
        .map(|row| {
            if row.title {
                Line::styled(
                    row.text.clone(),
                    ctx.theme.style(Token::Error, Token::Background),
                )
            } else {
                Line::raw(row.text.clone())
            }
        })
        .collect();
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .style(ctx.theme.base()),
        placement.notice,
    );
    if let (Some(focus), Some(question)) = (quit, placement.question) {
        frame.render_widget(
            Paragraph::new(Line::raw(t(QUIT_PROMPT).into_owned()))
                .alignment(Alignment::Center)
                .style(ctx.theme.base()),
            question,
        );
        draw_buttons(frame, placement.buttons, focus, ctx);
    }
}

/// The two buttons of the question in the notice drawn in `area`, "Yes" first.
pub(crate) fn quit_buttons(area: Rect) -> [Rect; 2] {
    layout(area, true).buttons
}

/// The rect covering the quit question and its buttons as drawn inside the notice in `area`.
#[cfg(feature = "dev")]
pub(crate) fn quit_question_rect(area: Rect) -> Rect {
    let placement = layout(area, true);
    let Some(question) = placement.question else {
        return area;
    };
    let bottom = placement
        .buttons
        .iter()
        .map(|rect| rect.y.saturating_add(rect.height))
        .max()
        .unwrap_or_else(|| question.y.saturating_add(question.height));
    Rect::new(
        area.x,
        question.y,
        area.width,
        bottom.saturating_sub(question.y),
    )
}

/// Places the notice, and with `quit` the question and its buttons, in `area`. The question and
/// its buttons are always kept and the notice gives up rows in [`DROP_ORDER`] until both fit;
/// when only the question fits, it is centered on its own. Without the question the whole notice
/// is centered and every line is kept.
fn layout(area: Rect, quit: bool) -> Placement {
    let mut units = notice_units(area);
    if quit {
        units.push(Unit {
            rows: vec![Row::blank()],
            rank: GAP_RANK,
        });
    }
    let mut kept = vec![true; units.len()];
    let mut row_count = total_rows(&units, &kept);
    let fixed = if quit { QUESTION_ROWS } else { 0 };
    while quit && row_count.saturating_add(fixed) > area.height {
        let Some((index, rows)) = next_dropped(&units, &kept) else {
            break;
        };
        kept[index] = false;
        row_count = row_count.saturating_sub(rows);
    }
    let rows: Vec<Row> = units
        .into_iter()
        .zip(kept)
        .filter(|(_, kept)| *kept)
        .flat_map(|(unit, _)| unit.rows)
        .collect();
    let notice_rows = u16::try_from(rows.len()).unwrap_or(u16::MAX);
    let total = notice_rows.saturating_add(fixed);
    let top = area.y.saturating_add(area.height.saturating_sub(total) / 2);
    let notice = Rect::new(area.x, top, area.width, notice_rows);
    let (question, buttons) = if quit {
        let y = top.saturating_add(notice_rows);
        (
            Some(Rect::new(area.x, y, area.width, 1)),
            quit_button_rects(area, y.saturating_add(1)),
        )
    } else {
        (None, [Rect::default(); 2])
    };
    Placement {
        rows,
        notice,
        question,
        buttons,
    }
}

/// The notice's parts in reading order, with their drop ranks.
fn notice_units(area: Rect) -> Vec<Unit> {
    let size = |key: &str, width: u16, height: u16| {
        tf(
            key,
            &[
                ("width", &width.to_string()),
                ("height", &height.to_string()),
            ],
        )
    };
    let hint = wrapped(&t("common.size.hint"), area.width)
        .into_iter()
        .map(Row::plain)
        .collect();
    vec![
        Unit {
            rows: vec![Row {
                text: t("common.size.title").into_owned(),
                title: true,
            }],
            rank: TITLE_RANK,
        },
        Unit {
            rows: vec![Row::plain(size(
                "common.size.current",
                area.width,
                area.height,
            ))],
            rank: CURRENT_RANK,
        },
        Unit {
            rows: vec![Row::plain(size(
                "common.size.required",
                MIN_WIDTH,
                MIN_HEIGHT,
            ))],
            rank: REQUIRED_RANK,
        },
        Unit {
            rows: vec![Row::blank()],
            rank: BLANK_RANK,
        },
        Unit {
            rows: hint,
            rank: HINT_RANK,
        },
    ]
}

fn total_rows(units: &[Unit], kept: &[bool]) -> u16 {
    units
        .iter()
        .zip(kept)
        .filter(|(_, kept)| **kept)
        .fold(0, |total, (unit, _)| {
            total.saturating_add(u16::try_from(unit.rows.len()).unwrap_or(u16::MAX))
        })
}

fn next_dropped(units: &[Unit], kept: &[bool]) -> Option<(usize, u16)> {
    for rank in DROP_ORDER {
        if let Some((index, unit)) = units
            .iter()
            .enumerate()
            .find(|(index, unit)| unit.rank == rank && kept[*index])
        {
            return Some((index, u16::try_from(unit.rows.len()).unwrap_or(u16::MAX)));
        }
    }
    None
}

/// The words of `text` split into lines no wider than `width` columns, as the notice wraps its
/// hint. The count of the lines is what tells the layout how many rows the hint takes.
fn wrapped(text: &str, width: u16) -> Vec<String> {
    let width = usize::from(width.max(1));
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut used = 0;
    for word in text.split_whitespace() {
        let len = word.chars().count();
        if used == 0 {
            line.push_str(word);
            used = len;
        } else if used + 1 + len <= width {
            line.push(' ');
            line.push_str(word);
            used += 1 + len;
        } else {
            lines.push(std::mem::take(&mut line));
            line.push_str(word);
            used = len;
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

fn quit_button_rects(area: Rect, y: u16) -> [Rect; 2] {
    let widths = QUIT_BUTTONS.map(|key| {
        u16::try_from(t(key).chars().count())
            .unwrap_or(u16::MAX)
            .saturating_add(BUTTON_CHROME_COLUMNS)
    });
    let total = widths[0]
        .saturating_add(BUTTON_GAP)
        .saturating_add(widths[1]);
    let mut x = area.x.saturating_add(area.width.saturating_sub(total) / 2);
    let mut buttons = [Rect::default(); 2];
    for (rect, width) in buttons.iter_mut().zip(widths) {
        *rect = Rect::new(x, y, width, 1).intersection(area);
        x = x.saturating_add(width).saturating_add(BUTTON_GAP);
    }
    buttons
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
