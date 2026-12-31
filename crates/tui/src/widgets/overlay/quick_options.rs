//! The quick options dialog of the board: Sound, Music and the board aids (aura, target marks,
//! guide panel, possible moves panel, auto-finish, quick move, waste key, no moves dialog, hint
//! knowledge, stock memory), then the answers of the winnable check and the buttons New game,
//! Restart, Winnable? and Close ([`super::quick_buttons`]). Every change takes effect at once and
//! is saved for all games. Rows and buttons form one focus ring: Tab, Shift+Tab, Up and Down walk
//! it; Left and Right change a row and move between the buttons.

#[cfg(feature = "dev")]
mod targets;

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

#[cfg(feature = "dev")]
pub(super) use self::targets::dev_regions;
use super::dialog;
use super::quick_buttons::QuickButton;
use super::{quick_aids, quick_buttons, quick_sound};
use crate::action::{Action, Nav};
use crate::audio::ChannelSettings;
use crate::effect::Effect;
use crate::i18n::t;
use crate::layout::InterfaceSize;
use crate::mouse::{self, contains};
use crate::settings::{Aid, Aids, AuraStyle, Settings};
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::Ground;
use crate::widgets::controls::keys::{CHOOSE_KEY, KeyLine};
use crate::widgets::focus::{step, tab_forward};
use crate::widgets::footer::FooterMap;
use crate::widgets::sound_row::SoundRow;

/// Localization key of the Maximum volume row label.
pub(super) const SOUND_LABEL_KEY: &str = crate::settings::SoundSlider::Master.label_key();
/// Localization key of the Game music row label.
pub(super) const GAME_MUSIC_LABEL_KEY: &str =
    crate::settings::SoundSlider::Channel(crate::audio::AudioChannel::GameMusic).label_key();
/// Localization key of the Effects row label.
pub(super) const EFFECTS_LABEL_KEY: &str =
    crate::settings::SoundSlider::Channel(crate::audio::AudioChannel::Effects).label_key();

/// Rows the note line above the rows takes.
const NOTE_ROWS: u16 = 1;
/// Rows a blank gap between sections takes.
const GAP_ROWS: u16 = 1;
/// Rows the footer hint takes.
const FOOTER_ROWS: u16 = 1;
/// Rows the description under the rows takes.
const DESCRIPTION_ROWS: u16 = 2;
/// Rows the winnable answers line takes.
const ANSWERS_ROWS: u16 = 1;
/// Rows the board aids take, one per aid.
const AID_ROWS: u16 = Aid::ALL.len() as u16;
/// Rows of the dialog body: note, gaps, rows, answers, description and footer.
pub(super) const BODY_ROWS: u16 = NOTE_ROWS
    + GAP_ROWS
    + quick_sound::ROWS
    + AID_ROWS
    + GAP_ROWS
    + ANSWERS_ROWS
    + DESCRIPTION_ROWS
    + FOOTER_ROWS;
/// Focus index of the Maximum volume row.
pub(super) const SOUND: usize = 0;
/// Focus index of the Game music row.
pub(super) const GAME_MUSIC: usize = 1;
/// Focus index of the Effects row.
pub(super) const EFFECTS: usize = 2;
/// Focus index of the first board-aid row.
pub(super) const AID_START: usize = 3;
/// Focus ring length: all sound rows, every aid row and every button.
const RING: usize = QuickButton::Close.index() + 1;
/// Fewest leader cells between a row label and its value.
const MIN_LEADER_COLUMNS: usize = 2;

/// What the dialog shows of the running game: the answers of the winnable check, or `None` when no
/// solver covers the game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuickBoardView {
    pub answers: Option<WinnableAnswers>,
}

/// The answers about the deal and the position in one row, empty before the first question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WinnableAnswers {
    pub full: String,
    /// For a row too narrow for `full`: a win says its level and leaves the word to its sign.
    pub short: String,
}

/// The open dialog: Maximum volume, Game music, Effects, the board aids, audio availability and
/// the focused element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickOptions {
    pub aids: Aids,
    pub aura_style: AuraStyle,
    pub sound: ChannelSettings,
    pub game_music: ChannelSettings,
    pub effects: ChannelSettings,
    pub audio_available: bool,
    pub focus: usize,
    pub(super) refused: bool,
    pub(super) stop_requested: bool,
    pub(super) sound_rows: [SoundRow; quick_sound::CHANNEL_ROWS],
}

