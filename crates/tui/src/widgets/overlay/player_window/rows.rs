//! The rows Timbre and Sound under the list. They show the real settings; a change is a request
//! that the application applies and saves, so the piece that plays goes on.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::eq;
use super::speed;
use super::{Focus, PlayerRequest, PlayerWindow};
use crate::action::{Nav, SettingsCommand};
use crate::audio::ChannelSettings;
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::settings::Step;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::controls::keys::keyed;
use crate::widgets::focus::marker;
use crate::widgets::slider;
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome, SoundRow};

const TIMBRE_LABEL_KEY: &str = "settings.row.sound_style";
const SOUND_LABEL_KEY: &str = crate::settings::SoundSlider::Master.label_key();
const POSITION_LABEL_KEY: &str = "settings.player.position";
const MIN_LEADER_COLUMNS: usize = 2;
/// Columns of a row besides its label, leaders and value: the focus mark and the spaces around
/// them.
const ROW_CHROME_COLUMNS: usize = 4;

fn timbre_label() -> String {
    keyed(SettingsCommand::Timbre, &t(TIMBRE_LABEL_KEY))
}

/// The label without its key, in the same columns, for the time when the question takes the keys.
fn covered_timbre_label() -> String {
    let name = t(TIMBRE_LABEL_KEY);
    let blank = text_width(&timbre_label()).saturating_sub(text_width(&name));
    format!("{}{name}", " ".repeat(blank))
}

fn widest_label() -> usize {
    text_width(&timbre_label())
        .max(text_width(&t(SOUND_LABEL_KEY)))
        .max(text_width(&t(POSITION_LABEL_KEY)))
        .max(text_width(&speed::speed_label()))
        .max(text_width(&eq::eq_label()))
}

fn leaders(label: &str) -> String {
    let dots = widest_label().saturating_sub(text_width(label)) + MIN_LEADER_COLUMNS;
    ".".repeat(dots)
}

pub(super) fn row_line(mark: &str, label: &str, value: &str) -> String {
    format!("{mark} {label} {} {value}", leaders(label))
}

fn line(mark: &str, label: &str, value: &str) -> String {
    row_line(mark, label, value)
}

/// Places the parts of the Sound row on `area`, as [`draw`] shows them there.
pub(super) fn record_sound(row: &mut SoundRow, sound: ChannelSettings, area: Rect) {
    row.record(&sound_text(sound, area.width, " ", true), area);
}

fn sound_track_width(width: u16) -> u16 {
    let label = t(SOUND_LABEL_KEY);
    let dots = leaders(&label);
    let used = text_width(&label) + text_width(&dots) + ROW_CHROME_COLUMNS;
    let used = u16::try_from(used).unwrap_or(u16::MAX);
    sound_row::track_width_for(width.saturating_sub(used))
}

pub(super) fn switch_gap_columns(sound: ChannelSettings, unicode: bool) -> usize {
    let sample = sound_row::value_text(sound, 1, unicode, None);
    sample
        .split_once('[')
        .map_or(0, |(prefix, _)| text_width(prefix))
}

fn sound_text(sound: ChannelSettings, width: u16, mark: &str, unicode: bool) -> String {
    let label = t(SOUND_LABEL_KEY);
    let track = sound_track_width(width);
    let value = sound_row::value_text(sound, track, unicode, None);
    line(mark, &label, &value)
}

/// The Position row with its `[...]` track aligned directly under the Maximum volume track.
pub(super) fn position_text(state: &PlayerWindow, width: u16, mark: &str, unicode: bool) -> String {
    let label = t(POSITION_LABEL_KEY);
    let track_w = sound_track_width(width);
    let pad = " ".repeat(switch_gap_columns(state.sound, unicode));
    let track = slider::track_text(
        track_w,
        state.playing_percent(),
        state.playing.is_some(),
        unicode,
    );
    line(mark, &label, &format!("{pad}{track}"))
}

/// The widest text of the rows Timbre, Sound, Position, Speed and Equalizer at full track width.
pub(super) fn row_width(state: &PlayerWindow) -> usize {
    let timbre = line(" ", &timbre_label(), &state.timbre);
    let sound = sound_text(state.sound, u16::MAX, " ", true);
    let position = position_text(state, u16::MAX, " ", true);
    let pad = " ".repeat(switch_gap_columns(state.sound, true));
    let speed = speed::speed_line(state, &pad, " ", true);
    text_width(&timbre)
        .max(text_width(&sound))
        .max(text_width(&position))
        .max(text_width(&speed))
        .max(eq::row_width(state))
}

impl PlayerWindow {
    /// Asks for the next or the previous timbre.
    pub(super) fn step_timbre(&mut self, step: Step) {
        if self.available {
            self.request = Some(PlayerRequest::Timbre(step));
        } else {
            self.refused = true;
        }
    }

