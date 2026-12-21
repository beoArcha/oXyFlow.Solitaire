//! Mouse gestures on the board. Card gestures first put the cursor on the card or pile under the
//! pointer, then perform the same [`BoardInput`] the keyboard performs: a click picks up or drops,
//! a click on the stock draws, a double click quick-moves, a right click cancels the pick. A drag
//! is a press that picks a card, followed by a release over another pile. Wheel zoom and clicks on
//! the panel titles, new-game button, possible moves panel, seed and solver work lines are also
//! handled here. The card hit test is [`BoardGeometry::hit`](crate::layout::BoardGeometry::hit),
//! so the pointer meets the board as it is drawn.

use std::time::{Duration, Instant};

use oxysol_core::{CardId, PileRef, PileSnapshot};
use ratatui::crossterm::event::MouseEvent;
use ratatui::layout::Position;
use ratatui::style::Style;

use super::cursor::{Cursor, focusable};
use super::moves_panel::toggle_moves;
use super::winnable::{ASKED, BEST_MOVE_ASKED, WorkTarget};
use super::{BoardScreen, status, toggle_guide};
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::glyphs::Glyphs;
use crate::mouse::{left_press, left_release, right_press};
use crate::screens::{Effect, ViewCtx};
use crate::widgets::guide;

/// Longest pause between two presses on the same card that counts as a double click.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// Where the pointer is: a pile, the depth of the card in it, and the card's identity. An empty
/// slot has no card and depth `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spot {
    pile: PileRef,
    depth: usize,
    card: Option<CardId>,
}

/// The last press that landed on a card, for double-click detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LastPress {
    card: CardId,
    at: Instant,
}

/// The pointer state of the board: the last press on a card, and the pile a drag started from.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pointer {
    last: Option<LastPress>,
    drag_from: Option<PileRef>,
}

impl Pointer {
    fn is_double(&self, card: CardId, now: Instant) -> bool {
        self.last.is_some_and(|last| {
            last.card == card && now.saturating_duration_since(last.at) <= DOUBLE_CLICK
        })
    }
}

fn depth_of(snapshot: &PileSnapshot, index: usize) -> usize {
    if snapshot.pile.has_depth() {
        snapshot.cards.len().saturating_sub(index)
    } else {
        1
    }
}

impl BoardScreen {
    /// Handles a mouse event on the board: wheel zoom, clicks on panel chrome and the seed or
    /// solver work lines, left presses to pick or drop, releases to end a drag, and right presses
    /// to cancel a pick. Other events, and presses that land on nothing, do nothing.
    pub fn handle_mouse(&mut self, event: &MouseEvent, ctx: &ViewCtx<'_>) -> Effect {
        if self.session.is_none() {
            return Effect::None;
        }
        if let Some(action) = self.wheel_zoom(event) {
            return self.dispatch(action);
        }
        if let Some(cell) = left_press(event) {
            if self.on_work_stop(cell) {
                return Effect::None;
            }
            if self.on_guide_title(cell) {
                return toggle_guide(ctx);
            }
            if self.on_new_game_button(cell) {
                self.leave_panel();
                return self.dispatch(BoardInput::Command(BoardCommand::NewGame));
            }
            if self.on_moves_title(cell) {
                return toggle_moves(ctx);
            }
            if let Some(effect) = self.press_panel(cell) {
                return effect;
            }
            self.leave_panel();
            if self.on_seed(cell, ctx.now, ctx.glyphs) {
                return self.dispatch(BoardInput::Command(BoardCommand::CopySeed));
            }
            if self.on_redeal_slot(cell) {
                return self.dispatch(BoardInput::Command(BoardCommand::Redeal));
            }
            return self.press(cell, ctx.now);
        }
        if let Some(cell) = left_release(event) {
            return self.release(cell);
        }
        if right_press(event).is_some() && self.pick.is_some() {
            return self.dispatch(BoardInput::Nav(Nav::Back));
        }
        Effect::None
    }

