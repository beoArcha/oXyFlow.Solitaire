//! Mouse gestures on the board. Card gestures first put the cursor on the card or pile under the
//! pointer, then perform the same [`BoardInput`] the keyboard performs: a click picks up or drops,
//! a click on the stock draws unless its card is a target of the pick (a Pyramid pair), a double click quick-moves, a right click cancels the pick. A drag
//! is a press that picks a card, followed by a release over another pile; released where the card
//! cannot go, it goes back or stays in hand as the settings say. Wheel zoom and clicks on
//! the panel titles, new-game button, possible moves panel, seed and solver work lines are also
//! handled here. The card hit test is [`BoardGeometry::hit`](crate::layout::BoardGeometry::hit),
//! so the pointer meets the board as it is drawn.

use std::time::Duration;

use oxysol_core::{CardId, PileRef, PileSnapshot};
use ratatui::crossterm::event::MouseEvent;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;

use super::cursor::{Cursor, focusable};
use super::moves_panel::toggle_moves;
use super::rows::RowWalk;
use super::winnable::{ASKED, BEST_MOVE_ASKED, WorkTarget};
use super::{BoardScreen, status, toggle_guide};
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::clock::Instant;
use crate::effect::Effect;
use crate::glyphs::Glyphs;
use crate::mouse::{contains, left_press, left_release, right_press};
use crate::settings::WrongDrop;
use crate::view::ViewCtx;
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
pub(super) struct LastPress {
    card: CardId,
    at: Instant,
}

/// A direct play that left its pile on a single press, so the second press of a double click on
/// the same pile does not play the card uncovered underneath it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PlayedOn {
    pile: PileRef,
    at: Instant,
}

/// The state behind the cursor, forgotten at a press beside the piles and at a new deal: the last
/// press on a card, the pile a direct play just left, the pile a drag started from, and the walk
/// of the keys from row to row.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Pointer {
    pub(super) last: Option<LastPress>,
    pub(super) played: Option<PlayedOn>,
    drag_from: Option<PileRef>,
    pub(super) row_walk: Option<RowWalk>,
}

impl Pointer {
    fn is_double(&self, card: CardId, now: Instant) -> bool {
        self.last.is_some_and(|last| {
            last.card == card && now.saturating_duration_since(last.at) <= DOUBLE_CLICK
        })
    }

