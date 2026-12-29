//! Dialog chrome: a centered box with a title, text lines and a row of buttons. The focused button
//! is framed by markers and drawn in the focus highlight with bold reverse video, so focus is
//! visible without color. Borders and markers use only WGL4 characters in Unicode mode and plain
//! ASCII otherwise.

use ratatui::Frame;
use ratatui::layout::{Alignment, Margin, Rect};
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};

use crate::layout::{DialogScale, InterfaceSize};
use crate::mouse::contains;
use crate::theme::Token;
use crate::view::ViewCtx;

/// One button of a dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub label: String,
    pub focused: bool,
}

/// Where a dialog and its parts are drawn: the box, the area for text and one rectangle per button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Geometry {
    pub frame: Rect,
    pub body: Rect,
    pub buttons: Vec<Rect>,
}

/// A dialog made of a title, text lines and buttons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub title: String,
    pub lines: Vec<String>,
    pub buttons: Vec<Button>,
}

/// Rows a dialog border takes: one on the top and one on the bottom.
const BORDER_ROWS: u16 = 2;
/// Columns a dialog border takes: one on the left and one on the right.
pub(super) const BORDER_COLUMNS: u16 = 2;
/// Rows a dialog reserves for its button row and the gap above it.
const BUTTON_ROWS: u16 = 2;
/// Columns the title's padding adds: one space on each side.
pub(super) const TITLE_PADDING_COLUMNS: u16 = 2;

/// Localization key of the shared "Yes" dialog button.
pub(super) const YES_KEY: &str = "common.dialog.yes";
/// Localization key of the shared "No" dialog button.
pub(super) const NO_KEY: &str = "common.dialog.no";

const ASCII_BORDER: border::Set<'static> = border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

pub(super) use crate::text::columns_of;

fn button_width(button: &Button, scale: DialogScale) -> u16 {
    columns_of(&button.label).saturating_add(scale.marker_columns)
}

/// Columns the buttons take in a row, markers and gaps included.
pub(super) fn buttons_width(buttons: &[Button], scale: DialogScale) -> u16 {
    let labels: u16 = buttons
        .iter()
        .map(|button| button_width(button, scale))
        .sum();
    let gaps = u16::try_from(buttons.len().saturating_sub(1)).unwrap_or(0);
    labels.saturating_add(scale.button_gap * gaps)
}

/// A rectangle of the given size centered in `area` (clamped to `area`).
pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

/// How many rows `text` takes when wrapped to `width` cells; an empty line takes one row.
pub fn wrapped_rows(text: &str, width: u16) -> u16 {
    let rows = crate::text::wrap(text, usize::from(width.max(1))).len();
    u16::try_from(rows.max(1)).unwrap_or(u16::MAX)
}

fn button_rects(inner: Rect, buttons: &[Button], scale: DialogScale) -> Vec<Rect> {
    if buttons.is_empty() || inner.height < BUTTON_ROWS {
        return Vec::new();
    }
    let y = inner.bottom() - 1;
    let spare = inner.width.saturating_sub(buttons_width(buttons, scale));
    let mut x = inner.x.saturating_add(spare / 2);
    buttons
        .iter()
        .map(|button| {
            let width = button_width(button, scale);
            let rect = Rect::new(x, y, width, 1).intersection(inner);
            x = x.saturating_add(width).saturating_add(scale.button_gap);
            rect
        })
        .collect()
}

/// A box of `width` columns and `body_rows` text rows, plus the buttons' row when there are
/// buttons, centered in `area`, at the default interface scale (`M`).
#[cfg(test)]
pub fn boxed(area: Rect, width: u16, body_rows: u16, buttons: &[Button]) -> Geometry {
    boxed_for(area, width, body_rows, buttons, InterfaceSize::default())
}

