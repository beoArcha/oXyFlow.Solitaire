//! Sound without an output, for the headless driver and the tests.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::speed::{DEFAULT_PIECE_SPEED, clamp_piece_speed};
use super::{Audio, AudioChannel, AudioSettings, AudioStatus, PieceInfo, SoundCue};
use crate::clock::Instant;

/// Denominator for fixed-point speed percentages (`speed_percent / SPEED_SCALE`).
const SPEED_SCALE: u128 = 100;
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// What a [`SimulatedAudio`] sounds like at the moment.
#[derive(Debug)]
pub struct SimulatedSound {
    pub status: AudioStatus,
    /// The id of the piece that plays.
    pub playing: Option<String>,
    /// How much of it has played, in 100 %-speed time, as of the last tick.
    pub position: Duration,
    /// Current piece speed in percent (`50..=150`).
    pub speed_percent: u8,
    /// Whether the background music is held silent.
    pub music_held: bool,
    last_now: Option<Instant>,
    position_nanos: u128,
    rem_nanos: u128,
}

/// Audio double without any output: it plays pieces on the clock of the ticks. A piece starts at
/// the tick after it was asked for and ends by itself after its length.
pub struct SimulatedAudio {
    sound: Rc<RefCell<SimulatedSound>>,
    pieces: Vec<PieceInfo>,
    playing: Option<String>,
}

impl SimulatedAudio {
    pub fn new(status: AudioStatus, pieces: Vec<PieceInfo>) -> Self {
        Self {
            sound: Rc::new(RefCell::new(SimulatedSound {
                status,
                playing: None,
                position: Duration::ZERO,
                speed_percent: DEFAULT_PIECE_SPEED,
                music_held: false,
                last_now: None,
                position_nanos: 0,
                rem_nanos: 0,
            })),
            pieces,
            playing: None,
        }
    }

    /// The shared state, which stays readable and writable while the application owns the double.
    #[cfg(test)]
    pub fn sound(&self) -> Rc<RefCell<SimulatedSound>> {
        Rc::clone(&self.sound)
    }

    fn set_playing(&mut self, id: Option<&str>) {
        self.playing = id.map(str::to_owned);
        let mut sound = self.sound.borrow_mut();
        sound.playing.clone_from(&self.playing);
        sound.position = Duration::ZERO;
        sound.last_now = None;
        sound.position_nanos = 0;
        sound.rem_nanos = 0;
    }
}

impl Audio for SimulatedAudio {
    fn status(&self) -> AudioStatus {
        self.sound.borrow().status
    }

    fn configure(&mut self, _settings: &AudioSettings) {}

    fn play(&mut self, _cue: SoundCue) {}

    fn stop(&mut self, _channel: AudioChannel) {}

    fn play_piece(&mut self, id: &str) {
        if self.available() && self.pieces.iter().any(|piece| piece.id == id) {
            self.set_playing(Some(id));
        }
    }

    fn seek_piece(&mut self, position: Duration) {
        let Some(id) = self.playing.clone() else {
            return;
        };
        if !self.available() {
            return;
        }
        let length = self
            .pieces
            .iter()
            .find(|piece| piece.id == id)
            .map_or(Duration::ZERO, |piece| piece.length);
        if position >= length {
            self.set_playing(None);
            return;
        }
        let mut sound = self.sound.borrow_mut();
        sound.position_nanos = position.as_nanos();
        sound.rem_nanos = 0;
        sound.position = position;
    }

    fn set_piece_speed(&mut self, percent: u8) {
        self.sound.borrow_mut().speed_percent = clamp_piece_speed(percent);
    }

    fn piece_position(&self) -> Option<Duration> {
        self.sample_playing().then(|| self.sound.borrow().position)
    }

    fn hold_music(&mut self, held: bool) {
        self.sound.borrow_mut().music_held = held;
    }

    fn stop_sample(&mut self) {
        self.set_playing(None);
    }

    fn sample_playing(&self) -> bool {
        self.available() && self.playing.is_some()
    }

    fn pieces(&self) -> &[PieceInfo] {
        &self.pieces
    }

    fn playing_piece(&self) -> Option<&str> {
        self.playing.as_deref().filter(|_| self.available())
    }

    fn tick(&mut self, now: Instant) {
        let Some(id) = &self.playing else {
            return;
        };
        let length = self.pieces.iter().find(|piece| piece.id == *id);
        let length = length.map_or(Duration::ZERO, |piece| piece.length);
        let position = {
            let mut sound = self.sound.borrow_mut();
            if let Some(prev) = sound.last_now.replace(now) {
                let delta = now.saturating_duration_since(prev).as_nanos();
                let scaled = delta
                    .saturating_mul(u128::from(sound.speed_percent))
                    .saturating_add(sound.rem_nanos);
                sound.position_nanos = sound.position_nanos.saturating_add(scaled / SPEED_SCALE);
                sound.rem_nanos = scaled % SPEED_SCALE;
                let secs = (sound.position_nanos / NANOS_PER_SECOND) as u64;
                let subsec = (sound.position_nanos % NANOS_PER_SECOND) as u32;
                sound.position = Duration::new(secs, subsec);
            }
            sound.position
        };
        if position >= length || !self.available() {
            self.set_playing(None);
        }
    }
}
