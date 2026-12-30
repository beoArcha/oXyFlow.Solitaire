//! Drawing of the language selector, its tooltip and its list.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::symbols::border;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

mod entry;
mod flag;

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
use flag::{FLAG_BOX_WIDTH, bottom_edge, flag_row, top_edge};

/// Columns of a list entry besides the language name, flag form: marker and space (2), the
/// framed flag (6), the space before the name (1), and the space and current-language sign after
/// it (2).
const FLAG_ENTRY_EXTRA_COLUMNS: u16 = 11;
/// Rows of a framed flag in the selector.
const FLAG_ROWS: u16 = 4;
/// Rows of one flag entry in the open list.
const LIST_FLAG_ROWS: u16 = 2;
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

/// How the selector draws itself: at rest, with the focus, or beside its open list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Rest,
    Focused,
    Open,
}

fn pixel(rows: &[[Rgb; PIXELS]; PIXELS], row: usize, column: usize) -> Rgb {
    rows.get(row)
        .and_then(|cells| cells.get(column))
        .copied()
        .unwrap_or([0, 0, 0])
}

/// The four cells of one half of a flag, two pixels tall each.
pub(super) fn flag_spans(locale: Locale, half: usize, ctx: &ViewCtx<'_>) -> Vec<Span<'static>> {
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

/// The size of the selector: the flag form is four rows tall, the text form one row, and the
/// width ends at the down arrow's column, or at the code beside the open list.
fn body_size(flags: bool, mode: Mode) -> (u16, u16) {
    let width = match (flags, mode) {
        (true, Mode::Open) => FLAG_BOX_WIDTH + 3,
        (true, Mode::Rest | Mode::Focused) => columns(flags, mode)
            .down
            .unwrap_or_default()
            .saturating_add(1),
        (false, Mode::Open) => 2,
        (false, Mode::Rest | Mode::Focused) => columns(flags, mode)
            .down
            .unwrap_or_default()
            .saturating_add(1),
    };
    let height = if flags { FLAG_ROWS } else { 1 };
    (width, height)
}

/// Columns of the arrows inside the selector. The side arrows exist only while it has the focus,
/// and no arrow is drawn beside the open list.
struct Columns {
    left: Option<u16>,
    right: Option<u16>,
    down: Option<u16>,
}

fn columns(flags: bool, mode: Mode) -> Columns {
    match (flags, mode) {
        (true, Mode::Focused) => Columns {
            left: Some(0),
            right: Some(9),
            down: Some(11),
        },
        (true, Mode::Rest) => Columns {
            left: None,
            right: None,
            down: Some(10),
        },
        (true, Mode::Open) => Columns {
            left: None,
            right: None,
            down: None,
        },
        (false, Mode::Focused) => Columns {
            left: Some(0),
            right: Some(5),
            down: Some(7),
        },
        (false, Mode::Rest) => Columns {
            left: None,
            right: None,
            down: Some(3),
        },
        (false, Mode::Open) => Columns {
            left: None,
            right: None,
            down: None,
        },
    }
}

fn locate(origin: Rect, flags: bool, mode: Mode) -> Spots {
    let at = |column: u16| Rect::new(origin.x + column, origin.y, 1, origin.height);
    let shown = columns(flags, mode);
    Spots {
        body: origin,
        left: shown.left.map_or(Rect::default(), at),
        right: shown.right.map_or(Rect::default(), at),
        down: shown.down.map_or(Rect::default(), at),
        ..Spots::default()
    }
}

fn selector_lines(
    current: Locale,
    mode: Mode,
    flags: bool,
    ctx: &ViewCtx<'_>,
) -> Vec<Line<'static>> {
    let [left, right, down] = arrows(ctx.glyphs.unicode);
    let style = if mode == Mode::Focused && !ctx.keys_covered {
        ctx.theme.focus()
    } else {
        ctx.theme.style(Token::Accent, Token::Background)
    };
    let code = flag(current).code;
    if !flags {
        let text = match mode {
            Mode::Focused => format!("{left} {code} {right} {down}"),
            Mode::Rest => format!("{code} {down}"),
            Mode::Open => code.to_owned(),
        };
        return vec![Line::styled(text, style)];
    }
    let mut lines = Vec::with_capacity(usize::from(FLAG_ROWS));
    if mode == Mode::Focused {
        let top = vec![
            Span::styled(format!("{left} "), style),
            top_edge(style),
            Span::styled(format!(" {right} {down}"), style),
        ];
        lines.push(Line::from(top));
    } else {
        lines.push(Line::from(vec![top_edge(style)]));
    }
    for half in 0..2 {
        let mut row = Vec::new();
        if mode == Mode::Focused {
            row.push(Span::styled("  ", style));
        }
        row.extend(flag_row(current, half, ctx, style));
        if mode == Mode::Open && half == 1 {
            row.push(Span::styled(format!(" {code}"), style));
        }
        lines.push(Line::from(row));
    }
    let mut bottom = Vec::new();
    if mode == Mode::Focused {
        bottom.push(Span::styled("  ", style));
    }
    bottom.push(bottom_edge(style));
    let tail = match mode {
        Mode::Focused => Some(format!(" {code} ")),
        Mode::Rest => Some(format!(" {code} {down}")),
        Mode::Open => None,
    };
    if let Some(tail) = tail {
        bottom.push(Span::styled(tail, style));
    }
    lines.push(Line::from(bottom));
    lines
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
        let mode = if self.open.is_some() {
            Mode::Open
        } else if focused {
            Mode::Focused
        } else {
            Mode::Rest
        };
        let (width, height) = body_size(flags, mode);
        let top = if flags && mode == Mode::Open {
            area.y
        } else {
            area.y + 1
        };
        let origin = Rect::new(area.x + 1, top, width, height).intersection(area);
        self.spots = locate(origin, flags, mode);
        let lines = selector_lines(current, mode, flags, ctx);
        if let Some(highlighted) = self.open {
            self.draw_list(frame, area, highlighted, current, flags, ctx);
        }
        frame.render_widget(Paragraph::new(lines), origin);
        if self.open.is_none()
            && (focused || self.pointer.is_some_and(|cell| contains(origin, cell)))
        {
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
        let rows: u16 = if flags { LIST_FLAG_ROWS } else { 1 };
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
        let top = if flags {
            self.spots.body.bottom().saturating_sub(1)
        } else {
            self.spots.body.bottom()
        };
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