/// Like [`boxed`], using `size`'s button gap and button marker geometry.
pub fn boxed_for(
    area: Rect,
    width: u16,
    body_rows: u16,
    buttons: &[Button],
    size: InterfaceSize,
) -> Geometry {
    let scale = size.scale().dialog;
    let button_rows = if buttons.is_empty() { 0 } else { BUTTON_ROWS };
    let frame = centered(area, width, body_rows + BORDER_ROWS + button_rows);
    let inner = Rect::new(
        frame.x + 1,
        frame.y + 1,
        frame.width.saturating_sub(BORDER_COLUMNS),
        frame.height.saturating_sub(BORDER_ROWS),
    );
    let body = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(button_rows),
    );
    Geometry {
        frame,
        body,
        buttons: button_rects(inner, buttons, scale),
    }
}

impl Text {
    fn wanted_width(&self, scale: DialogScale) -> u16 {
        let widest = self
            .lines
            .iter()
            .map(|line| columns_of(line))
            .max()
            .unwrap_or(0)
            .min(scale.max_text_columns);
        widest
            .max(buttons_width(&self.buttons, scale))
            .max(columns_of(&self.title).saturating_add(TITLE_PADDING_COLUMNS))
            .max(scale.min_columns)
            .saturating_add(scale.chrome_columns)
    }

    /// The box that fits the text and the buttons, centered in `area` at `size` (falling back
    /// to smaller steps when `area` is narrower than requested).
    pub fn geometry_for(&self, area: Rect, size: InterfaceSize) -> Geometry {
        let resolved = size.fit(|scale| self.wanted_width(scale.dialog) <= area.width);
        let scale = resolved.scale().dialog;
        let wanted = self.wanted_width(scale);
        let text_width = wanted.saturating_sub(scale.chrome_columns);
        let rows: u16 = self
            .lines
            .iter()
            .map(|line| wrapped_rows(line, text_width))
            .sum();
        boxed_for(area, wanted, rows, &self.buttons, resolved)
    }

    /// Draws the box, the text and the buttons.
    pub fn draw(&self, frame: &mut Frame, geometry: &Geometry, ctx: &ViewCtx<'_>) {
        draw_box(frame, geometry, &self.title, ctx);
        draw_lines(frame, geometry.body, &self.lines, ctx);
        draw_buttons(frame, geometry, &self.buttons, ctx);
    }
}

/// The button under a cell, if the cell lies on one.
pub fn button_at(geometry: &Geometry, cell: (u16, u16)) -> Option<usize> {
    geometry
        .buttons
        .iter()
        .position(|rect| contains(*rect, cell))
}

/// Clears the box area and draws its border and title.
pub fn draw_box(frame: &mut Frame, geometry: &Geometry, title: &str, ctx: &ViewCtx<'_>) {
    let title = Line::styled(
        format!(" {title} "),
        ctx.theme.style(Token::Accent, Token::Surface),
    );
    draw_titled_box(frame, geometry, title, ctx);
}

/// Clears the box area and draws its border with `title` in it.
pub(super) fn draw_titled_box(
    frame: &mut Frame,
    geometry: &Geometry,
    title: Line<'_>,
    ctx: &ViewCtx<'_>,
) {
    let block = Block::bordered()
        .border_set(border_set(ctx))
        .border_style(ctx.theme.style(Token::BorderFocus, Token::Surface))
        .title(title)
        .style(ctx.theme.surface());
    let halo = halo_of(geometry.frame, frame.area());
    frame.render_widget(Clear, halo);
    frame.render_widget(Block::new().style(ctx.theme.surface()), halo);
    frame.render_widget(block, geometry.frame);
}

/// The rectangle the box clears: its frame with one cell of margin at its sides, inside `area`,
/// so nothing drawn under the dialog touches its left or right border.
fn halo_of(frame: Rect, area: Rect) -> Rect {
    Rect::new(
        frame.x.saturating_sub(1),
        frame.y,
        frame.width.saturating_add(2),
        frame.height,
    )
    .intersection(area)
}

/// Draws the text lines centered in `area`, with one column of margin on each side.
pub fn draw_lines(frame: &mut Frame, area: Rect, lines: &[String], ctx: &ViewCtx<'_>) {
    let area = area.inner(Margin::new(1, 0));
    let lines: Vec<Line> = lines.iter().map(|line| Line::raw(line.as_str())).collect();
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .style(ctx.theme.surface()),
        area,
    );
}