    fn just_played_on(&self, pile: PileRef, now: Instant) -> bool {
        self.played.is_some_and(|played| {
            played.pile == pile && now.saturating_duration_since(played.at) <= DOUBLE_CLICK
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
            let on = |rect: Option<Rect>| rect.is_some_and(|rect| contains(rect, cell));
            if on(self.guide_title_rect()) {
                return toggle_guide(ctx);
            }
            if on(self.new_game_rect()) {
                self.leave_panel();
                return self.dispatch(BoardInput::Command(BoardCommand::NewGame));
            }
            if on(self.moves_title_rect()) {
                return toggle_moves(ctx);
            }
            if let Some(effect) = self.press_panel(cell) {
                return effect;
            }
            self.leave_panel();
            if on(self.seed_rect(ctx.now, ctx.glyphs)) {
                return self.dispatch(BoardInput::Command(BoardCommand::CopySeed));
            }
            if on(self.redeal_rect()) {
                let cmd = if self.is_refill_grid() {
                    BoardCommand::Stock
                } else {
                    BoardCommand::Redeal
                };
                return self.dispatch(BoardInput::Command(cmd));
            }
            return self.press(cell, ctx.now);
        }
        if let Some(cell) = left_release(event) {
            return self.release(cell, ctx.settings.wrong_drop);
        }
        if right_press(event).is_some() && self.pick.is_some() {
            self.pointer = Pointer::default();
            return self.dispatch(BoardInput::Nav(Nav::Back));
        }
        Effect::None
    }

    fn on_work_stop(&mut self, cell: (u16, u16)) -> bool {
        let point = Position::new(cell.0, cell.1);
        let on_status = self
            .status_stop_rect()
            .is_some_and(|rect| rect.contains(point));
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

    /// The status line while it names a solver check that a click on it stops.
    pub(super) fn status_stop_rect(&self) -> Option<Rect> {
        let names_work = matches!(
            self.status.as_ref(),
            Some(status::StatusNote::Message(key)) if *key == ASKED || *key == BEST_MOVE_ASKED
        );
        self.buttons.event.filter(|_| names_work)
    }

    pub(super) fn seed_rect(&self, now: Instant, glyphs: &Glyphs) -> Option<Rect> {
        let parts = self.chrome();
        let facts = self.facts(now, glyphs)?;
        match (parts.header, parts.guide) {
            (Some(header), _) => Some(facts.row(header, Style::default()).seed),
            (None, Some(panel)) => Some(facts.seed_in_box(guide::game_text(panel))),
            (None, None) => None,
        }
    }

    pub(super) fn new_game_rect(&self) -> Option<Rect> {
        self.chrome().guide.and_then(guide::new_game::button)
    }

    pub(super) fn redeal_rect(&self) -> Option<Rect> {
        self.placed().and_then(|geometry| geometry.redeal)
    }

    pub(super) fn guide_title_rect(&self) -> Option<Rect> {
        self.chrome().guide.map(guide::title_row)
    }

    fn press(&mut self, cell: (u16, u16), now: Instant) -> Effect {
        let Some(spot) = self.spot_at(cell) else {
            self.pointer = Pointer::default();
            return Effect::None;
        };
        if spot.pile == PileRef::Stock && !self.pick_fits(PileRef::Stock) {
            self.pointer = Pointer::default();
            self.point_at(spot);
            return self.dispatch(BoardInput::Command(BoardCommand::Stock));
        }
        if self.pointer.just_played_on(spot.pile, now) {
            self.pointer = Pointer::default();
            return Effect::None;
        }
        let doubled = spot
            .card
            .is_some_and(|card| self.pointer.is_double(card, now));
        self.pointer.last = spot.card.map(|card| LastPress { card, at: now });
        self.pointer.played = None;
        self.point_at(spot);
        if doubled {
            self.pointer = Pointer::default();
            return self.dispatch(BoardInput::Command(BoardCommand::QuickMove));
        }
        let picking = self.pick.is_none();
        let moves_before = self.moves_made();
        let effect = self.dispatch(BoardInput::Nav(Nav::Select));
        if picking && self.pick.is_none() && self.moves_made() > moves_before {
            self.pointer.played = Some(PlayedOn {
                pile: spot.pile,
                at: now,
            });
        }
        self.pointer.drag_from = (picking && self.pick.is_some()).then_some(spot.pile);
        effect
    }

    fn pick_fits(&self, target: PileRef) -> bool {
        self.pick.as_ref().is_some_and(|pick| {
            pick.choices
                .iter()
                .any(|choice| choice.target == Some(target))
        })
    }

    /// Ends a drag. A release on the pile it started from is a click and keeps the pick; anywhere
    /// else the card is dropped, and a card that found no place goes back to where it was or
    /// stays in hand, as `wrong_drop` says.
    fn release(&mut self, cell: (u16, u16), wrong_drop: WrongDrop) -> Effect {
        let Some(source) = self.pointer.drag_from.take() else {
            return Effect::None;
        };
        let spot = self.spot_at(cell);
        if self.pick.is_none() || spot.is_some_and(|spot| spot.pile == source) {
            return Effect::None;
        }
        self.pointer = Pointer::default();
        let Some(spot) = spot else {
            if wrong_drop == WrongDrop::Back {
                self.pick = None;
            }
            return Effect::None;
        };
        let held = self.cursor;
        self.point_at(spot);
        let effect = self.dispatch(BoardInput::Nav(Nav::Select));
        if self.pick.is_some() {
            self.cursor = held;
            if wrong_drop == WrongDrop::Back {
                self.pick = None;
            }
        }
        effect
    }

    /// Ends a drag without its release: the card stays picked up, and a click drops it.
    pub(crate) fn forget_drag(&mut self) {
        self.pointer.drag_from = None;
    }

    fn point_at(&mut self, spot: Spot) {
        self.pointer.row_walk = None;
        self.cursor = Cursor {
            pile: spot.pile,
            depth: spot.depth,
        };
    }

    fn spot_at(&self, cell: (u16, u16)) -> Option<Spot> {
        let variant = self.session.as_ref()?.variant();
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
            None if focusable(variant, snapshot) => Some(Spot {
                pile: hit.pile,
                depth: 1,
                card: None,
            }),
            None => None,
        }
    }
}