    pub(super) fn set_sound(&mut self, sound: ChannelSettings) {
        if self.available {
            self.sound = sound;
            self.request = Some(PlayerRequest::Sound(sound));
        } else {
            self.refused = true;
        }
    }

    /// The keys of the focused row; `false` for a key that the row does not take.
    pub(super) fn row_key(&mut self, key: &KeyEvent, nav: Nav) -> bool {
        match self.focus {
            Focus::Timbre => self.timbre_key(nav),
            Focus::Sound => self.sound_key(key, nav),
            Focus::Speed => self.speed_key(nav),
            Focus::Equalizer => self.eq_key(nav),
            Focus::EqBand(band) => self.band_key(band, nav),
            Focus::List | Focus::Bar | Focus::Button(_) => false,
        }
    }

    fn timbre_key(&mut self, nav: Nav) -> bool {
        let step = match nav {
            Nav::Left => Step::Previous,
            Nav::Right | Nav::Select => Step::Next,
            Nav::Up
            | Nav::Down
            | Nav::FocusNext
            | Nav::FocusPrevious
            | Nav::Back
            | Nav::PageUp
            | Nav::PageDown
            | Nav::Home
            | Nav::End
            | Nav::Quit
            | Nav::ForceQuit
            | Nav::Help
            | Nav::Rules => return false,
        };
        self.step_timbre(step);
        true
    }

    fn sound_key(&mut self, key: &KeyEvent, nav: Nav) -> bool {
        match sound_row::handle_key(key, Some(nav), self.sound, false) {
            KeyOutcome::Changed(next) => self.set_sound(next),
            KeyOutcome::Consumed => self.refused = !self.available,
            KeyOutcome::Ignored | KeyOutcome::StartTyping(_) => return false,
        }
        true
    }

    /// A click or a drag on a row; `false` leaves the event to the rest of the window.
    pub(super) fn row_mouse(&mut self, timbre: Rect, sound: Rect, event: &MouseEvent) -> bool {
        record_sound(&mut self.sound_row, self.sound, sound);
        if let RowOutcome::Handled { changed, .. } =
            self.sound_row.handle_mouse(event, self.sound, false)
        {
            self.focus = Focus::Sound;
            match changed {
                Some(next) => self.set_sound(next),
                None => self.refused = !self.available,
            }
            return true;
        }
        match mouse::left_press(event) {
            Some(cell) if contains(timbre, cell) => {
                self.focus = Focus::Timbre;
                self.step_timbre(Step::Next);
                true
            }
            Some(_) | None => false,
        }
    }
}

pub(super) struct RowAreas {
    pub timbre: Rect,
    pub sound: Rect,
    pub position: Rect,
    pub speed: Rect,
    pub equalizer: Rect,
    pub bands: Vec<Rect>,
}

pub(super) fn draw(frame: &mut Frame, areas: &RowAreas, state: &PlayerWindow, ctx: &ViewCtx<'_>) {
    let style = |focused: bool, live: bool| {
        if focused && !ctx.keys_covered {
            ctx.theme.focus()
        } else if live {
            ctx.theme.style(Token::Text, Token::Surface)
        } else {
            ctx.theme.style(Token::TextMuted, Token::Surface)
        }
    };
    let focused = state.focus == Focus::Timbre;
    let label = if ctx.keys_covered {
        covered_timbre_label()
    } else {
        timbre_label()
    };
    let text = line(marker(ctx, focused), &label, &state.timbre);
    frame.render_widget(
        Paragraph::new(Line::styled(text, style(focused, state.available))),
        areas.timbre,
    );
    let focused = state.focus == Focus::Sound;
    let text = sound_text(
        state.sound,
        areas.sound.width,
        marker(ctx, focused),
        ctx.glyphs.unicode,
    );
    sound_row::draw(
        frame,
        areas.sound,
        &text,
        style(focused, state.available),
        state.available,
        ctx,
    );
    let focused = state.focus == Focus::Bar;
    let live = state.playing.is_some();
    let text = position_text(
        state,
        areas.position.width,
        marker(ctx, focused),
        ctx.glyphs.unicode,
    );
    sound_row::draw(
        frame,
        areas.position,
        &text,
        style(focused, live),
        live,
        ctx,
    );
    let pad = " ".repeat(switch_gap_columns(state.sound, ctx.glyphs.unicode));
    let speed_focused = state.focus == Focus::Speed;
    speed::draw_speed_row(
        frame,
        areas.speed,
        state,
        &pad,
        style(speed_focused, state.available),
        ctx,
    );
    let eq_focused = state.focus == Focus::Equalizer;
    eq::draw_eq_row(
        frame,
        areas.equalizer,
        state,
        style(eq_focused, state.available),
        ctx,
    );
    eq::draw_bands(frame, &areas.bands, state, ctx);
}
