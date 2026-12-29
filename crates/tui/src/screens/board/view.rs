//! Drawing of the board screen: the game information (a header row, or the `Game` box of the guide
//! panel), the board with its auras (inside the field frame in the themes that draw one), the
//! framed guide and possible moves panels, and the two rows of the controls strip.
//! Geometry comes from [`layout`], so the mouse sees the same board that is drawn.

use oxysol_core::{Move, Session, StockKind};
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
use crate::action::BoardInput;
use crate::layout;
use crate::screens::ViewCtx;
use crate::theme::{Theme, Token, table_feel};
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
    pub hint: Option<Move>,
    pub event: Option<&'a Event>,
    pub covered: bool,
    pub guidance: Option<&'a Guidance>,
    pub chrome: layout::Chrome,
    pub geometry: Option<&'a layout::BoardGeometry>,
    pub felt: &'a Theme,
    pub entries: &'a [MoveEntry],
    pub listed: &'a [BoardInput],
    pub focus: Option<usize>,
}

/// Records what the board places against what is left of it inside `pane`.
#[cfg(feature = "dev")]
fn record_board_trace(geometry: &layout::BoardGeometry, pane: Rect) {
    for whole in &geometry.whole {
        crate::trace::record(
            crate::trace::TraceEntry::new(
                crate::trace::TraceRole::Column,
                whole.intersection(pane),
                whole.width,
                false,
            )
            .with_wanted_height(whole.height)
            .with_tag("column"),
        );
    }
}

fn draw_board(
    frame: &mut Frame,
    body: Rect,
    session: &Session,
    geometry: &layout::BoardGeometry,
    marks: &Marks,
    hint: Option<Move>,
    ctx: &ViewCtx<'_>,
) {
    let piles = session.game().piles();
    let recycle = counters::can_recycle(session);
    for (snapshot, placed) in piles.iter().zip(&geometry.piles) {
        pile::draw(frame.buffer_mut(), snapshot, placed, marks, recycle, ctx);
    }
    #[cfg(feature = "dev")]
    record_board_trace(geometry, body);
    if let Some(rect) = geometry.redeal {
        if let Some(status) = session.game().redeal_status() {
            super::redeal_slot::draw(frame.buffer_mut(), rect, status, ctx);
        } else if session.variant().spec().stock == StockKind::RefillGrid {
            let active = session.legal_moves().contains(&Move::Stock);
            let hinted = hint == Some(Move::Stock);
            super::close_gaps_slot::draw(frame.buffer_mut(), rect, active, hinted, ctx);
        }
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
        options: session.options(),
        usable,
        undo_allowed: scene.undo_allowed,
        game: &lines,
        wins: &[],
        listed: scene.listed,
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
        #[cfg(feature = "dev")]
        crate::trace::record_lines("header_row", rect, std::slice::from_ref(&row.line));
        frame.render_widget(Paragraph::new(row.line), row.area);
        super::latest::on_header(frame, rect, shown_end, ctx);
    }
    let table = ViewCtx {
        theme: scene.felt,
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
        edge::draw(frame.buffer_mut(), parts.field, ctx);
    }
    if let (Some(session), Some(geometry)) =
        (scene.session.filter(|_| !scene.covered), scene.geometry)
    {
        draw_board(
            frame,
            parts.body,
            session,
            geometry,
            scene.marks,
            scene.hint,
            &table,
        );
    }
    #[cfg(feature = "dev")]
    let board_has_focus = !scene.covered
        && scene.session.is_some()
        && scene.marks.focus.is_some()
        && scene.focus.is_none();
    #[cfg(feature = "dev")]
    crate::trace::record(
        crate::trace::TraceEntry::new(
            crate::trace::TraceRole::Pane,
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
    let listed: Vec<BoardInput> = if board.chrome().moves.is_some() {
        entries.iter().map(|entry| entry.action).collect()
    } else {
        Vec::new()
    };
    let facts = board.facts(ctx.now, ctx.glyphs);
    let event = board.event(ctx.now);
    let scene = Scene {
        session: board.session(),
        facts: facts.as_ref(),
        undo_allowed: board.undo_allowed,
        marks: &board.marks(),
        hint: board.hint,
        event: event.as_ref(),
        covered: board.covered,
        guidance: guidance.as_ref(),
        chrome: board.chrome(),
        geometry: board.placed(),
        felt: &board.drawn.felt,
        entries: &entries,
        listed: &listed,
        focus: board
            .panel_focus
            .filter(|_| board.moves_shown() && !board.other_pane_focused),
    };
    #[cfg(feature = "dev")]
    if let (Some((note, true)), Some(place)) = (
        board.card_size_note(),
        scene
            .chrome
            .guide
            .map(guide::game_text)
            .or(scene.chrome.header),
    ) {
        crate::trace::record_fallback("card size", note, place);
    }
    render(frame, &scene, ctx)
}

#[cfg(all(test, feature = "dev"))]
mod trace_tests {
    use oxysol_core::PileRef;

    use super::*;
    use crate::layout::{BoardGeometry, CardSize, InterfaceSize, PileGeometry};
    use crate::trace::capture;

    /// The board beside a window docked at the left.
    const PANE: Rect = Rect::new(30, 1, 40, 12);

    fn board(cards: Vec<Rect>, collapsed: usize, redeal: Option<Rect>) -> BoardGeometry {
        let slot = cards.first().copied().unwrap_or(Rect::new(40, 5, 7, 5));
        let mut geometry = BoardGeometry {
            card: CardSize::new(7, 5),
            scale: InterfaceSize::M,
            piles: vec![PileGeometry {
                pile: PileRef::Tableau(0),
                slot,
                area: slot,
                cards,
                collapsed,
            }],
            redeal,
            whole: Vec::new(),
        };
        geometry.clamp(PANE);
        geometry
    }

    /// Whether each recorded place is cut: it got fewer cells than it wants.
    fn cut(geometry: &BoardGeometry) -> Vec<bool> {
        let ((), trace) = capture(PANE, || record_board_trace(geometry, PANE));
        let entries = trace.entries.iter();
        entries
            .map(|entry| {
                entry.wanted_width > entry.rect.width || entry.wanted_height > entry.rect.height
            })
            .collect()
    }

    #[test]
    fn a_card_cut_at_any_side_of_its_pane_is_recorded_as_cut() {
        let cases = [
            ("left", Rect::new(28, 3, 7, 5), true),
            ("top", Rect::new(35, 0, 7, 5), true),
            ("right", Rect::new(65, 3, 7, 5), true),
            ("bottom", Rect::new(35, 10, 7, 5), true),
            ("outside at the left", Rect::new(10, 3, 7, 5), true),
            ("touching the corner", Rect::new(30, 1, 7, 5), false),
        ];
        for (side, card, expected) in cases {
            let geometry = board(vec![card], 0, None);

            assert_eq!(cut(&geometry), [expected], "{side}");
        }
    }

    #[test]
    fn a_cut_strip_of_collapsed_cards_an_empty_slot_and_a_redeal_button_are_recorded() {
        let strip = Rect::new(28, 3, 7, 1);
        let button = Rect::new(66, 3, 9, 5);

        let collapsed = board(vec![strip, Rect::new(30, 4, 7, 5)], 1, None);
        let redeal = board(Vec::new(), 0, Some(button));

        assert_eq!(cut(&collapsed), [true]);
        assert_eq!(cut(&redeal), [false, true]);
    }
}
