//! The possible moves panel of the board: the list of entries read from [`BOARD_ENTRIES`], its
//! place in the Tab order, and the window that replaces it on a Compact screen. The legal moves
//! come from the engine and refusal reasons come from `moves_reasons`; no rule is decided here.

mod entries;

use oxysol_core::PileRef;

use self::entries::satisfied_in_panel;
use super::BoardScreen;
use super::cursor::{Cursor, cycle_edge, end_pile, step_target, target_piles};
use super::moves_reasons::reason_key;
use super::status;
use crate::action::{BoardInput, Nav};
use crate::audio::SoundCue;
use crate::board_entries::{BOARD_ENTRIES, Listed};
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::i18n::t;
use crate::input::primary_key;
use crate::settings::{Aid, CarryNavigation};
use crate::view::ViewCtx;
use crate::widgets::focus::step;
use crate::widgets::moves::MoveEntry;

/// The request to show the moves panel when it is hidden and to hide it when it is shown, saved
/// with the settings for all games.
pub(super) fn toggle_moves(ctx: &ViewCtx<'_>) -> Effect {
    Effect::Apply(
        ctx.settings
            .with_aids(Aid::MovesPanel.toggled(&ctx.settings.aids())),
    )
}

impl BoardScreen {
    /// Whether the side panel is drawn: the last draw gave the screen room for it.
    pub(super) fn moves_shown(&self) -> bool {
        self.drawn.chrome.moves.is_some()
    }

    /// The entries of the side panel, active when the guidance lists them as usable. Stock and
    /// waste rows whose requirement or waste key is off are omitted, and Select is omitted while
    /// the cursor is on the stock. Empty without a game and while the board is covered.
    pub fn move_entries(&self) -> Vec<MoveEntry> {
        self.entries_listed(&[Listed::PanelAndWindow])
    }

    /// The entries of the window: those of the panel, and the ones that only the window lists.
    pub fn window_entries(&self) -> Vec<MoveEntry> {
        self.entries_listed(&[Listed::PanelAndWindow, Listed::Window])
    }

    fn entries_listed(&self, lists: &[Listed]) -> Vec<MoveEntry> {
        let (Some(session), Some(guidance)) = (self.session.as_ref(), self.guidance()) else {
            return Vec::new();
        };
        let piles = self.piles();
        let variant = session.variant();
        BOARD_ENTRIES
            .iter()
            .filter(|entry| {
                lists.contains(&entry.listed)
                    && satisfied_in_panel(
                        entry.requires,
                        variant,
                        session.options(),
                        &piles,
                        self.drawn.aids.waste_key,
                    )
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

    /// The window of the entries, for a screen too narrow for the panel.
    pub(super) fn open_moves_window(&self) -> Effect {
        Effect::Open(DialogRequest::Moves)
    }

    /// Takes the focus away from the panel, back to the board.
    pub(super) fn leave_panel(&mut self) {
        self.panel_focus = None;
    }

    pub(super) fn no_targets(&mut self) {
        self.set_message(status::NO_TARGETS);
        self.cue(SoundCue::Illegal);
    }

    fn next_board_focus(&mut self, forward: bool) -> Option<(PileRef, bool)> {
        if let Some(pick) = self
            .pick
            .as_ref()
            .filter(|_| self.drawn.carry_navigation == CarryNavigation::TargetsOnly)
        {
            let targets = target_piles(&pick.choices, pick.source, self.placed());
            let next = step_target(&targets, self.cursor.pile, self.placed(), forward);
            if next.is_none() {
                self.no_targets();
            }
            return next;
        }
        let variant = self.session.as_ref()?.variant();
        let piles = self.piles();
        cycle_edge(variant, &piles, self.cursor.pile, forward)
    }

    /// Tab and Shift+Tab: the piles in reading order (or only the legal targets while carrying),
    /// then the entries of the panel, then round again. Without the panel on screen the ring is
    /// the board piles or legal targets only.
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
        let Some((pile, wrapped)) = self.next_board_focus(forward) else {
            return;
        };
        if wrapped && self.moves_shown() && entries > 0 {
            self.panel_focus = Some(if forward { 0 } else { entries - 1 });
        } else {
            self.cursor = Cursor { pile, depth: 1 };
        }
    }

    fn enter_piles(&mut self, forward: bool) {
        if let Some(pick) = self
            .pick
            .as_ref()
            .filter(|_| self.drawn.carry_navigation == CarryNavigation::TargetsOnly)
        {
            let targets = target_piles(&pick.choices, pick.source, self.placed());
            let target = if forward {
                targets.first()
            } else {
                targets.last()
            };
            match target {
                Some(&pile) => self.cursor = Cursor { pile, depth: 1 },
                None => self.no_targets(),
            }
            return;
        }
        let Some(variant) = self.session.as_ref().map(|session| session.variant()) else {
            return;
        };
        let piles = self.piles();
        if let Some(pile) = end_pile(variant, &piles, !forward) {
            self.cursor = Cursor { pile, depth: 1 };
        }
    }

    /// A key while the panel has the focus: Up and Down choose an entry, Enter and Space run it,
    /// Esc and Left and Right return to the board. `None` for any other action, which the board
    /// handles as usual.
    pub(super) fn panel_key(&mut self, action: BoardInput) -> Option<Effect> {
        let index = self.panel_focus.filter(|_| self.moves_shown())?;
        let entries = self.move_entries();
        let nav = match action {
            BoardInput::Nav(nav) => nav,
            BoardInput::Command(_) => return None,
        };
        match nav {
            Nav::Up => {
                self.panel_focus = Some(index.saturating_sub(1));
                Some(Effect::None)
            }
            Nav::Down => {
                self.panel_focus = Some((index + 1).min(entries.len().saturating_sub(1)));
                Some(Effect::None)
            }
            Nav::Select => Some(self.run_entry(entries.get(index))),
            Nav::Back | Nav::Left | Nav::Right => {
                self.leave_panel();
                if nav == Nav::Back && self.pick.is_some() {
                    return None;
                }
                Some(Effect::None)
            }
            Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => None,
        }
    }

    /// Runs an entry as its key would. An inactive entry does nothing but say so.
    pub(super) fn run_entry(&mut self, entry: Option<&MoveEntry>) -> Effect {
        let Some(entry) = entry else {
            return Effect::None;
        };
        if !entry.active {
            self.set_message(status::NOT_POSSIBLE);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        if matches!(entry.action, BoardInput::Nav(Nav::Select | Nav::Back)) {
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

    /// The title row of the panel, which a click hides.
    pub(super) fn moves_title_rect(&self) -> Option<ratatui::layout::Rect> {
        self.chrome().moves.map(crate::widgets::moves::title_row)
    }
}
