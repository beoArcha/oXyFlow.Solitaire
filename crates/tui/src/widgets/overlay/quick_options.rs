//! The quick options dialog of the board: Sound, Music and the board aids (aura, target marks,
//! guide panel, possible moves panel, auto-finish, quick move). Every change takes effect at once
//! and is saved for all games. Rows and Close form one focus ring: Tab, Shift+Tab, Up and Down
//! walk it; Left and Right change a row.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::dialog::{self, Button, Geometry};
use super::{quick_aids, quick_sound};
use crate::action::Action;
use crate::audio::ChannelSettings;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::layout::InterfaceSize;
use crate::mouse::{self, contains};
use crate::screens::focus::{step, tab_forward};
use crate::screens::{Effect, ViewCtx};
use crate::settings::{Aid, Aids, Settings};
use crate::theme::Token;
use crate::widgets::sound_row::SoundRow;

const AID_ROWS: u16 = Aid::ALL.len() as u16;
const DESCRIPTION_ROWS: u16 = 2;
const BODY_ROWS: u16 = 1 + 1 + quick_sound::ROWS + AID_ROWS + 1 + DESCRIPTION_ROWS + 1;
pub(super) const SOUND: usize = 0;
pub(super) const MUSIC: usize = 1;
pub(super) const AID_START: usize = 2;
const CLOSE: usize = AID_START + Aid::ALL.len();
const RING: usize = CLOSE + 1;

/// The open dialog: Sound, Music, the board aids, audio availability and the focused element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickOptions {
    pub aids: Aids,
    pub sound: ChannelSettings,
    pub music: ChannelSettings,
    pub audio_available: bool,
    pub focus: usize,
    pub(super) refused: bool,
    pub(super) sound_rows: [SoundRow; 2],
}

impl QuickOptions {
    /// The dialog over `settings`, focused on Sound (or the first aid when sound is unavailable).
    pub fn new(settings: &Settings, audio_available: bool) -> Self {
        Self {
            aids: settings.aids(),
            sound: settings.audio.sound(),
            music: settings.audio.music.clamped(),
            audio_available,
            focus: if audio_available { SOUND } else { AID_START },
            refused: false,
            sound_rows: Default::default(),
        }
    }

    fn aid(&self) -> Option<Aid> {
        quick_aids::aid_at(self.focus)
    }

    fn press(&mut self) -> Option<Effect> {
        match self.focus {
            SOUND | MUSIC => {
                self.refused = !self.audio_available;
                None
            }
            CLOSE => Some(Effect::None),
            index => {
                quick_aids::step(self, index, true);
                None
            }
        }
    }

    fn sideways(&mut self, forward: bool) {
        match self.focus {
            SOUND | MUSIC => self.refused = !self.audio_available,
            CLOSE => {}
            index => quick_aids::step(self, index, forward),
        }
    }

    fn is_blocked(&self, index: usize) -> bool {
        (index == MUSIC && quick_sound::is_music_blocked(self))
            || quick_aids::is_blocked(&self.aids, index)
    }

    fn repair_focus(&mut self) {
        if self.focus == MUSIC && quick_sound::is_music_blocked(self) {
            self.focus = SOUND;
        } else if let Some(blocker) = quick_aids::blocking_index(&self.aids, self.focus) {
            self.focus = blocker;
        }
    }

    fn step_focus(&mut self, forward: bool) {
        self.repair_focus();
        let mut next = self.focus;
        for _ in 0..RING {
            next = step(next, RING, forward);
            if !self.is_blocked(next) {
                self.focus = next;
                return;
            }
        }
    }
}

fn buttons(state: &QuickOptions) -> Vec<Button> {
    let close = tf(
        "help.rules.close",
        &[("key", &primary_key(Action::Back).unwrap_or_default())],
    );
    vec![Button {
        label: close,
        focused: state.focus == CLOSE,
    }]
}

/// The box of the dialog, centered in `area` at `size`.
pub fn geometry_for(area: Rect, state: &QuickOptions, size: InterfaceSize) -> Geometry {
    let resolved = size.fit(|scale| scale.quick_options.box_width <= area.width);
    dialog::boxed_for(
        area,
        resolved.scale().quick_options.box_width,
        BODY_ROWS,
        &buttons(state),
        resolved,
    )
}

struct Parts {
    note: Rect,
    rows: Vec<Rect>,
    description: Rect,
    footer: Rect,
}

