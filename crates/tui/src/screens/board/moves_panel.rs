//! The possible moves panel of the board: the list of entries read from [`BOARD_ENTRIES`], its
//! place in the Tab order, and the window that replaces it on a Compact screen. The legal moves
//! come from the engine; nothing is decided here.

mod entries;

pub(crate) use entries::{
    BOARD_ENTRIES, BoardEntry, LabelRule, Requirement, Surface, board_entry, stock_label_key,
};

use oxysol_core::{PileRef, Session};

use super::BoardScreen;
use super::choices::quick;
use super::cursor::{Cursor, cycle_edge, end_pile};
use super::moves_reasons::{Reason, pile_len, reason_key, stock_reason};
use super::status;
use crate::action::Action;
use crate::app::Modal;
use crate::audio::SoundCue;
use crate::i18n::t;
use crate::input::primary_key;
use crate::layout::Class;
use crate::screens::focus::step;
use crate::screens::{Effect, ViewCtx};
use crate::settings::{Aid, WasteKey};
use crate::widgets::moves::MoveEntry;
use crate::widgets::overlay::MovesWindow;
use entries::ReasonRule;

/// The request to show the moves panel when it is hidden and to hide it when it is shown, saved
/// with the settings for all games.
pub(super) fn toggle_moves(ctx: &ViewCtx<'_>) -> Effect {
    Effect::Apply(
        ctx.settings
            .with_aids(Aid::MovesPanel.toggled(&ctx.settings.aids())),
    )
}

impl BoardScreen {
    /// Whether the side panel is drawn: the setting is on and the screen has room for it.
    pub(super) fn moves_shown(&self) -> bool {
        self.moves_panel
            && Class::of_for(self.screen, &self.interface_size.scale().chrome) != Class::Compact
    }

    /// Every board action as an entry, active when the guidance lists it as usable; an action for a
    /// stock or a waste move the game does not allow is left out. Empty without a game and while
    /// the board is covered.
    pub fn move_entries(&self) -> Vec<MoveEntry> {
        let (Some(session), Some(guidance)) = (self.session.as_ref(), self.guidance()) else {
            return Vec::new();
        };
        let piles = self.piles();
        let variant = session.variant();
        BOARD_ENTRIES
            .iter()
            .filter(|entry| {
                entry.in_panel
                    && entry
                        .requires
                        .satisfied_in_panel(variant, &piles, self.waste_key)
            })
            .filter_map(|entry| {
                let label = self.panel_label(session, entry.label)?;
                let active = guidance.usable.contains(&entry.action);
                Some(MoveEntry {
                    action: entry.action,
                    label: t(label).into_owned(),
                    key: primary_key(entry.action).unwrap_or_default(),
                    active,
                    reason: (!active).then(|| {
                        t(reason_key(self.reason_for(session, entry.reason))).into_owned()
                    }),
                })
            })
            .collect()
    }

