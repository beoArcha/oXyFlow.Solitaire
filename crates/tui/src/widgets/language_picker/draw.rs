//! Drawing of the language selector, its tooltip and its list.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

mod entry;

use super::{LanguagePicker, Spots, index_of, sticky_window};
use crate::caps::ColorDepth;
use crate::i18n::Locale;
use crate::i18n::flags::{PIXELS, Rgb, flag};
use crate::mouse::contains;
use crate::text::columns_of;
use crate::theme::Token;
use crate::theme::palette::swatch;
use crate::view::ViewCtx;
use crate::widgets::guide::ASCII_BORDER;
use crate::widgets::scrollbar;
use entry::{Entry, entry_lines};

/// Columns of a list entry besides the language name, flag form: marker and space (2), the
/// flag (4), the space before the name (1), and the space and current-language sign after it (2).
const FLAG_ENTRY_EXTRA_COLUMNS: u16 = 9;
/// Columns of a list entry besides the language name, text form: marker and space (2), the
/// code (2), the space before the name (1), and the space and current-language sign after it (2).
const TEXT_ENTRY_EXTRA_COLUMNS: u16 = 7;
/// Columns the scroll bar takes beside the entries of a list that does not fit.
const SCROLLBAR_COLUMNS: u16 = 1;
/// Rows and columns the frame of the list takes.
const LIST_FRAME: u16 = 2;
/// Rows of the tooltip: its top border, the name row and the bottom border.
const TOOLTIP_ROWS: u16 = 3;

fn flags_shown(ctx: &ViewCtx<'_>) -> bool {
    ctx.glyphs.unicode && ctx.settings.color_depth(ctx.caps) != ColorDepth::Ansi16
}

fn arrows(unicode: bool) -> [&'static str; 3] {
    if unicode {
        ["◄", "►", "▼"]
    } else {
        ["<", ">", "v"]
    }
}

fn pixel(rows: &[[Rgb; PIXELS]; PIXELS], row: usize, column: usize) -> Rgb {
    rows.get(row)
        .and_then(|cells| cells.get(column))
        .copied()
        .unwrap_or([0, 0, 0])
}

