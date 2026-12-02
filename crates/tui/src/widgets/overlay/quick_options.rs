//! The quick options dialog of the board: the aids (aura, target marks, guide panel, possible moves
//! panel, auto-finish, quick move) of the running game, the sound switch and the master volume. An
//! aid change takes effect at once: the dialog holds the choices and the application copies them to
//! the game after every key or click. The sound rows change the settings at once for every game.
//! "Save as default" makes the aids the defaults of the Settings screen. Rows, "Save as default" and
//! Close form one focus ring: Tab, Shift+Tab, Up and Down walk it; Left and Right change a row.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Alignment, Constraint, Layout, Margin, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::dialog::{self, Button, Geometry};
use super::quick_sound;
use crate::action::Action;
use crate::audio::SILENT;
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::layout::InterfaceSize;
use crate::mouse::{self, contains};
use crate::screens::focus::{marker, step, tab_forward};
use crate::screens::{Effect, ViewCtx};
use crate::settings::{Aid, Aids, Settings};
use crate::theme::Token;
use crate::widgets::slider::Slider;

const AID_ROWS: u16 = Aid::ALL.len() as u16;
const DESCRIPTION_ROWS: u16 = 2;
const BODY_ROWS: u16 = 1 + 1 + AID_ROWS + quick_sound::ROWS + 1 + DESCRIPTION_ROWS + 1;
pub(super) const SOUND: usize = Aid::ALL.len();
pub(super) const VOLUME: usize = SOUND + 1;
const SAVE: usize = VOLUME + 1;
const CLOSE: usize = SAVE + 1;
const RING: usize = CLOSE + 1;

/// The open dialog: the choices of the running game, the sound switch and level, and the focused
/// element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickOptions {
    pub aids: Aids,
    /// Whether all sound is on.
    pub enabled: bool,
    /// The master level the player set; it stays as it is while the sound is off.
    pub volume: u8,
    pub focus: usize,
    pub(super) slider: Slider,
}

impl QuickOptions {
    /// The dialog over `settings`, focused on the first row.
    pub fn new(settings: &Settings) -> Self {
        Self {
            aids: settings.aids(),
            enabled: settings.audio.enabled,
            volume: settings.audio.master.min(100),
            focus: 0,
            slider: Slider::default(),
        }
    }

    /// The level the rows draw and step from: 0 while the sound is off.
    pub(super) fn shown_volume(&self) -> u8 {
        if self.enabled { self.volume } else { SILENT }
    }

    /// Sets the level. A level above 0 switches the sound on; a level of 0 leaves the switch as it is.
    pub(super) fn set_volume(&mut self, value: u8) {
        let value = value.min(100);
        if value > SILENT {
            self.enabled = true;
        }
        self.volume = value;
    }

    fn aid(&self) -> Option<Aid> {
        Aid::ALL.get(self.focus).copied()
    }

    fn switch(&mut self, index: usize) {
        if let Some(aid) = Aid::ALL.get(index) {
            self.aids = aid.toggled(&self.aids);
        }
    }

    fn press(&mut self) -> Option<Effect> {
        match self.focus {
            SOUND => {
                quick_sound::toggle(self);
                None
            }
            VOLUME => None,
            SAVE => Some(Effect::SaveAids),
            CLOSE => Some(Effect::None),
            index => {
                self.switch(index);
                None
            }
        }
    }

    fn sideways(&mut self) {
        match self.focus {
            SOUND => quick_sound::toggle(self),
            VOLUME => {}
            SAVE => self.focus = CLOSE,
            CLOSE => self.focus = SAVE,
            index => self.switch(index),
        }
    }
}

fn buttons(state: &QuickOptions) -> Vec<Button> {
    let close = tf(
        "help.rules.close",
        &[("key", &primary_key(Action::Back).unwrap_or_default())],
    );
    vec![
        Button {
            label: t("board.options.save").into_owned(),
            focused: state.focus == SAVE,
        },
        Button {
            label: close,
            focused: state.focus == CLOSE,
        },
    ]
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
        Constraint::Length(AID_ROWS + quick_sound::ROWS),
        Constraint::Length(1),
        Constraint::Length(DESCRIPTION_ROWS),
        Constraint::Length(1),
    ])
    .areas(body.inner(Margin::new(1, 0)));
    let rows = (0..AID_ROWS + quick_sound::ROWS)
        .map(|index| Rect::new(list.x, list.y.saturating_add(index), list.width, 1))
        .collect();
    Parts {
        note,
        rows,
        description,
        footer,
    }
}

/// The widest label of the dialog: an aid, the sound switch or the master volume.
pub(super) fn label_width() -> usize {
    Aid::ALL
        .iter()
        .map(|aid| t(aid.label_key()))
        .chain([t("board.options.sound"), t("settings.row.master")])
        .map(|name| name.chars().count())
        .max()
        .unwrap_or_default()
}

/// The leaders between a row label and its value, two cells at least, so every value starts in the
/// same column.
pub(super) fn leaders(name: &str) -> String {
    ".".repeat(label_width().saturating_sub(name.chars().count()) + 2)
}

fn row_text(
    aid: Aid,
    state: &QuickOptions,
    focused: bool,
    columns: u16,
    ctx: &ViewCtx<'_>,
) -> String {
    let name = t(aid.label_key()).into_owned();
    let leaders = leaders(&name);
    let value = aid.value_for_size(&state.aids, columns, ctx.settings.interface_size);
    format!("{} {name} {leaders} {value}", marker(ctx, focused))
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
    for (index, (aid, row)) in Aid::ALL.iter().zip(&parts.rows).enumerate() {
        let focused = index == state.focus;
        let text = row_text(*aid, state, focused, area.width, ctx);
        frame.render_widget(
            Paragraph::new(Line::styled(text, row_style(focused, ctx))),
            *row,
        );
    }
    if let (Some(&sound), Some(&volume)) = (parts.rows.get(SOUND), parts.rows.get(VOLUME)) {
        quick_sound::draw(frame, sound, volume, state, ctx);
    }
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
    if quick_sound::key(state, key, action) {
        return None;
    }
    let action = action?;
    if let Some(forward) = tab_forward(action) {
        state.focus = step(state.focus, RING, forward);
        return None;
    }
    match action {
        Action::Up => state.focus = step(state.focus, RING, false),
        Action::Down => state.focus = step(state.focus, RING, true),
        Action::Left | Action::Right => state.sideways(),
        Action::Select => return state.press(),
        Action::Back | Action::Options => return Some(Effect::None),
        _ => {}
    }
    None
}

/// Handles a mouse event: a click on a row focuses and switches it, a click or drag on the volume
/// track sets the level, a click on a button presses it.
pub fn handle_mouse_for(
    state: &mut QuickOptions,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    let geometry = geometry_for(area, state, size);
    let rows = parts(geometry.body).rows;
    let sound = rows.get(SOUND).copied().unwrap_or_default();
    let volume = rows.get(VOLUME).copied().unwrap_or_default();
    if quick_sound::mouse(state, sound, volume, event) {
        return None;
    }
    let cell = mouse::left_press(event)?;
    if let Some(button) = dialog::button_at(&geometry, cell) {
        state.focus = SAVE + button;
        return state.press();
    }
    let index = rows
        .iter()
        .take(Aid::ALL.len())
        .position(|row| contains(*row, cell))?;
    state.focus = index;
    state.switch(index);
    None
}
