//! The modal layer: the help, guide and moves windows, quick options, the win screen and the
//! text dialogs. [`draw`] paints the open dialog over the screen; [`handle_for_size`] and
//! [`handle_mouse_for`] turn input into the [`Effect`] that closes it. Every dialog sizes itself
//! to its content and is centered in the area it is given.

mod command_line;
#[cfg(test)]
mod command_line_tests;
mod dialog;
pub(crate) use self::dialog::{NO_KEY, YES_KEY};
pub mod dock;
#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod footer_tests;
mod graphics_check;
pub mod guide_window;
mod help;
#[cfg(feature = "dev")]
pub use self::help::{SiteKeyRow, site_key_rows};
#[cfg(test)]
mod help_heading_tests;
#[cfg(test)]
mod help_height_tests;
mod help_keys;
#[cfg(test)]
mod help_rules_tests;
pub(crate) mod how_to_play;
mod modal;
#[cfg(test)]
mod modal_fixes_tests;
#[cfg(test)]
mod modal_walk_tests;
mod moves_window;

mod nav;
mod no_moves;
pub(crate) use self::no_moves::NO_WIN_TITLE_KEY;
#[cfg(test)]
mod no_moves_tests;
mod pause;
mod player_window;
mod quick_aids;
mod quick_buttons;
#[cfg(test)]
mod quick_buttons_tests;
mod quick_options;
mod quick_sound;
#[cfg(test)]
mod render_tests;
mod scroll;
mod scroll_anchor;
mod search;
#[cfg(test)]
mod search_work_tests;
#[cfg(test)]
mod separator_tests;
#[cfg(test)]
mod tab_click_tests;
#[cfg(test)]
mod tab_focus_tests;
mod tabs;
pub(crate) use self::tabs::NEXT_TAB_KEY;
#[cfg(all(test, feature = "dev"))]
mod target_tests;
#[cfg(feature = "dev")]
pub(crate) mod targets;
#[cfg(test)]
mod tests;
mod text_dialog;
mod win;
mod win_controls;
pub(crate) use self::win_controls::WON_NO_UNDO_KEY;
mod win_layout;
mod win_sound;
#[cfg(test)]
mod win_tests;

use oxysol_core::{GameFamily, GameOptions, Session};
use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;
use ratatui::widgets::{Block as FrameBlock, Clear};

pub use self::command_line::CommandLine;
#[cfg(any(test, feature = "dev"))]
use self::dialog::Geometry;
pub use self::graphics_check::GraphicsCheck;
pub use self::guide_window::{GuideContent, GuideWindow};
#[cfg(test)]
pub(crate) use self::help::sections_for_opts;
pub use self::help_keys::HelpKeys;
#[cfg(feature = "dev")]
pub use self::how_to_play::{
    Block, SiteRuleOption, SiteRulePage, SiteRuleSummary, site_rule_pages,
};
pub use self::how_to_play::{HowToPlay, RulesContext};
pub use self::modal::Modal;
pub use self::moves_window::MovesWindow;
pub use self::nav::HelpWindow;
pub use self::player_window::PlayerWindow;
pub(crate) use self::player_window::{NotPicked, NowPlaying, PieceRow, PlayerRequest, PlayerSound};
pub use self::quick_options::{QuickBoardView, QuickOptions, WinnableAnswers};
pub use self::search::SearchProgress;
pub use self::tabs::HelpTab;
pub use self::text_dialog::TextDialog;
pub use self::win::{PersonalBest, WinDialog, WinState, WinSummary};
use crate::action::{Action, BoardCommand};
use crate::effect::Effect;
use crate::layout::{InterfaceSize, chrome};
use crate::view::ViewCtx;
use crate::widgets::footer::FooterMap;
#[cfg(test)]
use crate::widgets::too_small::{MIN_HEIGHT, MIN_WIDTH};

/// Localization key of the help window's title.
pub(super) const HELP_TITLE_KEY: &str = "common.dialog.help_title";
/// Localization key of the "Close" button shared by the windows.
pub(super) const CLOSE_KEY: &str = "menu.footer.close";
/// Localization key of the "New game" button shared by overlay dialogs.
pub(super) const NEW_GAME_KEY: &str = "help.overlay.new_game";
/// Localization key of the "Menu" button shared by overlay dialogs.
pub(super) const MENU_KEY: &str = "help.overlay.menu";
/// Localization key of the "Restart" button shared by overlay dialogs.
pub(super) const RESTART_KEY: &str = "help.overlay.restart";