    fn panel_label(&self, session: &Session, rule: LabelRule) -> Option<&'static str> {
        let stock = session.variant().spec().stock;
        match rule {
            LabelRule::Stock => Some(stock_label_key(stock, Surface::Panel)),
            LabelRule::Select if self.pick.is_some() => Some("board.moves.label.drop"),
            LabelRule::Select if self.cursor.pile == PileRef::Stock => {
                Some(stock_label_key(stock, Surface::Panel))
            }
            LabelRule::Select => Some("board.moves.label.pick_up"),
            LabelRule::QuickMove if self.quick_move && self.quick_to_foundation() => {
                Some("board.moves.label.foundation")
            }
            LabelRule::QuickMove => Some("board.moves.label.quick"),
            LabelRule::WasteQuickMove => self.waste_key.display().map(|display| {
                if self.quick_move && self.waste_quick_to_foundation(session) {
                    display.moves_foundation_key
                } else {
                    display.moves_key
                }
            }),
            LabelRule::Fixed { panel, .. } => panel,
        }
    }

    fn quick_to_foundation(&self) -> bool {
        let best = match &self.pick {
            Some(pick) => quick(&pick.choices),
            None => self
                .candidates(self.cursor.pile, self.cursor.depth)
                .ok()
                .and_then(|(_, found)| quick(&found)),
        };
        best.and_then(|choice| choice.target)
            .is_some_and(PileRef::is_foundation)
    }

    fn waste_quick_to_foundation(&self, session: &Session) -> bool {
        let target = self
            .waste_move(&session.game().legal_moves())
            .and_then(|choice| choice.target);
        target.is_some_and(PileRef::is_foundation)
    }

    fn reason_for(&self, session: &Session, rule: ReasonRule) -> Reason {
        if session.game().is_won() {
            return Reason::Won;
        }
        let carrying = self.pick.is_some();
        match rule {
            ReasonRule::Stock => {
                if carrying {
                    Reason::Carrying
                } else {
                    stock_reason(session)
                }
            }
            ReasonRule::Select => {
                if !carrying && self.cursor.pile == PileRef::Stock {
                    stock_reason(session)
                } else {
                    Reason::NothingHere
                }
            }
            ReasonRule::QuickMove => {
                if self.quick_move {
                    Reason::NoQuick
                } else {
                    Reason::QuickOff
                }
            }
            ReasonRule::WasteQuickMove => self.waste_reason(session, carrying),
            ReasonRule::CarryingThen(fallback) => {
                if carrying {
                    Reason::Carrying
                } else {
                    fallback
                }
            }
            ReasonRule::Undo(fallback) => {
                if !self.undo_allowed {
                    Reason::UndoOff
                } else if carrying {
                    Reason::Carrying
                } else {
                    fallback
                }
            }
            ReasonRule::Fixed(reason) => reason,
            ReasonRule::AlwaysActive => Reason::Blocked,
        }
    }

    fn waste_reason(&self, session: &Session, carrying: bool) -> Reason {
        if !self.quick_move {
            return Reason::QuickOff;
        }
        if carrying {
            return Reason::Carrying;
        }
        let empty = pile_len(session, PileRef::Waste) == 0;
        match self.waste_key {
            WasteKey::Off => Reason::Blocked,
            WasteKey::SemiAutomatic if empty => Reason::NoWasteCard,
            WasteKey::SemiAutomatic => Reason::TargetRejects,
            WasteKey::Automatic if empty => Reason::Blocked,
            WasteKey::Automatic => Reason::NoQuick,
        }
    }

    /// The window of the entries, for a screen too narrow for the panel.
    pub(super) fn open_moves_window(&self) -> Effect {
        Effect::Open(Modal::Moves(MovesWindow::new(self.move_entries())))
    }

    /// Takes the focus away from the panel, back to the board.
    pub(super) fn leave_panel(&mut self) {
        self.panel_focus = None;
    }

    /// Tab and Shift+Tab: the piles in reading order, then the entries of the panel, then round
    /// again. Without the panel on screen the ring is the piles only.
    pub(super) fn cycle_focus(&mut self, forward: bool) {
        let entries = self.move_entries().len();
        if let Some(index) = self.panel_focus.filter(|_| self.moves_shown()) {
            let next = step(index, entries, forward);
            let wrapped = if forward {
                next <= index
            } else {
                next >= index
            };
            if wrapped {
                self.leave_panel();
                self.enter_piles(forward);
            } else {
                self.panel_focus = Some(next);
            }
            return;
        }
        self.panel_focus = None;
        let piles = self.piles();
        let Some((pile, wrapped)) = cycle_edge(&piles, self.cursor.pile, forward) else {
            return;
        };
        if wrapped && self.moves_shown() && entries > 0 {
            self.panel_focus = Some(if forward { 0 } else { entries - 1 });
        } else {
            self.cursor = Cursor { pile, depth: 1 };
        }
    }

    fn enter_piles(&mut self, forward: bool) {
        let piles = self.piles();
        if let Some(pile) = end_pile(&piles, !forward) {
            self.cursor = Cursor { pile, depth: 1 };
        }
    }

    /// A key while the panel has the focus: Up and Down choose an entry, Enter and Space run it,
    /// Esc and Left and Right return to the board. `None` for any other action, which the board
    /// handles as usual.
    pub(super) fn panel_key(&mut self, action: Action) -> Option<Effect> {
        let index = self.panel_focus.filter(|_| self.moves_shown())?;
        let entries = self.move_entries();
        match action {
            Action::Up => {
                self.panel_focus = Some(index.saturating_sub(1));
                Some(Effect::None)
            }
            Action::Down => {
                self.panel_focus = Some((index + 1).min(entries.len().saturating_sub(1)));
                Some(Effect::None)
            }
            Action::Select => Some(self.run_entry(entries.get(index))),
            Action::Back | Action::Left | Action::Right => {
                self.leave_panel();
                Some(Effect::None)
            }
            Action::FocusNext
            | Action::FocusPrevious
            | Action::PageUp
            | Action::PageDown
            | Action::Home
            | Action::End
            | Action::Quit
            | Action::ForceQuit
            | Action::Help
            | Action::Rules
            | Action::Dock
            | Action::DockFocus
            | Action::Guide
            | Action::Moves
            | Action::Options
            | Action::Stock
            | Action::QuickMove
            | Action::WasteQuickMove
            | Action::RunMore
            | Action::RunLess
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomAuto
            | Action::Undo
            | Action::Redo
            | Action::Hint
            | Action::Winnable
            | Action::Finish
            | Action::Restart
            | Action::NewGame
            | Action::Pause
            | Action::Menu
            | Action::CopySeed
            | Action::Search
            | Action::ToggleFavourite
            | Action::ToggleUndo
            | Action::ToggleWinnable
            | Action::NextTab
            | Action::PrevTab
            | Action::Listen
            | Action::CheckWinnable
            | Action::CheckAllWinnable => None,
        }
    }

    /// Runs an entry as its key would. An inactive entry does nothing but say so.
    pub(super) fn run_entry(&mut self, entry: Option<&MoveEntry>) -> Effect {
        let Some(entry) = entry else {
            return Effect::None;
        };
        if !entry.active {
            self.status = Some(status::NOT_POSSIBLE);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        if matches!(entry.action, Action::Select | Action::Back) {
            self.leave_panel();
        }
        self.dispatch(entry.action)
    }

    /// A click on the panel: the active entry under `cell` runs, any other cell does nothing.
    pub(super) fn press_panel(&mut self, cell: (u16, u16)) -> Option<Effect> {
        let action = self.moves_map.action_at(cell)?;
        self.leave_panel();
        Some(self.dispatch(action))
    }

    /// Whether a click at `cell` lands on the panel's title row.
    pub(super) fn on_moves_title(&self, cell: (u16, u16)) -> bool {
        self.chrome()
            .moves
            .map(crate::widgets::moves::title_row)
            .is_some_and(|row| crate::mouse::contains(row, cell))
    }
}
