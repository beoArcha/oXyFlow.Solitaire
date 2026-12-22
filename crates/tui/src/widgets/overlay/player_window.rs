//! The player window: every music and win piece of the library in one list, each played in full.
//! Up and Down choose a piece, Enter or a click plays it, the Listen key stops or plays, and Tab
//! walks from the list to the buttons Previous, Play or Stop, Next and Close. The window only asks
//! for sound; the application plays it and reports what plays through [`PlayerWindow::refresh`].

mod input;
mod table;
mod view;

use std::time::Duration;

use ratatui::layout::Rect;

pub(super) use self::input::{handle, handle_mouse_for};
pub(super) use self::view::{draw, geometry_for};
use crate::screens::Effect;
use crate::widgets::scrollbar::Metrics;

/// One piece as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PieceRow {
    pub id: String,
    pub title: String,
    /// Localization key of its genre or win family; `None` for a piece of neither.
    pub group_key: Option<&'static str>,
    /// Localization key of the place where the game plays it.
    pub place_key: &'static str,
    /// Whether the settings let the game choose it by itself.
    pub allowed: bool,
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

/// What the player asked the window for and the application has not done yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlayerRequest {
    Play(String),
    Stop,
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
    Button(usize),
}

impl Focus {
    const RING: usize = PlayerButton::ALL.len() + 1;

    const fn place(self) -> usize {
        match self {
            Self::List => 0,
            Self::Button(index) => index + 1,
        }
    }

    const fn at(place: usize) -> Self {
        match place {
            0 => Self::List,
            place => Self::Button(place - 1),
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
    ) {
        self.chosen = self.chosen.min(rows.len().saturating_sub(1));
        self.rows = rows;
        self.playing = playing;
        self.silence = silence;
    }

    /// What the player asked for; reading it forgets it.
    pub(crate) fn take_request(&mut self) -> Option<PlayerRequest> {
        self.request.take()
    }

    /// Scrolls the list as little as needed to show the chosen piece in a window of `area`.
    pub(crate) fn reveal(&mut self, area: Rect) {
        let shown = view::shown_rows(self.rows.len(), area);
        let earliest = (self.chosen + 1).saturating_sub(shown);
        self.first_shown = self.first_shown.clamp(earliest, self.chosen.max(earliest));
    }

    /// The place of the focus for the menu cues: a piece of the list, or a button after them.
    pub(super) fn focus_index(&self) -> usize {
        match self.focus {
            Focus::List => self.chosen,
            Focus::Button(index) => self.rows.len() + index,
        }
    }

    #[cfg(feature = "dev")]
    pub(super) fn dev_focus(&self) -> (&'static str, Option<usize>) {
        match self.focus {
            Focus::List => ("player_piece", Some(self.chosen)),
            Focus::Button(index) => ("player_button", Some(index)),
        }
    }

    fn playing_index(&self) -> Option<usize> {
        let playing = self.playing.as_ref()?;
        self.rows.iter().position(|row| row.id == playing.id)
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

    /// Plays the neighbour of the piece that plays, or of the chosen one while nothing plays.
    fn skip(&mut self, forward: bool) {
        let from = self.playing_index().unwrap_or(self.chosen);
        let target = if forward {
            Some(from + 1).filter(|index| *index < self.rows.len())
        } else {
            from.checked_sub(1)
        };
        match target {
            Some(index) => {
                self.chosen = index;
                self.play_chosen();
            }
            None => self.refused = true,
        }
    }

    fn choose(&mut self, index: usize) {
        self.focus = Focus::List;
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
        }
    }

    fn sideways(&mut self, forward: bool) {
        if let Focus::Button(index) = self.focus {
            let last = PlayerButton::ALL.len() - 1;
            self.focus = Focus::Button(if forward {
                (index + 1).min(last)
            } else {
                index.saturating_sub(1)
            });
        }
    }

    fn metrics(&self, area: Rect) -> Metrics {
        let total = self.rows.len();
        let view = view::shown_rows(total, area);
        Metrics {
            total,
            view,
            offset: self.first_shown.min(total.saturating_sub(view)),
        }
    }
}