/// What the open window draws of the running game anew in every frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum BoardView {
    /// The window shows nothing of the game, or no game is open.
    #[default]
    None,
    Guide(GuideContent),
    Quick(QuickBoardView),
}

impl BoardView {
    fn guide(&self) -> Option<&GuideContent> {
        if let BoardView::Guide(content) = self {
            Some(content)
        } else {
            None
        }
    }

    fn answers(&self) -> Option<&WinnableAnswers> {
        if let BoardView::Quick(board) = self {
            board.answers.as_ref()
        } else {
            None
        }
    }
}

#[cfg(test)]
fn geometry(area: Rect, modal: &Modal) -> Geometry {
    geometry_for(area, modal, InterfaceSize::default())
}

#[cfg(any(test, feature = "dev"))]
pub(crate) fn geometry_for(area: Rect, modal: &Modal, size: InterfaceSize) -> Geometry {
    match modal {
        Modal::Help(_) => help::geometry_for(area, size),
        Modal::Guide(_) => guide_window::geometry_for(area, size),
        Modal::Moves(state) => moves_window::geometry_for(area, state, size),
        Modal::Quick(state) => quick_buttons::geometry_for(area, state, size),
        Modal::Player(state) => player_window::geometry_for(area, state, size),
        Modal::Win(dialog) => win::geometry_for(area, dialog, size),
        Modal::Text(dialog) => dialog.geometry_for(area, size),
    }
}

/// Draws `modal` over the screen and returns the mouse targets of its key line. The pause dialog first
/// clears the board, so no card shows; the header with the clock stays visible.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    modal: &Modal,
    view: &BoardView,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    if let Modal::Text(dialog) = modal
        && dialog.covers_board()
    {
        let body = chrome(area).body;
        frame.render_widget(Clear, body);
        frame.render_widget(FrameBlock::new().style(ctx.theme.base()), body);
    }
    #[cfg(feature = "dev")]
    {
        let frame_rect = geometry_for(area, modal, ctx.settings.interface_size).frame;
        crate::trace::record(
            crate::trace::TraceEntry::new(
                crate::trace::TraceRole::Modal,
                frame_rect,
                frame_rect.width,
                false,
            )
            .with_wanted_height(frame_rect.height)
            .with_tag("modal"),
        );
    }
    match modal {
        Modal::Help(state) => nav::draw(frame, area, state, ctx),
        Modal::Guide(state) => guide_window::draw(frame, area, state, view.guide(), ctx),
        Modal::Moves(state) => moves_window::draw(frame, area, state, ctx),
        Modal::Quick(state) => quick_options::draw(frame, area, state, view.answers(), ctx),
        Modal::Player(state) => player_window::draw(frame, area, state, ctx),
        Modal::Win(dialog) => win::draw(frame, area, dialog, ctx),
        Modal::Text(dialog) => {
            dialog.draw(frame, area, ctx.settings.interface_size, ctx);
            FooterMap::default()
        }
    }
}

/// The game and rule options the Rules tab opens on: the running game of `session`, or Klondike
/// with `settings` when no game is open.
pub fn rules_context(session: Option<&Session>, settings: GameOptions) -> RulesContext {
    match session {
        Some(session) => RulesContext::for_variant(session.variant(), session.options()),
        None => RulesContext::new(GameFamily::Klondike, settings),
    }
}

/// Handles a key while `modal` is open at the 100 by 30 size.
#[cfg(test)]
pub fn handle(modal: &mut Modal, key: &KeyEvent, action: Option<Action>) -> Option<Effect> {
    handle_for_size(
        modal,
        key,
        action,
        Rect::new(0, 0, MIN_WIDTH, MIN_HEIGHT),
        InterfaceSize::default(),
    )
}