fn flag_spans(locale: Locale, half: usize, ctx: &ViewCtx<'_>) -> Vec<Span<'static>> {
    let depth = ctx.settings.color_depth(ctx.caps);
    let rows = flag(locale).pixels;
    let color = |[r, g, b]: Rgb| swatch(r, g, b, Color::White).resolve(depth);
    (0..PIXELS)
        .map(|column| {
            let style = Style::new()
                .fg(color(pixel(&rows, half * 2, column)))
                .bg(color(pixel(&rows, half * 2 + 1, column)));
            Span::styled("▀", style)
        })
        .collect()
}

fn border_set(ctx: &ViewCtx<'_>) -> border::Set<'static> {
    if ctx.glyphs.unicode {
        border::PLAIN
    } else {
        ASCII_BORDER
    }
}

fn boxed(ctx: &ViewCtx<'_>) -> Block<'static> {
    Block::bordered()
        .border_set(border_set(ctx))
        .border_style(ctx.theme.style(Token::BorderFocus, Token::Surface))
        .style(ctx.theme.surface())
}

/// The size of the selector: the flag form is two rows tall, the text form one row, and the
/// width ends at the down arrow's column. At rest it shows no side arrows, so it is narrower
/// than while it has the focus.
fn body_size(flags: bool, focused: bool) -> (u16, u16) {
    let width = columns(flags, focused).down + 1;
    let height = if flags { 2 } else { 1 };
    (width, height)
}

/// Columns of the arrows inside the selector. The side arrows exist only while it has the focus.
struct Columns {
    left: Option<u16>,
    right: Option<u16>,
    down: u16,
}

fn columns(flags: bool, focused: bool) -> Columns {
    match (flags, focused) {
        (true, true) => Columns {
            left: Some(0),
            right: Some(7),
            down: 9,
        },
        (true, false) => Columns {
            left: None,
            right: None,
            down: 8,
        },
        (false, true) => Columns {
            left: Some(0),
            right: Some(5),
            down: 7,
        },
        (false, false) => Columns {
            left: None,
            right: None,
            down: 3,
        },
    }
}

fn locate(origin: Rect, flags: bool, focused: bool) -> Spots {
    let at = |column: u16| Rect::new(origin.x + column, origin.y, 1, origin.height);
    let shown = columns(flags, focused);
    Spots {
        body: origin,
        left: shown.left.map_or(Rect::default(), at),
        right: shown.right.map_or(Rect::default(), at),
        down: at(shown.down),
        ..Spots::default()
    }
}

fn selector_lines(
    current: Locale,
    focused: bool,
    flags: bool,
    ctx: &ViewCtx<'_>,
) -> Vec<Line<'static>> {
    let [left, right, down] = arrows(ctx.glyphs.unicode);
    let style = if focused && !ctx.keys_covered {
        ctx.theme.focus()
    } else {
        ctx.theme.style(Token::Accent, Token::Background)
    };
    let code = flag(current).code;
    if !flags {
        let text = if focused {
            format!("{left} {code} {right} {down}")
        } else {
            format!("{code} {down}")
        };
        return vec![Line::styled(text, style)];
    }
    let mut top = Vec::new();
    let mut bottom = Vec::new();
    if focused {
        top.push(Span::styled(format!("{left} "), style));
        bottom.push(Span::styled("  ", style));
    }
    top.extend(flag_spans(current, 0, ctx));
    bottom.extend(flag_spans(current, 1, ctx));
    if focused {
        top.push(Span::styled(format!(" {right} {down}"), style));
        bottom.push(Span::styled(format!(" {code} "), style));
    } else {
        bottom.push(Span::styled(format!(" {code} {down}"), style));
    }
    vec![Line::from(top), Line::from(bottom)]
}

impl LanguagePicker {
    /// Draws the selector in the top-left corner of `area`, then its list while open, else its
    /// tooltip while the pointer is over it or it is `focused`.
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        current: Locale,
        focused: bool,
        ctx: &ViewCtx<'_>,
    ) {
        let flags = flags_shown(ctx);
        let (width, height) = body_size(flags, focused);
        let origin = Rect::new(area.x + 1, area.y + 1, width, height).intersection(area);
        self.spots = locate(origin, flags, focused);
        let lines = selector_lines(current, focused, flags, ctx);
        frame.render_widget(Paragraph::new(lines), origin);
        if let Some(highlighted) = self.open {
            self.draw_list(frame, area, highlighted, current, flags, ctx);
        } else if focused || self.pointer.is_some_and(|cell| contains(origin, cell)) {
            draw_tooltip(frame, area, origin, current, focused, ctx);
        }
    }

    fn draw_list(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        highlighted: usize,
        current: Locale,
        flags: bool,
        ctx: &ViewCtx<'_>,
    ) {
        let rows: u16 = if flags { 2 } else { 1 };
        let languages = Locale::offered();
        let name_width = languages
            .iter()
            .map(|locale| columns_of(locale.own_name()))
            .max()
            .unwrap_or(0);
        let inner_width = name_width
            + if flags {
                FLAG_ENTRY_EXTRA_COLUMNS
            } else {
                TEXT_ENTRY_EXTRA_COLUMNS
            };
        let count = u16::try_from(languages.len()).unwrap_or(0);
        let top = self.spots.body.bottom();
        let fitting = area.bottom().saturating_sub(top + LIST_FRAME) / rows;
        let shown = count.min(fitting);
        let bar = if shown < count { SCROLLBAR_COLUMNS } else { 0 };
        let outer = Rect::new(
            self.spots.body.x,
            top,
            inner_width + bar + LIST_FRAME,
            shown * rows + LIST_FRAME,
        )
        .intersection(area);
        frame.render_widget(Clear, outer);
        let block = boxed(ctx);
        let inner = block.inner(outer);
        frame.render_widget(block, outer);
        self.spots.list = outer;
        self.spots.entries.clear();
        let capacity = usize::from(shown);
        let start = sticky_window(self.offset, languages.len(), highlighted, capacity);
        self.offset = start;
        self.spots.list_offset = start;
        for (visible, (index, locale)) in languages
            .iter()
            .enumerate()
            .skip(start)
            .take(capacity)
            .enumerate()
        {
            let offset = u16::try_from(visible).unwrap_or(0) * rows;
            let width = inner.width.saturating_sub(bar);
            let rect = Rect::new(inner.x, inner.y + offset, width, rows).intersection(inner);
            let entry = Entry {
                locale: *locale,
                highlighted: index == highlighted,
                current: index == index_of(current),
                width: rect.width,
                flags,
            };
            frame.render_widget(Paragraph::new(entry_lines(&entry, ctx)), rect);
            self.spots.entries.push(rect);
        }
        self.spots.track = scrollbar::track_of(inner);
        scrollbar::draw(frame, self.spots.track, self.metrics(), ctx);
    }
}

fn draw_tooltip(
    frame: &mut Frame,
    area: Rect,
    body: Rect,
    current: Locale,
    focused: bool,
    ctx: &ViewCtx<'_>,
) {
    let name = current.own_name();
    let width = columns_of(name) + 4;
    let rect = Rect::new(body.x, body.bottom(), width, TOOLTIP_ROWS).intersection(area);
    frame.render_widget(Clear, rect);
    let text =
        Paragraph::new(Line::styled(format!(" {name} "), ctx.theme.surface())).block(boxed(ctx));
    frame.render_widget(text, rect);
    #[cfg(feature = "dev")]
    crate::trace::record(
        crate::trace::TraceEntry::new(crate::trace::TraceRole::Tooltip, rect, width, false)
            .with_wanted_height(TOOLTIP_ROWS)
            .with_hovered(!focused)
            .with_tag("language_tooltip"),
    );
    #[cfg(not(feature = "dev"))]
    let _ = focused;
}

#[cfg(test)]
mod tests;