impl QuickOptions {
    /// The dialog over `settings`, focused on Maximum volume (or the first aid when sound is unavailable).
    pub fn new(settings: &Settings, audio_available: bool) -> Self {
        let mut options = Self {
            aids: settings.aids(),
            aura_style: settings.aura_style,
            sound: settings.audio.sound(),
            game_music: settings.audio.game_music.clamped(),
            effects: settings.audio.effects.clamped(),
            audio_available,
            focus: if audio_available { SOUND } else { AID_START },
            refused: false,
            stop_requested: false,
            sound_rows: Default::default(),
        };
        options.repair_focus();
        options
    }

    /// Whether a click asked to stop the winnable work; reading it forgets the request.
    pub(crate) fn take_stop_request(&mut self) -> bool {
        std::mem::take(&mut self.stop_requested)
    }

    fn aid(&self) -> Option<Aid> {
        quick_aids::aid_at(self.focus)
    }

    fn press(&mut self) -> Option<Effect> {
        if let Some(button) = QuickButton::at(self.focus) {
            return Some(button.effect());
        }
        match self.focus {
            SOUND | GAME_MUSIC | EFFECTS => {
                self.refused = !self.audio_available;
                None
            }
            index => {
                quick_aids::step(self, index, true);
                None
            }
        }
    }

    fn sideways(&mut self, forward: bool) {
        if let Some(button) = QuickButton::at(self.focus) {
            self.focus = button.sideways(forward, self.aids.best_move);
            return;
        }
        match self.focus {
            SOUND | GAME_MUSIC | EFFECTS => self.refused = !self.audio_available,
            index => quick_aids::step(self, index, forward),
        }
    }

    fn is_blocked(&self, index: usize) -> bool {
        (matches!(index, GAME_MUSIC | EFFECTS) && quick_sound::is_channel_blocked(self))
            || (index == QuickButton::BestMove.index() && !self.aids.best_move)
            || quick_aids::is_blocked(&self.aids, self.aura_style, index)
    }