fn parts(body: Rect) -> Parts {
    let [note, _, list, _, description, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(quick_sound::ROWS + AID_ROWS),
        Constraint::Length(1),
        Constraint::Length(DESCRIPTION_ROWS),
        Constraint::Length(1),
    ])
    .areas(body.inner(Margin::new(1, 0)));
    let rows = (0..quick_sound::ROWS + AID_ROWS)
        .map(|index| Rect::new(list.x, list.y.saturating_add(index), list.width, 1))
        .collect();
    Parts {
        note,
        rows,
        description,
        footer,
    }
}

pub(super) fn label_width() -> usize {
    Aid::ALL
        .iter()
        .map(|aid| t(aid.label_key()))
        .chain([t("board.options.sound"), t("settings.row.music_enabled")])
        .map(|name| name.chars().count())
        .max()
        .unwrap_or_default()
}

/// The leaders between a row label and its value, two cells at least, so every value starts in the
/// same column.
pub(super) fn leaders(name: &str) -> String {
    ".".repeat(label_width().saturating_sub(name.chars().count()) + 2)
}

/// The focused row takes the selection style of the other lists (`Theme::focus`), the others the
/// dialog's text.
pub(super) fn row_style(focused: bool, ctx: &ViewCtx<'_>) -> Style {
    if focused {
        ctx.theme.focus()
    } else {
        ctx.theme.style(Token::Text, Token::Surface)
    }
}

fn footer_text() -> String {
    let key = |action| primary_key(action).unwrap_or_default();
    tf(
        "board.options.footer",
        &[
            ("up", &key(Action::Up)),
            ("down", &key(Action::Down)),
            ("left", &key(Action::Left)),
            ("right", &key(Action::Right)),
            ("select", &key(Action::Select)),
        ],
    )
}

/// Draws the dialog over `area`.
pub fn draw(frame: &mut Frame, area: Rect, state: &QuickOptions, ctx: &ViewCtx<'_>) {
    let geometry = geometry_for(area, state, ctx.settings.interface_size);
    dialog::draw_box(frame, &geometry, &t("board.options.title"), ctx);
    let parts = parts(geometry.body);
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    frame.render_widget(
        Paragraph::new(Line::styled(t("board.options.note").into_owned(), muted)),
        parts.note,
    );
    if let (Some(&sound), Some(&music)) = (parts.rows.get(SOUND), parts.rows.get(MUSIC)) {
        quick_sound::draw(frame, sound, music, state, ctx);
    }
    quick_aids::draw(frame, &parts.rows, state, area.width, ctx);
    let description = quick_sound::description(state.focus, ctx)
        .or_else(|| state.aid().map(|aid| t(aid.description_key()).into_owned()));
    if let Some(description) = description {
        frame.render_widget(
            Paragraph::new(description)
                .wrap(Wrap { trim: true })
                .style(muted),
            parts.description,
        );
    }
    frame.render_widget(
        Paragraph::new(Line::styled(footer_text(), muted)).alignment(Alignment::Center),
        parts.footer,
    );
    dialog::draw_buttons(frame, &geometry, &buttons(state), ctx);
}

/// Handles a key while the dialog is open. `None` keeps it open; `Some(effect)` closes it.
pub fn handle(state: &mut QuickOptions, key: &KeyEvent, action: Option<Action>) -> Option<Effect> {
    state.repair_focus();
    if quick_sound::key(state, key, action) {
        return None;
    }
    let action = action?;
    if let Some(forward) = tab_forward(action) {
        state.step_focus(forward);
        return None;
    }
    match action {
        Action::Up => state.step_focus(false),
        Action::Down => state.step_focus(true),
        Action::Left => state.sideways(false),
        Action::Right => state.sideways(true),
        Action::Select => return state.press(),
        Action::Back | Action::Options => return Some(Effect::None),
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
        | Action::CheckAllWinnable => {}
    }
    None
}

/// Handles a mouse event: a click on a row focuses and switches it, a click or drag on the volume
/// track sets the level, a click on Close closes it.
pub fn handle_mouse_for(
    state: &mut QuickOptions,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    state.repair_focus();
    let geometry = geometry_for(area, state, size);
    let rows = parts(geometry.body).rows;
    let sound = rows.get(SOUND).copied().unwrap_or_default();
    let music = rows.get(MUSIC).copied().unwrap_or_default();
    if quick_sound::mouse(state, sound, music, event) {
        return None;
    }
    let cell = mouse::left_press(event)?;
    if dialog::button_at(&geometry, cell).is_some() {
        state.focus = CLOSE;
        return state.press();
    }
    let offset = rows
        .iter()
        .skip(AID_START)
        .take(Aid::ALL.len())
        .position(|row| contains(*row, cell))?;
    let index = AID_START + offset;
    quick_aids::click(state, index);
    None
}
