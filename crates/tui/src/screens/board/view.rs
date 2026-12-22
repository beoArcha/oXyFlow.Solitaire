//! Drawing of the board screen: the game information (a header row, or the `Game` box of the guide
//! panel), the board with its auras (inside the field frame in the themes that draw one), the
//! framed guide and possible moves panels, and the two rows of the controls strip.
//! Geometry comes from [`layout`], so the mouse sees the same board that is drawn.

use oxysol_core::Session;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};

use super::controls;
use super::guidance::Guidance;
use super::header::Facts;
use super::state::WorkHits;
use super::status::Event;
use super::{BoardScreen, counters};
use crate::layout;
use crate::screens::ViewCtx;
use crate::theme::{Token, table_feel};
use crate::widgets::guide::{self, Guide};
use crate::widgets::moves::{self, MoveEntry, PanelMap};
use crate::widgets::pile::{self, Marks};
use crate::widgets::{aura, edge};

/// What the board screen shows: the game, its facts, the highlights and the last event.
pub(super) struct Scene<'a> {
    pub session: Option<&'a Session>,
    pub facts: Option<&'a Facts>,
    pub undo_allowed: bool,
    pub marks: &'a Marks,
    pub event: Option<&'a Event>,
    pub covered: bool,
    pub guidance: Option<&'a Guidance>,
    pub chrome: layout::Chrome,
    pub geometry: Option<&'a layout::BoardGeometry>,
    pub entries: &'a [MoveEntry],
    pub focus: Option<usize>,
}

#[cfg(feature = "dev")]
fn record_pile_trace(
    snapshot: &oxysol_core::PileSnapshot,
    placed: &layout::PileGeometry,
    card: layout::CardSize,
) {
    let (rect, wanted_width, wanted_height) = if snapshot.cards.is_empty() {
        if snapshot.pile.is_pyramid() {
            (placed.area, 0, 0)
        } else {
            (placed.slot, card.width, card.height)
        }
    } else {
        let w = placed.cards.last().map_or(0, |last| {
            last.x
                .saturating_sub(placed.area.x)
                .saturating_add(card.width)
        });
        let h = placed.cards.last().map_or(0, |last| {
            last.y
                .saturating_sub(placed.area.y)
                .saturating_add(card.height)
        });
        (placed.area, w, h)
    };
    crate::headless::trace::record(
        crate::headless::trace::TraceEntry::new(
            crate::headless::trace::TraceRole::Column,
            rect,
            wanted_width,
            false,
        )
        .with_wanted_height(wanted_height)
        .with_tag("column"),
    );
}

fn draw_board(
    frame: &mut Frame,
    body: Rect,
    session: &Session,
    geometry: &layout::BoardGeometry,
    marks: &Marks,
    ctx: &ViewCtx<'_>,
) {
    let piles = session.game().piles();
    let recycle = counters::can_recycle(session);
    for (snapshot, placed) in piles.iter().zip(&geometry.piles) {
        pile::draw(frame.buffer_mut(), snapshot, placed, marks, recycle, ctx);
        #[cfg(feature = "dev")]
        record_pile_trace(snapshot, placed, geometry.card);
    }
    if let (Some(rect), Some(status)) = (geometry.redeal, session.game().redeal_status()) {
        super::redeal_slot::draw(frame.buffer_mut(), rect, status, ctx);
    }
    aura::draw(frame.buffer_mut(), body, geometry, marks, ctx);
}

fn cover(slot: &mut Option<Rect>, rect: Rect) {
    *slot = Some(match *slot {
        None => rect,
        Some(old) => {
            let top = old.y.min(rect.y);
            let bottom = old.bottom().max(rect.bottom());
            Rect::new(
                old.x.min(rect.x),
                top,
                old.width.max(rect.width),
                bottom - top,
            )
        }
    });
}

