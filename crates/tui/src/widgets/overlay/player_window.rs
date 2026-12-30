//! The player window: every music and win piece of the library in one list, each played in full.
//! Enter or a click plays a piece, the Listen key stops or plays, Up and Down, Previous and Next
//! walk between pieces, `t` takes the next timbre, and Tab walks from the list over the rows
//! Timbre and Sound to the buttons Previous, Play or Stop, Next and Close. When a piece ends, the
//! next one in the list starts. The window only asks for sound and settings; the application acts
//! and reports back through [`PlayerWindow::refresh`].

mod bar;
mod eq;
mod input;
mod key_line;
mod rows;
mod speed;
mod table;
#[cfg(feature = "dev")]
mod targets;
mod view;

use std::time::Duration;

use ratatui::layout::Rect;

pub(super) use self::input::{handle, handle_mouse_for};
#[cfg(feature = "dev")]
pub(super) use self::targets::dev_regions;
pub(super) use self::view::{draw, geometry_for};
use crate::audio::{ChannelSettings, EQ_BANDS, EqualizerOptions};
use crate::effect::Effect;
use crate::settings::Step;
use crate::widgets::scrollbar::Metrics;
use crate::widgets::slider::Slider;
use crate::widgets::sound_row::SoundRow;

/// Why the game does not choose a piece by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NotPicked {
    /// Localization key of the reason template.
    pub key: &'static str,
    /// Localization key of the switch, genre or celebration named by `key`, if any.
    pub name: Option<&'static str>,
}

/// One piece as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PieceRow {
    pub id: String,
    pub title: String,
    /// Localization key of its genre or win family; `None` for a piece of neither.
    pub group_key: Option<&'static str>,
    /// Localization key of the place where the game plays it.
    pub place_key: &'static str,
    /// Why the settings keep the game from choosing it by itself; `None` when it may choose it.
    pub not_picked: Option<NotPicked>,
    pub length: Duration,
    /// Localization key of the reason why it cannot be heard now, if it cannot.
    pub silence: Option<&'static str>,
}

/// The piece that plays and how much of it has played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NowPlaying {
    pub id: String,
    pub position: Duration,
}

/// The settings the window shows and changes, and whether there is an output to change them for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct PlayerSound {
    /// The name of the timbre.
    pub timbre: String,
    pub sound: ChannelSettings,
    pub equalizer: EqualizerOptions,
    pub available: bool,
}

/// What the player asked the window for and the application has not done yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlayerRequest {
    Play(String),
    Stop,
    Seek(Duration),
    Speed(u8),
    Timbre(Step),
    Sound(ChannelSettings),
    Equalizer(EqualizerOptions),
}

/// A button of the window, in the order they are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlayerButton {
    Previous,
    Toggle,
    Next,
    Close,
}

impl PlayerButton {
    const ALL: [Self; 4] = [Self::Previous, Self::Toggle, Self::Next, Self::Close];
}

/// The element of the window that has the keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Focus {
    #[default]
    List,
    Timbre,
    Sound,
    Bar,
    Speed,
    Equalizer,
    EqBand(usize),
    Button(usize),
}

impl Focus {
    const BEFORE_BANDS: usize = 6;

    const fn before_buttons(show_bands: bool) -> usize {
        if show_bands {
            Self::BEFORE_BANDS + EQ_BANDS
        } else {
            Self::BEFORE_BANDS
        }
    }

    const fn ring(show_bands: bool) -> usize {
        Self::before_buttons(show_bands) + PlayerButton::ALL.len()
    }

    const fn place(self, show_bands: bool) -> usize {
        match self {
            Self::List => 0,
            Self::Timbre => 1,
            Self::Sound => 2,
            Self::Bar => 3,
            Self::Speed => 4,
            Self::Equalizer => 5,
            Self::EqBand(index) => Self::BEFORE_BANDS + index,
            Self::Button(index) => Self::before_buttons(show_bands) + index,
        }
    }

    const fn at(place: usize, show_bands: bool) -> Self {
        let before_buttons = Self::before_buttons(show_bands);
        if place >= before_buttons {
            return Self::Button(place - before_buttons);
        }
        match place {
            0 => Self::List,
            1 => Self::Timbre,
            2 => Self::Sound,
            3 => Self::Bar,
            4 => Self::Speed,
            5 => Self::Equalizer,
            other => Self::EqBand(other - Self::BEFORE_BANDS),
        }
    }
}

/// The open window: the pieces, the chosen one, the focus and what plays.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerWindow {
    rows: Vec<PieceRow>,
    chosen: usize,
    first_shown: usize,
    focus: Focus,
    drag: Option<u16>,
    playing: Option<NowPlaying>,
    silence: Option<&'static str>,
    timbre: String,
    sound: ChannelSettings,
    equalizer: EqualizerOptions,
    available: bool,
    progress_bar: Slider,
    sound_row: SoundRow,
    speed: speed::SpeedState,
    eq_sliders: [Slider; EQ_BANDS],
    request: Option<PlayerRequest>,
    pub(super) refused: bool,
}

impl PlayerWindow {
    /// Takes over the pieces, what plays now and why nothing can be heard, if so.
    pub(crate) fn refresh(
        &mut self,
        rows: Vec<PieceRow>,
        playing: Option<NowPlaying>,
        silence: Option<&'static str>,
        sound: PlayerSound,
    ) {
        self.chosen = self.chosen.min(rows.len().saturating_sub(1));
        if self.playing.as_ref().map(|now| now.id.as_str())
            != playing.as_ref().map(|now| now.id.as_str())
        {
            self.progress_bar.clear_drag();
        }
        self.rows = rows;
        self.playing = playing;
        self.silence = silence;
        self.timbre = sound.timbre;
        self.sound = sound.sound;
        self.equalizer = sound.equalizer;
        self.available = sound.available;
        if !self.shows_eq_bands() {
            for slider in &mut self.eq_sliders {
                slider.clear_drag();
            }
            if matches!(self.focus, Focus::EqBand(_)) {
                self.focus = Focus::Equalizer;
            }
        }
    }

