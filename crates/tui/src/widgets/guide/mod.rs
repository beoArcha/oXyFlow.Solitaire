//! The guide panel beside the board: a framed panel with its title in the top border, a `Game`
//! compartment with the game information and the new game button on top, then the `Goal`,
//! `Keys`, `Mouse` and `Legend` sections. The `n` row of the `Keys` section is the first thing
//! a short panel drops, then the mouse section, the legend and the goal; the keys are never
//! cut. It never repeats a fact of the controls strip under the board: what is focused and
//! what can be done now live there, the panel holds the game facts and the fixed reference.

mod keys;
mod legend;
pub mod new_game;
mod rows;
#[cfg(test)]
mod tests;
mod title;
#[cfg(feature = "dev")]
mod trace;

pub(in crate::widgets) use self::rows::wrapped_lines;
pub(in crate::widgets) use self::title::draw_titled_frame;

use oxysol_core::Variant;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::Modifier;
use ratatui::symbols::border;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget};

use super::footer::{self, Segment};
use crate::action::{BoardCommand, BoardInput};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::theme::Token;

/// Columns the frame and the padding take on each side of the text.
pub(super) const SIDE: u16 = 2;
/// Rows the frame takes at the top and at the bottom.
pub(super) const FRAME_ROWS: u16 = 2;

/// The localization key of the `Game` compartment's heading.
const GAME_TITLE_KEY: &str = "board.guide.game_title";

/// The rank at which a short panel drops the goal section.
const GOAL_RANK: u8 = 1;
/// The rank at which a short panel drops the legend section.
const LEGEND_RANK: u8 = 2;
/// The rank at which a short panel drops the mouse section.
const MOUSE_RANK: u8 = 3;
/// The rank at which a short panel drops the new game row of the keys.
const NEW_GAME_RANK: u8 = 4;

/// The plain-ASCII frame, for the ASCII glyph mode.
pub(crate) const ASCII_BORDER: border::Set<'static> = border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

/// What the panel needs to know: the game being played, the actions usable right now and the
/// lines of the `Game` compartment.
#[derive(Debug, Clone, Copy)]
pub struct Guide<'a> {
    pub variant: Variant,
    pub usable: &'a [BoardInput],
    /// Whether the game allows undo and redo; they are not listed when it does not.
    pub undo_allowed: bool,
    /// The game information, one line per fact, below the `Game` heading.
    pub game: &'a [Line<'static>],
    /// What is known about the wins the solver found, one sentence each; only the window has room
    /// for them, in its section about the winnable check.
    pub wins: &'a [String],
    /// The actions the possible moves panel lists while it is open below the panel; empty
    /// otherwise.
    pub listed: &'a [BoardInput],
}

/// The row of the panel that carries the title, its top border; a click on it hides the panel.
pub fn title_row(area: Rect) -> Rect {
    Rect::new(area.x, area.y, area.width, area.height.min(1))
}

/// Where the first fact of the `Game` compartment is drawn: the text area of the compartment,
/// starting under its heading. The board uses it to find the seed under a click.
pub fn game_text(area: Rect) -> Rect {
    Rect::new(
        area.x + SIDE,
        area.y + 2,
        area.width.saturating_sub(2 * SIDE),
        area.height.saturating_sub(FRAME_ROWS + 1),
    )
}