/// Draws each button in its rectangle. The focused one is framed by markers and drawn in the
/// focused button style; the others keep the same width with blanks in place of the markers.
pub fn draw_buttons(frame: &mut Frame, geometry: &Geometry, buttons: &[Button], ctx: &ViewCtx<'_>) {
    let (left, right) = markers(ctx);
    for (button, rect) in buttons.iter().zip(&geometry.buttons) {
        let (text, style) = if button.focused {
            (
                format!("{left} {} {right}", button.label),
                ctx.theme.focused_button(),
            )
        } else {
            (format!("  {}  ", button.label), ctx.theme.surface())
        };
        frame.render_widget(
            Paragraph::new(Line::styled(text, style)).alignment(Alignment::Center),
            *rect,
        );
    }
}

/// The markers around the focused button: `►` and `◄` in Unicode mode, `>` and `<` in ASCII.
pub fn markers(ctx: &ViewCtx<'_>) -> (&'static str, &'static str) {
    if ctx.glyphs.unicode {
        ("►", "◄")
    } else {
        (">", "<")
    }
}

pub(super) fn border_set(ctx: &ViewCtx<'_>) -> border::Set<'static> {
    if ctx.glyphs.unicode {
        border::DOUBLE
    } else {
        ASCII_BORDER
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button(label: &str, focused: bool) -> Button {
        Button {
            label: label.to_owned(),
            focused,
        }
    }

    #[test]
    fn centered_rect_is_inside_and_centered() {
        let area = Rect::new(0, 0, 100, 30);
        assert_eq!(centered(area, 40, 10), Rect::new(30, 10, 40, 10));
    }

    #[test]
    fn centered_rect_is_clamped_to_the_area() {
        let area = Rect::new(5, 5, 20, 8);
        assert_eq!(centered(area, 99, 99), area);
    }

    #[test]
    fn wrapping_counts_rows_by_cells() {
        assert_eq!(wrapped_rows("", 10), 1);
        assert_eq!(wrapped_rows("one two", 7), 1);
        assert_eq!(wrapped_rows("one two three", 7), 2);
        assert_eq!(wrapped_rows("a verylongword", 4), 4);
        assert_eq!(wrapped_rows("中文测试文字", 6), 2);
        assert_eq!(wrapped_rows("中文测试文字", 5), 3);
    }

    #[test]
    fn wrapped_rows_matches_ratatui_paragraph_for_unspaced_wide_text() {
        use ratatui::buffer::Buffer;
        use ratatui::widgets::Widget;

        let sample = "中文牌局遊戲設定勝利提示選項規則中文牌局遊戲設定";
        for width in [6_u16, 7, 10, 15, 22] {
            let expected = wrapped_rows(sample, width);
            let mut buf = Buffer::empty(Rect::new(0, 0, width, 20));
            Paragraph::new(sample)
                .wrap(Wrap { trim: true })
                .render(buf.area, &mut buf);
            let drawn_rows = (0..20_u16)
                .filter(|&y| (0..width).any(|x| buf[(x, y)].symbol() != " "))
                .count();
            assert_eq!(
                usize::from(expected),
                drawn_rows,
                "wrapped_rows({width}) disagreed with Paragraph::wrap"
            );
        }
    }

    #[test]
    fn buttons_are_centered_and_do_not_overlap() {
        let buttons = [button("Yes", true), button("No", false)];
        let geometry = boxed(Rect::new(0, 0, 40, 10), 30, 1, &buttons);
        assert_eq!(geometry.buttons.len(), 2);
        let (first, second) = (geometry.buttons[0], geometry.buttons[1]);
        assert_eq!(first.width, 7);
        assert_eq!(second.width, 6);
        assert!(first.right() <= second.x);
        assert!(
            geometry
                .buttons
                .iter()
                .all(|rect| contains(geometry.frame, (rect.x, rect.y)))
        );
    }

    #[test]
    fn a_click_finds_the_button_under_it() {
        let buttons = [button("Yes", true), button("No", false)];
        let geometry = boxed(Rect::new(0, 0, 40, 10), 30, 1, &buttons);
        let second = geometry.buttons[1];
        assert_eq!(button_at(&geometry, (second.x, second.y)), Some(1));
        assert_eq!(button_at(&geometry, (0, 0)), None);
    }
}