    /// The id of the piece that played at the last refresh.
    pub(crate) fn playing_id(&self) -> Option<&str> {
        self.playing.as_ref().map(|now| now.id.as_str())
    }

    /// The piece to play after `finished` ended by itself, if the list has one that can be heard.
    /// The chosen piece moves with it only if it was the finished one, so that a player who looks
    /// at another piece keeps the place.
    pub(crate) fn follow(&mut self, finished: &str) -> Option<String> {
        let index = self.rows.iter().position(|row| row.id == finished)?;
        let next = self
            .rows
            .get(index + 1)
            .filter(|row| row.silence.is_none())?;
        let id = next.id.clone();
        if self.chosen == index {
            self.chosen = index + 1;
        }
        Some(id)
    }

    /// What the player asked for; reading it forgets it.
    pub(crate) fn take_request(&mut self) -> Option<PlayerRequest> {
        self.request.take()
    }

    /// Scrolls the list as little as needed to show the chosen piece in a window of `area`.
    pub(crate) fn reveal(&mut self, area: Rect) {
        let shown = view::shown_rows(self.rows.len(), area, self.shows_eq_bands());
        let earliest = (self.chosen + 1).saturating_sub(shown);
        self.first_shown = self.first_shown.clamp(earliest, self.chosen.max(earliest));
    }

    /// The place of the focus for the menu cues: a piece of the list, or a button after them.
    pub(super) fn focus_index(&self) -> usize {
        let show_bands = self.shows_eq_bands();
        match self.focus {
            Focus::List => self.chosen,
            focus @ (Focus::Bar
            | Focus::Timbre
            | Focus::Sound
            | Focus::Speed
            | Focus::Equalizer
            | Focus::EqBand(_)
            | Focus::Button(_)) => self.rows.len() + focus.place(show_bands) - 1,
        }
    }

    #[cfg(feature = "dev")]
    pub(super) fn dev_focus(&self) -> (&'static str, Option<usize>) {
        match self.focus {
            Focus::List => ("player_piece", Some(self.chosen)),
            Focus::Timbre => ("player_timbre", None),
            Focus::Sound => ("player_sound", None),
            Focus::Bar => ("player_bar", None),
            Focus::Speed => ("player_speed", None),
            Focus::Equalizer => ("player_equalizer", None),
            Focus::EqBand(index) => ("player_eq_band", Some(index)),
            Focus::Button(index) => ("player_button", Some(index)),
        }
    }

    fn playing_index(&self) -> Option<usize> {
        let playing = self.playing.as_ref()?;
        self.rows.iter().position(|row| row.id == playing.id)
    }

    fn chosen_is_playing(&self) -> bool {
        self.rows
            .get(self.chosen)
            .zip(self.playing.as_ref())
            .is_some_and(|(row, playing)| row.id == playing.id)
    }

    fn has_playable_chosen(&self) -> bool {
        self.rows
            .get(self.chosen)
            .is_some_and(|row| row.silence.is_none())
    }

    fn has_neighbour(&self, forward: bool) -> bool {
        let from = self.playing_index().unwrap_or(self.chosen);
        if forward {
            from.saturating_add(1) < self.rows.len()
        } else {
            from > 0
        }
    }

    /// Why the chosen piece, or without pieces anything at all, cannot be heard now.
    fn reason(&self) -> Option<&'static str> {
        self.rows
            .get(self.chosen)
            .map_or(self.silence, |row| row.silence)
    }

    fn play_chosen(&mut self) {
        match self.rows.get(self.chosen) {
            Some(row) if row.silence.is_none() => {
                self.request = Some(PlayerRequest::Play(row.id.clone()));
            }
            Some(_) | None => self.refused = true,
        }
    }

    fn toggle(&mut self) {
        if self.playing.is_some() {
            self.request = Some(PlayerRequest::Stop);
        } else {
            self.play_chosen();
        }
    }

    /// Plays the neighbour of the piece that plays, or moves the choice while nothing plays.
    fn skip(&mut self, forward: bool) {
        if !self.has_neighbour(forward) {
            self.refused = true;
            return;
        }
        let from = self.playing_index().unwrap_or(self.chosen);
        self.chosen = if forward { from + 1 } else { from - 1 };
        if self.playing.is_some() {
            self.play_chosen();
        }
    }

    fn choose(&mut self, index: usize) {
        self.chosen = index.min(self.rows.len().saturating_sub(1));
    }

    fn press(&mut self, index: usize) -> Option<Effect> {
        match PlayerButton::ALL.get(index)? {
            PlayerButton::Previous => self.skip(false),
            PlayerButton::Toggle => self.toggle(),
            PlayerButton::Next => self.skip(true),
            PlayerButton::Close => return Some(Effect::None),
        }
        None
    }

    fn select(&mut self) -> Option<Effect> {
        match self.focus {
            Focus::List => {
                self.play_chosen();
                None
            }
            Focus::Button(index) => self.press(index),
            Focus::Bar
            | Focus::Timbre
            | Focus::Sound
            | Focus::Speed
            | Focus::Equalizer
            | Focus::EqBand(_) => None,
        }
    }

    fn metrics(&self, area: Rect) -> Metrics {
        let total = self.rows.len();
        let view = view::shown_rows(total, area, self.shows_eq_bands());
        Metrics {
            total,
            view,
            offset: self.first_shown.min(total.saturating_sub(view)),
        }
    }
}