    fn repair_focus(&mut self) {
        if matches!(self.focus, GAME_MUSIC | EFFECTS) && quick_sound::is_channel_blocked(self) {
            self.focus = SOUND;
        } else if self.focus == QuickButton::BestMove.index() && !self.aids.best_move {
            self.focus = QuickButton::Winnable.index();
        } else if quick_aids::is_blocked(&self.aids, self.aura_style, self.focus) {
            if let Some(blocker) = quick_aids::blocking_index(&self.aids, self.focus) {
                self.focus = blocker;
            } else {
                self.focus = if self.audio_available {
                    SOUND
                } else {
                    AID_START + 1
                };
            }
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

struct Parts {
    note: Rect,
    rows: Vec<Rect>,
    answers: Rect,
    description: Rect,
    footer: Rect,
}

fn parts(body: Rect) -> Parts {
    let [note, _, list, _, answers, description, footer] = Layout::vertical([
        Constraint::Length(NOTE_ROWS),
        Constraint::Length(GAP_ROWS),
        Constraint::Length(quick_sound::ROWS + AID_ROWS),
        Constraint::Length(GAP_ROWS),
        Constraint::Length(ANSWERS_ROWS),
        Constraint::Length(DESCRIPTION_ROWS),
        Constraint::Length(FOOTER_ROWS),
    ])
    .areas(body.inner(Margin::new(1, 0)));
    let rows = (0..quick_sound::ROWS + AID_ROWS)
        .map(|index| Rect::new(list.x, list.y.saturating_add(index), list.width, 1))
        .collect();
    Parts {
        note,
        rows,
        answers,
        description,
        footer,
    }
}

pub(super) fn label_width() -> usize {
    Aid::ALL
        .iter()
        .map(|aid| t(aid.label_key()))
        .chain([
            t(SOUND_LABEL_KEY),
            t(GAME_MUSIC_LABEL_KEY),
            t(EFFECTS_LABEL_KEY),
        ])
        .map(|name| text_width(&name))
        .max()
        .unwrap_or_default()
}

/// The leaders between a row label and its value, two cells at least, so every value starts in the
/// same column.
pub(super) fn leaders(name: &str) -> String {
    ".".repeat(label_width().saturating_sub(text_width(name)) + MIN_LEADER_COLUMNS)
}

/// The focused row takes the selection style of the other lists (`Theme::focus`), the others the
/// dialog's text. Under the quit question the focused row keeps its marker and loses the style.
pub(super) fn row_style(focused: bool, ctx: &ViewCtx<'_>) -> Style {
    if focused && !ctx.keys_covered {
        ctx.theme.focus()
    } else {
        ctx.theme.style(Token::Text, Token::Surface)
    }
}

/// The keys that work on the focused element. The keys of the buttons stand on the buttons.
fn key_line(state: &QuickOptions) -> KeyLine {
    let line = KeyLine::default()
        .several(&[Nav::Up, Nav::Down], &t(CHOOSE_KEY))
        .may_drop();
    if let Some(button) = QuickButton::at(state.focus) {
        return line.one(Nav::Select, &button.word());
    }
    let change = t(crate::widgets::controls::keys::CHANGE_KEY);
    if state.aid().is_some() {
        line.sideways_and_enter(&change)
    } else if state.audio_available {
        line.several(&[Nav::Left, Nav::Right], &change)
            .one(Nav::Select, &t(crate::widgets::controls::keys::TOGGLE_KEY))
    } else {
        line
    }
}

/// Draws the dialog over `area` and returns the mouse targets of its key line.
pub fn draw(
    frame: &mut Frame,
    area: Rect,
    state: &QuickOptions,
    answers: Option<&WinnableAnswers>,
    ctx: &ViewCtx<'_>,
) -> FooterMap {
    let geometry = quick_buttons::geometry_for(area, state, ctx.settings.interface_size);
    dialog::draw_box(frame, &geometry, &t("board.options.title"), ctx);
    let parts = parts(geometry.body);
    let muted = ctx.theme.style(Token::TextMuted, Token::Surface);
    frame.render_widget(
        Paragraph::new(Line::styled(t("board.options.note").into_owned(), muted)),
        parts.note,
    );
    if let (Some(&sound), Some(&music), Some(&effects)) = (
        parts.rows.get(SOUND),
        parts.rows.get(GAME_MUSIC),
        parts.rows.get(EFFECTS),
    ) {
        quick_sound::draw(frame, [sound, music, effects], state, ctx);
    }
    quick_aids::draw(frame, &parts.rows, state, area.width, ctx);
    quick_buttons::draw_answers(frame, parts.answers, answers, ctx);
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
    quick_buttons::draw_buttons(frame, &geometry, state, ctx);
    key_line(state).draw(frame, parts.footer, Ground::Window, ctx)
}

/// Handles a key while the dialog is open. `None` keeps it open; `Some(effect)` closes it,
/// except the effect of the winnable button, which the application applies with the dialog open.
pub fn handle(state: &mut QuickOptions, key: &KeyEvent, action: Option<Action>) -> Option<Effect> {
    state.repair_focus();
    if let Some(effect) = QuickButton::effect_for(action, state.aids.best_move) {
        return Some(effect);
    }
    let nav = action.and_then(Action::nav);
    if quick_sound::key(state, key, nav) {
        return None;
    }
    let action = nav?;
    if let Some(forward) = tab_forward(action) {
        state.step_focus(forward);
        return None;
    }
    match action {
        Nav::Up => state.step_focus(false),
        Nav::Down => state.step_focus(true),
        Nav::Left => state.sideways(false),
        Nav::Right => state.sideways(true),
        Nav::Select => return state.press(),
        Nav::Back => return Some(Effect::None),
        Nav::FocusNext
        | Nav::FocusPrevious
        | Nav::PageUp
        | Nav::PageDown
        | Nav::Home
        | Nav::End
        | Nav::Quit
        | Nav::ForceQuit
        | Nav::Help
        | Nav::Rules => {}
    }
    None
}

/// Handles a mouse event: a click on a row focuses and switches it, a click or drag on the volume
/// track sets the level, a click on a button focuses and presses it.
pub fn handle_mouse_for(
    state: &mut QuickOptions,
    area: Rect,
    event: &MouseEvent,
    size: InterfaceSize,
) -> Option<Effect> {
    state.repair_focus();
    let geometry = quick_buttons::geometry_for(area, state, size);
    let parts = parts(geometry.body);
    let rows = parts.rows;
    let sound = rows.get(SOUND).copied().unwrap_or_default();
    let music = rows.get(GAME_MUSIC).copied().unwrap_or_default();
    let effects = rows.get(EFFECTS).copied().unwrap_or_default();
    if quick_sound::mouse(state, [sound, music, effects], event) {
        return None;
    }
    let cell = mouse::left_press(event)?;
    if let Some(button) = QuickButton::at_point(&geometry, cell, state.aids.best_move) {
        state.focus = button.index();
        return Some(button.effect());
    }
    if contains(parts.answers, cell) {
        state.stop_requested = true;
        return None;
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