fn draw_panel(frame: &mut Frame, rect: Rect, scene: &Scene<'_>, ctx: &ViewCtx<'_>) -> WorkHits {
    let mut hits = WorkHits::default();
    let (Some(session), Some(facts)) = (scene.session, scene.facts) else {
        return hits;
    };
    let style = ctx.theme.style(Token::Text, Token::Surface);
    let text = guide::game_text(rect);
    let boxed = facts.box_lines(usize::from(text.width), style);
    let (deal_at, here_at) = facts.answer_indices();
    for (row, item) in boxed.iter().enumerate() {
        let Ok(offset) = u16::try_from(row) else {
            break;
        };
        let line_rect =
            Rect::new(text.x, text.y.saturating_add(offset), text.width, 1).intersection(rect);
        if item.fact.is_some_and(|index| Some(index) == deal_at) {
            cover(&mut hits.deal, line_rect);
        }
        if item.fact.is_some_and(|index| Some(index) == here_at) {
            cover(&mut hits.here, line_rect);
        }
    }
    let lines: Vec<Line<'static>> = boxed.into_iter().map(|item| item.line).collect();
    let usable = scene.guidance.map_or(&[][..], |guidance| &guidance.usable);
    let panel = Guide {
        variant: session.variant(),
        usable,
        undo_allowed: scene.undo_allowed,
        game: &lines,
        wins: &[],
    };
    guide::draw(frame.buffer_mut(), rect, &panel, ctx);
    super::latest::on_game_box(frame, rect, ctx);
    hits
}

/// Draws the whole board screen into the parts of `scene.chrome`.
pub(super) fn render(
    frame: &mut Frame,
    scene: &Scene<'_>,
    ctx: &ViewCtx<'_>,
) -> (controls::Buttons, PanelMap, WorkHits) {
    let parts = scene.chrome;
    let mut hits = WorkHits::default();
    if let (Some(rect), Some(facts)) = (parts.header, scene.facts) {
        let row = facts.row(rect, ctx.theme.style(Token::Accent, Token::Background));
        hits.deal = row.deal;
        hits.here = row.here;
        let shown_end = row
            .area
            .x
            .saturating_add(u16::try_from(row.line.width()).unwrap_or(u16::MAX));
        frame.render_widget(Paragraph::new(row.line), row.area);
        super::latest::on_header(frame, rect, shown_end, ctx);
    }
    let felt = ctx.theme.with_table(ctx.settings.table_colour);
    let table = ViewCtx {
        theme: &felt,
        ..*ctx
    };
    frame.render_widget(
        Block::new().style(table.theme.style(Token::TableText, Token::Table)),
        parts.body,
    );
    table_feel::draw(
        frame.buffer_mut(),
        parts.body,
        table.theme,
        ctx.settings.table_feel,
        ctx.glyphs.unicode,
    );
    if table.theme.field_edge() {
        edge::draw(frame.buffer_mut(), parts.field, &table);
    }
    if let (Some(session), Some(geometry)) =
        (scene.session.filter(|_| !scene.covered), scene.geometry)
    {
        draw_board(frame, parts.body, session, geometry, scene.marks, &table);
    }
    #[cfg(feature = "dev")]
    let board_has_focus = !scene.covered
        && scene.session.is_some()
        && scene.marks.focus.is_some()
        && scene.focus.is_none();
    #[cfg(feature = "dev")]
    crate::headless::trace::record(
        crate::headless::trace::TraceEntry::new(
            crate::headless::trace::TraceRole::Pane,
            parts.field,
            parts.field.width,
            board_has_focus,
        )
        .with_wanted_height(parts.field.height)
        .with_tag("board_pane"),
    );
    let buttons = controls::draw(
        frame,
        parts.now,
        parts.possible,
        scene.guidance,
        scene.event.filter(|_| !scene.covered),
        ctx,
    );
    if let Some(rect) = parts.guide {
        let panel_hits = draw_panel(frame, rect, scene, ctx);
        if let Some(deal) = panel_hits.deal {
            cover(&mut hits.deal, deal);
        }
        if let Some(here) = panel_hits.here {
            cover(&mut hits.here, here);
        }
    }
    let panel = parts.moves.map_or_else(PanelMap::default, |rect| {
        moves::draw(frame.buffer_mut(), rect, scene.entries, scene.focus, ctx)
    });
    (buttons, panel, hits)
}

pub(super) fn draw(
    frame: &mut Frame,
    board: &BoardScreen,
    ctx: &ViewCtx<'_>,
) -> (controls::Buttons, PanelMap, WorkHits) {
    let guidance = board.guidance();
    let entries = board.move_entries();
    let facts = board.facts(ctx.now, ctx.glyphs);
    let event = board.event(ctx.now);
    let scene = Scene {
        session: board.session(),
        facts: facts.as_ref(),
        undo_allowed: board.undo_allowed,
        marks: &board.marks(),
        event: event.as_ref(),
        covered: board.covered,
        guidance: guidance.as_ref(),
        chrome: board.chrome(),
        geometry: board.placed(),
        entries: &entries,
        focus: board
            .panel_focus
            .filter(|_| board.moves_shown() && !board.other_pane_focused),
    };
    render(frame, &scene, ctx)
}