    fn on_work_stop(&mut self, cell: (u16, u16)) -> bool {
        let point = Position::new(cell.0, cell.1);
        let on_status = self.buttons.event.is_some_and(|rect| rect.contains(point))
            && matches!(
                self.status.as_ref(),
                Some(status::StatusNote::Message(key)) if *key == ASKED || *key == BEST_MOVE_ASKED
            );
        let target = if self.work_hits.here.is_some_and(|rect| rect.contains(point)) || on_status {
            Some(WorkTarget::Here)
        } else if self.work_hits.deal.is_some_and(|rect| rect.contains(point)) {
            Some(WorkTarget::Deal)
        } else {
            None
        };
        if target.is_none() {
            return false;
        }
        self.work_stop = target;
        true
    }

    fn on_seed(&self, cell: (u16, u16), now: Instant, glyphs: &Glyphs) -> bool {
        let parts = self.chrome();
        let Some(facts) = self.facts(now, glyphs) else {
            return false;
        };
        let seed = match (parts.header, parts.guide) {
            (Some(header), _) => facts.row(header, Style::default()).seed,
            (None, Some(panel)) => facts.seed_in_box(guide::game_text(panel)),
            (None, None) => return false,
        };
        seed.contains(Position::new(cell.0, cell.1))
    }

    fn on_new_game_button(&self, cell: (u16, u16)) -> bool {
        self.chrome()
            .guide
            .and_then(guide::new_game::button)
            .is_some_and(|rect| rect.contains(Position::new(cell.0, cell.1)))
    }

    fn on_redeal_slot(&self, cell: (u16, u16)) -> bool {
        self.placed()
            .and_then(|geometry| geometry.redeal)
            .is_some_and(|rect| rect.contains(Position::new(cell.0, cell.1)))
    }

    fn on_guide_title(&self, cell: (u16, u16)) -> bool {
        self.chrome()
            .guide
            .map(guide::title_row)
            .is_some_and(|row| row.contains(Position::new(cell.0, cell.1)))
    }

    fn press(&mut self, cell: (u16, u16), now: Instant) -> Effect {
        let Some(spot) = self.spot_at(cell) else {
            self.pointer = Pointer::default();
            return Effect::None;
        };
        if spot.pile == PileRef::Stock {
            self.pointer = Pointer::default();
            self.point_at(spot);
            return self.dispatch(BoardInput::Command(BoardCommand::Stock));
        }
        let doubled = spot
            .card
            .is_some_and(|card| self.pointer.is_double(card, now));
        self.pointer.last = spot.card.map(|card| LastPress { card, at: now });
        self.point_at(spot);
        if doubled {
            self.pointer = Pointer::default();
            return self.dispatch(BoardInput::Command(BoardCommand::QuickMove));
        }
        let picking = self.pick.is_none();
        let effect = self.dispatch(BoardInput::Nav(Nav::Select));
        self.pointer.drag_from = (picking && self.pick.is_some()).then_some(spot.pile);
        effect
    }

    fn release(&mut self, cell: (u16, u16)) -> Effect {
        let Some(source) = self.pointer.drag_from.take() else {
            return Effect::None;
        };
        let Some(spot) = self.spot_at(cell) else {
            return Effect::None;
        };
        if spot.pile == source || self.pick.is_none() {
            return Effect::None;
        }
        self.point_at(spot);
        self.dispatch(BoardInput::Nav(Nav::Select))
    }

    fn point_at(&mut self, spot: Spot) {
        self.cursor = Cursor {
            pile: spot.pile,
            depth: spot.depth,
        };
    }

    fn spot_at(&self, cell: (u16, u16)) -> Option<Spot> {
        let piles = self.piles();
        let geometry = self.placed()?;
        let hit = geometry.hit(cell.0, cell.1)?;
        let snapshot = piles.iter().find(|snapshot| snapshot.pile == hit.pile)?;
        match hit.card {
            Some(index) => Some(Spot {
                pile: hit.pile,
                depth: depth_of(snapshot, index),
                card: Some(snapshot.cards.get(index)?.card.id),
            }),
            None if focusable(snapshot) => Some(Spot {
                pile: hit.pile,
                depth: 1,
                card: None,
            }),
            None => None,
        }
    }
}
