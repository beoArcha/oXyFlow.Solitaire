//! The guide panel beside the board: a framed panel with its title in the top border, a `Game`
//! compartment with the game information and the new game button on top, then the `Goal`,
//! `Keys`, `Mouse` and `Legend` sections, of which a short panel shows what [`fit`] chooses. It never repeats a fact of the controls strip under the board: what is focused and
//! what can be done now live there, the panel holds the game facts and the fixed reference.

mod fit;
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

use self::fit::{Part, stacked};
use oxysol_core::{GameOptions, Variant};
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
use crate::theme::Token;
use crate::view::ViewCtx;

/// Columns the frame and the padding take on each side of the text.
pub(super) const SIDE: u16 = 2;
/// Rows the frame takes at the top and at the bottom.
pub(super) const FRAME_ROWS: u16 = 2;

/// The localization key of the `Game` compartment's heading.
const GAME_TITLE_KEY: &str = "board.guide.game_title";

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
    pub options: GameOptions,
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

/// Every line of the guide, for the window: the `Game` facts, then every section, a blank row
/// between them.
pub fn window_lines(guide: &Guide<'_>, width: usize, ctx: &ViewCtx<'_>) -> Vec<Line<'static>> {
    let mut game = vec![heading(GAME_TITLE_KEY, ctx)];
    game.extend(guide.game.iter().cloned());
    let mut all = vec![Part::new(game)];
    all.extend(fit::all(guide, width, ctx));
    all.push(Part::new(section(
        "board.guide.winnable_title",
        keys::winnable_note(guide.wins, width, ctx),
        ctx,
    )));
    stacked(all, usize::MAX)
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
    crate::trace::record_lines("guide_panel", top, &game);
    Paragraph::new(game).render(top, buf);
    if let Some(rect) = new_game::button(area) {
        let segments = [Segment::button(BoardCommand::NewGame, new_game::text())];
        let base = ctx.theme.style(Token::Text, Token::Surface);
        footer::draw_to(buf, rect, &segments, Alignment::Left, base, ctx);
    }
    if rule + 1 >= last {
        #[cfg(feature = "dev")]
        trace::panel(area, rule, &fit::fit(guide, width, ctx, 0).parts);
        return;
    }
    draw_rule(
        buf,
        Rect::new(area.x, area.y, area.width, area.height),
        rule,
        ctx,
    );
    let rest = Rect::new(top.x, rule + 1, top.width, last - rule - 1);
    let fit = fit::fit(guide, width, ctx, usize::from(rest.height));
    #[cfg(feature = "dev")]
    {
        trace::panel(area, rule, &fit.parts);
        trace::texts(rest, &fit.parts, fit.whole);
    }
    Paragraph::new(stacked(fit.parts, usize::from(rest.height))).render(rest, buf);
}
