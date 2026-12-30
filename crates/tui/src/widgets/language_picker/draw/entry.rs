use ratatui::style::Style;
use ratatui::text::{Line, Span};

use super::flag::ground_span;
use super::flag_spans;
use crate::i18n::Locale;
use crate::i18n::flags::flag;
use crate::text::columns_of;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::focus::marker;

pub(super) struct Entry {
    pub(super) locale: Locale,
    pub(super) highlighted: bool,
    pub(super) current: bool,
    pub(super) width: u16,
    pub(super) flags: bool,
}

/// A line of spans padded with `style` to `width` columns.
fn fill(mut spans: Vec<Span<'static>>, width: u16, style: Style) -> Line<'static> {
    let used = spans
        .iter()
        .fold(0, |sum, span| sum + columns_of(&span.content));
    let filler = " ".repeat(usize::from(width.saturating_sub(used)));
    spans.push(Span::styled(filler, style));
    Line::from(spans)
}

pub(super) fn entry_lines(entry: &Entry, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let looks_focused = entry.highlighted && !ctx.keys_covered;
    let style = if looks_focused {
        ctx.theme.focus()
    } else {
        ctx.theme.surface()
    };
    let code_style = if looks_focused {
        style
    } else {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    };
    let mark = marker(ctx, entry.highlighted);
    let name = entry.locale.own_name();
    let code = flag(entry.locale).code;
    let sign = if entry.current {
        ctx.glyphs.selected
    } else {
        " "
    };
    if !entry.flags {
        let spans = vec![
            Span::styled(format!("{mark} "), style),
            Span::styled(code, code_style),
            Span::styled(format!(" {name} {sign}"), style),
        ];
        return vec![fill(spans, entry.width, style)];
    }
    let mut top = vec![Span::styled(format!("{mark} "), style), ground_span(ctx)];
    top.extend(flag_spans(entry.locale, 0, ctx));
    top.push(ground_span(ctx));
    top.push(Span::styled(format!(" {name} {sign}"), style));
    let mut bottom = vec![Span::styled("  ", style), ground_span(ctx)];
    bottom.extend(flag_spans(entry.locale, 1, ctx));
    bottom.push(ground_span(ctx));
    bottom.push(Span::styled(" ", style));
    bottom.push(Span::styled(code, code_style));
    vec![
        fill(top, entry.width, style),
        fill(bottom, entry.width, style),
    ]
}