/// The mark of a key usable now: a WGL4 bullet, or `o` in the ASCII glyph set. It is never the
/// focus symbol, which the `Legend` gives as `focus`.
pub(super) fn available_mark(ctx: &ViewCtx<'_>) -> &'static str {
    if ctx.glyphs.unicode { "•" } else { "o" }
}

fn heading(key: &str, ctx: &ViewCtx<'_>) -> Line<'static> {
    let style = ctx
        .theme
        .style(Token::Accent, Token::Surface)
        .add_modifier(Modifier::BOLD);
    Line::styled(t(key).into_owned(), style)
}

fn section(key: &str, body: Vec<Line<'static>>, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let mut lines = vec![heading(key, ctx)];
    lines.extend(body);
    lines
}

/// A part of the panel: its lines, the rank at which a short panel drops it (0 is never dropped, a
/// higher rank goes first), and whether it continues the part above it, with no blank row between.
#[cfg_attr(feature = "dev", derive(Clone))]
struct Part {
    rank: u8,
    glued: bool,
    lines: Vec<Line<'static>>,
}

impl Part {
    fn new(rank: u8, lines: Vec<Line<'static>>) -> Self {
        Self {
            rank,
            glued: false,
            lines,
        }
    }
}

fn sections(
    guide: &Guide<'_>,
    width: usize,
    ctx: &ViewCtx<'_>,
    wrapped: bool,
    listed: &[BoardInput],
) -> Vec<Part> {
    let (keys, new_game) = keys::key_parts(guide, width, ctx, wrapped, listed);
    vec![
        Part::new(
            GOAL_RANK,
            section(
                "board.guide.goal_title",
                keys::goal(guide.variant, width, ctx),
                ctx,
            ),
        ),
        Part::new(0, section("board.guide.keys_title", keys, ctx)),
        Part {
            rank: NEW_GAME_RANK,
            glued: true,
            lines: new_game,
        },
        Part::new(
            MOUSE_RANK,
            section(
                "board.guide.mouse_title",
                keys::mouse(guide.variant, width, ctx),
                ctx,
            ),
        ),
        Part::new(
            LEGEND_RANK,
            section("board.guide.legend_title", legend::lines(width, ctx), ctx),
        ),
    ]
}

fn total(parts: &[Part]) -> usize {
    parts.iter().map(|part| part.lines.len()).sum()
}

/// The parts that fit `rows` rows: the `n` row goes first, then the mouse section, the legend and
/// the goal, so a short panel never shows a heading without its lines and never cuts the keys.
fn fitted(mut parts: Vec<Part>, rows: usize) -> Vec<Part> {
    while total(&parts) > rows {
        let Some(index) = parts
            .iter()
            .enumerate()
            .filter(|(_, part)| part.rank > 0)
            .max_by_key(|(_, part)| part.rank)
            .map(|(index, _)| index)
        else {
            break;
        };
        parts.remove(index);
    }
    parts
}

fn keys_part(
    guide: &Guide<'_>,
    width: usize,
    ctx: &ViewCtx<'_>,
    wrapped: bool,
    listed: &[BoardInput],
) -> Part {
    let (keys, _) = keys::key_parts(guide, width, ctx, wrapped, listed);
    Part::new(0, section("board.guide.keys_title", keys, ctx))
}

/// Fits the sections into `rows`: first the parts `fitted` may drop, then the key rows whose
/// actions the open possible moves panel lists, then the wrapping of key labels.
struct Fit {
    parts: Vec<Part>,
    #[cfg(feature = "dev")]
    wrapped: bool,
    #[cfg(feature = "dev")]
    listed: bool,
}

fn fit_sections(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>, rows: usize) -> Fit {
    let parts = fitted(sections(guide, width, ctx, true, &[]), rows);
    if total(&parts) <= rows {
        return Fit {
            parts,
            #[cfg(feature = "dev")]
            wrapped: true,
            #[cfg(feature = "dev")]
            listed: false,
        };
    }
    if guide.listed.is_empty() {
        let parts = vec![keys_part(guide, width, ctx, false, &[])];
        return Fit {
            parts,
            #[cfg(feature = "dev")]
            wrapped: false,
            #[cfg(feature = "dev")]
            listed: false,
        };
    }
    let without_listed = vec![keys_part(guide, width, ctx, true, guide.listed)];
    if total(&without_listed) <= rows {
        return Fit {
            parts: without_listed,
            #[cfg(feature = "dev")]
            wrapped: true,
            #[cfg(feature = "dev")]
            listed: true,
        };
    }
    Fit {
        parts: vec![keys_part(guide, width, ctx, false, guide.listed)],
        #[cfg(feature = "dev")]
        wrapped: false,
        #[cfg(feature = "dev")]
        listed: true,
    }
}

/// Every line of the guide, for the window: the `Game` facts, then every section, a blank row
/// between them.
pub fn window_lines(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let mut game = vec![heading(GAME_TITLE_KEY, ctx)];
    game.extend(guide.game.iter().cloned());
    let mut all = vec![Part::new(0, game)];
    all.extend(sections(guide, width, ctx, true, &[]));
    all.push(Part::new(
        0,
        section(
            "board.guide.winnable_title",
            keys::winnable_note(guide.wins, width, ctx),
            ctx,
        ),
    ));
    stacked(all, usize::MAX)
}

/// The parts one after another, with a blank row between them when all of them still fit.
fn stacked(parts: Vec<Part>, rows: usize) -> Vec<Line<'static>> {
    let total: usize = parts.iter().map(|part| part.lines.len()).sum();
    let gaps = parts
        .iter()
        .filter(|part| !part.glued)
        .count()
        .saturating_sub(1);
    let spaced = total + gaps <= rows;
    let mut lines = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        if spaced && index > 0 && !part.glued {
            lines.push(Line::raw(String::new()));
        }
        lines.extend(part.lines);
    }
    lines
}

