//! The `Legend` section of the guide panel: the five marks of the board, each drawn with the
//! symbol and style it has in the current glyph set and theme, packed into rows of the panel's
//! width.

use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::available_mark;
use crate::i18n::t;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;

/// Columns between two legend items on a row.
const GAP: &str = "  ";

struct LegendItem {
    symbol: String,
    symbol_style: Style,
    label: String,
}

impl LegendItem {
    fn width(&self) -> usize {
        text_width(&self.symbol) + 1 + text_width(&self.label)
    }

    fn push_spans(&self, spans: &mut Vec<Span<'static>>, plain: Style) {
        spans.push(Span::styled(self.symbol.clone(), self.symbol_style));
        spans.push(Span::styled(format!(" {}", self.label), plain));
    }
}

fn card_mark_style(token: Token, bold_in_low_vision: bool, ctx: &ViewCtx<'_>) -> Style {
    let style = ctx.theme.card_frame_style(ctx.settings.card_face, token);
    if ctx.settings.low_vision && bold_in_low_vision {
        style.add_modifier(Modifier::BOLD)
    } else {
        style
    }
}

fn focus_symbol(ctx: &ViewCtx<'_>) -> String {
    if ctx.settings.low_vision {
        format!("{}{}", ctx.glyphs.focus_left, ctx.glyphs.focus_left)
    } else {
        ctx.glyphs.focus_left.to_owned()
    }
}

fn items(ctx: &ViewCtx<'_>) -> [LegendItem; 5] {
    let glyphs = ctx.glyphs;
    let available_style = ctx
        .theme
        .style(Token::Text, Token::Surface)
        .add_modifier(Modifier::BOLD);
    [
        LegendItem {
            symbol: focus_symbol(ctx),
            symbol_style: card_mark_style(Token::BorderFocus, true, ctx),
            label: t("board.guide.legend_focus").into_owned(),
        },
        LegendItem {
            symbol: available_mark(ctx).to_owned(),
            symbol_style: available_style,
            label: t("board.guide.legend_available").into_owned(),
        },
        LegendItem {
            symbol: glyphs.selected.to_owned(),
            symbol_style: card_mark_style(Token::Selection, false, ctx),
            label: t("board.guide.legend_picked").into_owned(),
        },
        LegendItem {
            symbol: glyphs.target.to_owned(),
            symbol_style: card_mark_style(Token::Target, true, ctx),
            label: t("board.guide.legend_target").into_owned(),
        },
        LegendItem {
            symbol: glyphs.hint_source.to_owned(),
            symbol_style: card_mark_style(Token::Hint, false, ctx),
            label: t("board.guide.legend_hint").into_owned(),
        },
    ]
}

/// The lines of the `Legend` section below its heading.
pub(super) fn lines(width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let plain = ctx.theme.style(Token::Text, Token::Surface);
    let gap_width = text_width(GAP);
    let mut rows: Vec<(usize, Vec<Span<'static>>)> = Vec::new();
    for item in items(ctx) {
        let item_width = item.width();
        match rows.last_mut() {
            Some((used, spans)) if *used + gap_width + item_width <= width => {
                spans.push(Span::styled(GAP.to_owned(), plain));
                item.push_spans(spans, plain);
                *used += gap_width + item_width;
            }
            _ => {
                let mut spans = Vec::new();
                item.push_spans(&mut spans, plain);
                rows.push((item_width, spans));
            }
        }
    }
    rows.into_iter()
        .map(|(_, spans)| Line::from(spans))
        .collect()
}