/// Handles a key while `modal` is open. `None` keeps the modal open; `Some(effect)` closes it and
/// then applies `effect` (`Effect::None` just closes). `area` is the whole screen, the same area
/// [`draw`] received: the Help tabs scroll by the text rows that the box shows at this size and
/// scale.
pub fn handle_for_size(
    modal: &mut Modal,
    key: &KeyEvent,
    action: Option<Action>,
    area: Rect,
    size: InterfaceSize,
) -> Option<Effect> {
    match modal {
        Modal::Guide(state) => {
            if action == Some(Action::Board(BoardCommand::Guide)) {
                Some(Effect::None)
            } else {
                guide_window::handle(state, key, action.and_then(Action::nav))
            }
        }
        Modal::Moves(state) => {
            if action == Some(Action::Board(BoardCommand::Moves)) {
                Some(Effect::None)
            } else {
                moves_window::handle(state, key, action.and_then(Action::nav))
            }
        }
        Modal::Quick(state) => {
            if action == Some(Action::Board(BoardCommand::Options)) {
                Some(Effect::None)
            } else {
                quick_options::handle(state, key, action)
            }
        }
        Modal::Player(state) => player_window::handle(state, key, action, area),
        Modal::Win(dialog) => win::handle(dialog, key, action),
        Modal::Help(state) => nav::handle_for(state, key, action.and_then(Action::nav), area, size),
        Modal::Text(dialog) => {
            if dialog.is_pause() && action == Some(Action::Board(BoardCommand::Pause)) {
                Some(Effect::None)
            } else {
                dialog.handle(action.and_then(Action::nav))
            }
        }
    }
}

/// Handles a mouse event at the default interface scale.
#[cfg(test)]
pub fn handle_mouse(modal: &mut Modal, area: Rect, event: &MouseEvent) -> Option<Effect> {
    handle_mouse_for(modal, area, event, InterfaceSize::default())
}

/// Handles a mouse event while `modal` is open: a click on a button presses it, any other event
/// keeps the modal open. `area` is the whole screen, the same area [`draw`] received.
pub fn handle_mouse_for(
    modal: &mut Modal,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    match modal {
        Modal::Guide(state) => guide_window::handle_mouse_for(state, area, event, size),
        Modal::Moves(state) => moves_window::handle_mouse_for(state, area, event, size),
        Modal::Quick(state) => quick_options::handle_mouse_for(state, area, event, size),
        Modal::Player(state) => player_window::handle_mouse_for(state, area, event, size),
        Modal::Win(dialog) => win::handle_mouse(area, dialog, event, size),
        Modal::Help(state) => nav::handle_mouse_for(state, area, event, size),
        Modal::Text(dialog) => dialog.handle_mouse(area, event, size),
    }
}

/// Focused element target and optional index inside `modal`.
#[cfg(feature = "dev")]
pub(crate) fn dev_focus(modal: &Modal) -> (&'static str, Option<usize>) {
    match modal {
        Modal::Help(state) => match state.tab {
            HelpTab::Keys => ("help_keys", None),
            HelpTab::Rules => ("help_rules", None),
            HelpTab::CommandLine => ("help_command_line", None),
        },
        Modal::Guide(_) => ("close", None),
        Modal::Moves(s) => ("moves_entry", Some(s.focus)),
        Modal::Quick(s) => ("quick_option", Some(s.focus)),
        Modal::Player(s) => s.dev_focus(),
        Modal::Win(dialog) => win::dev_focus(dialog.focus),
        Modal::Text(dialog) => dialog.dev_focus(),
    }
}

/// The index of the focused element of `modal`, or 0 for a window that tracks no focused entry.
pub(crate) fn focus_index(modal: &Modal) -> usize {
    match modal {
        Modal::Quick(s) => s.focus,
        Modal::Moves(s) => s.focus,
        Modal::Player(s) => s.focus_index(),
        Modal::Win(dialog) => dialog.focus,
        Modal::Text(dialog) => dialog.focus_index(),
        Modal::Help(_) | Modal::Guide(_) => 0,
    }
}

/// Whether the last input in `modal` hit an inert row or a disabled button; reading it forgets it.
pub(crate) fn take_refused(modal: &mut Modal) -> bool {
    match modal {
        Modal::Quick(state) => std::mem::take(&mut state.refused),
        Modal::Moves(state) => std::mem::take(&mut state.refused),
        Modal::Player(state) => std::mem::take(&mut state.refused),
        Modal::Win(dialog) => std::mem::take(&mut dialog.win.refused),
        Modal::Help(_) | Modal::Guide(_) | Modal::Text(_) => false,
    }
}

/// Outer frame rectangle of `modal` in `area` using the exact layout functions drawing uses.
#[cfg(feature = "dev")]
pub(crate) fn rect_for(
    area: Rect,
    modal: &Modal,
    dock_side: crate::settings::DockSide,
    size: InterfaceSize,
) -> Option<Rect> {
    if crate::widgets::too_small::is_too_small(area) {
        return None;
    }
    if dock::dock_view::is_dockable(modal)
        && let Some((rect, _)) = dock::split_for(area, dock_side, size)
    {
        return Some(rect);
    }
    Some(geometry_for(area, modal, size).frame)
}