fn draw_frame(buf: &mut Buffer, area: Rect, ctx: &ViewCtx<'_>) {
    let hide = primary_key(BoardCommand::Guide).unwrap_or_default();
    let full = tf("board.guide.title", &[("key", &hide)]);
    let name = t("board.guide.window_title");
    draw_titled_frame(buf, area, &full, &name, &hide, ctx);
}

fn draw_rule(buf: &mut Buffer, area: Rect, row: u16, ctx: &ViewCtx<'_>) {
    let style = ctx.theme.style(Token::Border, Token::Surface);
    let (left, right, fill) = if ctx.glyphs.unicode {
        ("├", "┤", "─")
    } else {
        ("+", "+", "-")
    };
    for x in area.left()..area.right() {
        let symbol = if x == area.left() {
            left
        } else if x + 1 == area.right() {
            right
        } else {
            fill
        };
        if let Some(cell) = buf.cell_mut((x, row)) {
            cell.set_symbol(symbol).set_style(style);
        }
    }
}

/// Draws the panel into `area`: the frame, the `Game` compartment with its new game button, a
/// rule, then the sections, cut at the bottom when the panel is shorter than they are.
pub fn draw(buf: &mut Buffer, area: Rect, guide: &Guide<'_>, ctx: &ViewCtx<'_>) {
    if area.width <= 2 * SIDE || area.height <= FRAME_ROWS {
        return;
    }
    draw_frame(buf, area, ctx);
    let width = usize::from(area.width - 2 * SIDE);
    let mut game = vec![heading(GAME_TITLE_KEY, ctx)];
    game.extend(guide.game.iter().cloned());
    let rule = area.y + 1 + u16::try_from(game.len()).unwrap_or(u16::MAX);
    let last = area.bottom().saturating_sub(1);
    let top = Rect::new(
        area.x + SIDE,
        area.y + 1,
        area.width - 2 * SIDE,
        rule.min(last) - area.y - 1,
    );
    #[cfg(feature = "dev")]
    crate::headless::trace::record_lines("guide_panel", top, &game);
    Paragraph::new(game).render(top, buf);
    if let Some(rect) = new_game::button(area) {
        let segments = [Segment::button(BoardCommand::NewGame, new_game::text())];
        let base = ctx.theme.style(Token::Text, Token::Surface);
        footer::draw_to(buf, rect, &segments, Alignment::Left, base, ctx);
    }
    if rule + 1 >= last {
        #[cfg(feature = "dev")]
        trace::panel(area, rule, &fit_sections(guide, width, ctx, 0).parts);
        return;
    }
    draw_rule(
        buf,
        Rect::new(area.x, area.y, area.width, area.height),
        rule,
        ctx,
    );
    let rest = Rect::new(top.x, rule + 1, top.width, last - rule - 1);
    let fit = fit_sections(guide, width, ctx, usize::from(rest.height));
    #[cfg(feature = "dev")]
    {
        trace::panel(area, rule, &fit.parts);
        let listed = if fit.listed { guide.listed } else { &[] };
        trace::texts(
            rest,
            &fit.parts,
            sections(guide, usize::from(u16::MAX), ctx, fit.wrapped, listed),
        );
    }
    Paragraph::new(stacked(fit.parts, usize::from(rest.height))).render(rest, buf);
}
