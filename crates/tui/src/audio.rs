//! The audio contract. The application (`oxysol`) implements it; the TUI only emits cues.

mod equalizer;
mod file;
mod genres;
mod options;
mod sample;
#[cfg(any(test, feature = "dev"))]
pub(crate) mod simulated;
mod speed;
pub use equalizer::{
    EQ_BAND_LABELS, EQ_BANDS, EQ_MAX_DB, EQ_MIN_DB, EqualizerOptions, EqualizerPreset, clamp_db,
};
pub use genres::{MusicGenre, MusicGenres};
pub(crate) use options::SILENT;
pub use options::{AudioOptions, AudioSettings, ChannelSettings};
pub use sample::SoundSample;
pub use speed::{
    DEFAULT_PIECE_SPEED, MAX_PIECE_SPEED, MIN_PIECE_SPEED, PIECE_SPEED_STEP, clamp_piece_speed,
    step_piece_speed,
};

use std::time::Duration;

use crate::celebration::CelebrationId;
use crate::clock::Instant;

/// A semantic sound event. Cues duplicate visible feedback and never replace it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundCue {
    CardPick,
    CardPlace,
    CardFlip,
    StockDeal,
    Illegal,
    Undo,
    Hint,
    Celebration(CelebrationId),
    MenuMove,
    /// A button or a row was activated that is none of the five cases below.
    MenuSelect,
    /// A menu, a dialog or a Settings tab opened.
    MenuOpen,
    /// A menu, a dialog or a field closed, or the parent view came back.
    MenuBack,
    /// A switch changed.
    MenuToggle,
    /// A level or another value changed; the channel is the one being adjusted.
    MenuStep(AudioChannel),
    /// The input hit an inert row or a disabled action and changed nothing.
    MenuUnavailable,
}

/// One independently controlled audio channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioChannel {
    GameMusic,
    MenuMusic,
    WinMusic,
    Effects,
}

impl AudioChannel {
    pub const ALL: [Self; 4] = [
        Self::GameMusic,
        Self::MenuMusic,
        Self::WinMusic,
        Self::Effects,
    ];
}

impl SoundCue {
    /// The channel that plays this cue. Win celebrations belong to win music; every other cue,
    /// including menu feedback and level steps, belongs to the single effects channel.
    pub const fn channel(self) -> AudioChannel {
        match self {
            Self::Celebration(_) => AudioChannel::WinMusic,
            Self::MenuMove
            | Self::MenuSelect
            | Self::MenuOpen
            | Self::MenuBack
            | Self::MenuToggle
            | Self::MenuStep(_)
            | Self::MenuUnavailable
            | Self::CardPick
            | Self::CardPlace
            | Self::CardFlip
            | Self::StockDeal
            | Self::Illegal
            | Self::Undo
            | Self::Hint => AudioChannel::Effects,
        }
    }
}

/// Why sound is or is not available. `Ready` is the only status in which sound can be produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioStatus {
    Ready,
    /// The session is remote (an SSH session), where no device is opened.
    RemoteSession,
    /// The build has no sound output: the `audio` feature is off, as in the Linux release builds.
    NotBuilt,
    /// No sound output device exists or the device stopped working.
    NoDevice,
    /// The device works, but the selected sound style cannot be loaded.
    StyleFailed,
}

impl AudioStatus {
    pub const fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }

    /// Localization key of the reason why sound is unavailable; `None` when it is available.
    pub(crate) const fn unavailable_reason_key(self) -> Option<&'static str> {
        match self {
            Self::Ready => None,
            Self::RemoteSession => Some("settings.audio.remote"),
            Self::NotBuilt => Some("settings.audio.not_built"),
            Self::NoDevice => Some("settings.audio.no_device"),
            Self::StyleFailed => Some("settings.audio.style_failed"),
        }
    }
}

/// A sound style the settings offer: its folder id and the name its `style.toml` gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleInfo {
    pub id: String,
    pub name: String,
}

/// One music or win piece of the sound library: its manifest id and English title, tags (including
/// the automatic `music` or `win` tag) and length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceInfo {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
    pub length: Duration,
}

/// Sound output. Implementations must never block and never fail the game.
pub trait Audio {
    /// Why sound is or is not available right now.
    fn status(&self) -> AudioStatus;
    /// Whether sound can be produced now: the status is [`AudioStatus::Ready`].
    fn available(&self) -> bool {
        self.status().is_ready()
    }
    /// Applies new settings; called at start-up and after every change.
    fn configure(&mut self, settings: &AudioSettings);
    /// Plays one cue.
    fn play(&mut self, cue: SoundCue);
    /// Stops the sound of one channel immediately without changing its settings.
    fn stop(&mut self, channel: AudioChannel);
    /// Plays `sample` in place of the one that plays. Its row may be switched off; levels and timbre
    /// are those of the last [`Audio::configure`], also when they change meanwhile. The background
    /// music waits and goes on when the sample ends.
    fn start_sample(&mut self, _sample: SoundSample) {}
    /// Plays the piece `id` of [`Audio::pieces`] from its start to its end, as a sample that is not
    /// cut: it replaces the one that plays, its switches are ignored and the levels and timbre apply.
    fn play_piece(&mut self, _id: &str) {}
    /// Moves the piece started by [`Audio::play_piece`] to `position`; past its length it ends as
    /// if it had played to its end. Does nothing when no whole piece plays.
    fn seek_piece(&mut self, _position: Duration) {}
    /// Sets playback speed in percent (`50..=150`) for pieces played by [`Audio::play_piece`].
    /// Game music, win music, effects and Sound-tab samples always play at 100 %.
    fn set_piece_speed(&mut self, _percent: u8) {}
    /// How much of the piece started by [`Audio::play_piece`] has played, as of the last tick;
    /// `None` when none plays.
    fn piece_position(&self) -> Option<Duration> {
        None
    }
    /// Keeps the background music silent while `held`, also when no sample plays, and lets it play
    /// again afterwards.
    fn hold_music(&mut self, _held: bool) {}
    /// Ends the sample or the piece that plays, if any.
    fn stop_sample(&mut self) {}
    /// Whether a sample or a piece plays; it also ends by itself and with the output device.
    fn sample_playing(&self) -> bool {
        false
    }
    /// The music and win pieces of the loaded library, in manifest order; empty when none is
    /// loaded. Titles are names and stay in English in every language.
    fn pieces(&self) -> &[PieceInfo] {
        &[]
    }
    /// The id of the piece that plays, whole or as a sample, or `None` when nothing plays or the
    /// sample names no piece (for example the Timbre sample).
    fn playing_piece(&self) -> Option<&str> {
        None
    }
    /// Updates whether the player is currently in a game.
    fn set_in_game(&mut self, _in_game: bool) {}
    /// Checks the output device and reopens it when needed; called on ticks with the current clock.
    fn tick(&mut self, _now: Instant) {}
}

/// Silent audio that reports the status it was built with.
#[derive(Debug, Clone, Copy)]
pub struct NullAudio {
    status: AudioStatus,
}

impl NullAudio {
    pub const fn new(status: AudioStatus) -> Self {
        Self { status }
    }
}

impl Audio for NullAudio {
    fn status(&self) -> AudioStatus {
        self.status
    }

    fn configure(&mut self, _settings: &AudioSettings) {}

    fn play(&mut self, _cue: SoundCue) {}

    fn stop(&mut self, _channel: AudioChannel) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> AudioSettings {
        AudioSettings {
            style: "default".to_owned(),
            audio: AudioOptions::default(),
        }
    }

    #[test]
    fn null_audio_is_unavailable_with_the_status_it_was_given_and_accepts_everything() {
        let mut audio = NullAudio::new(AudioStatus::NotBuilt);
        audio.configure(&settings());
        audio.play(SoundCue::Celebration(CelebrationId::DrumRoll1));
        audio.stop(AudioChannel::WinMusic);
        audio.stop(AudioChannel::GameMusic);
        audio.stop(AudioChannel::MenuMusic);
        audio.stop(AudioChannel::Effects);
        audio.set_in_game(true);
        audio.set_in_game(false);
        audio.tick(Instant::now());
        assert_eq!(audio.status(), AudioStatus::NotBuilt);
        assert!(!audio.available());
    }

    #[test]
    fn music_genres_round_trip_and_toggle() {
        for genre in MusicGenre::ALL {
            assert_eq!(MusicGenre::from_id(genre.id()), Some(genre));
            assert!(genre.label_key().starts_with("audio.genre."));
        }
        assert_eq!(MusicGenre::from_id("carnival"), Some(MusicGenre::Carnival));
        assert_eq!(
            MusicGenre::from_id("valentine"),
            Some(MusicGenre::Valentine)
        );
        assert_eq!(MusicGenre::from_id("unknown"), None);
        let mut genres = MusicGenres::CLASSIC;
        assert!(!genres.is_empty());
        for genre in MusicGenre::ALL {
            assert_eq!(
                genres.contains(genre),
                !matches!(
                    genre,
                    MusicGenre::Holiday | MusicGenre::Carnival | MusicGenre::Valentine
                )
            );
            genres.set(genre, false);
            assert!(!genres.contains(genre));
        }
        assert!(genres.is_empty());
        assert_eq!(genres, MusicGenres::NONE);
    }

    #[test]
    fn every_cue_belongs_to_its_channel() {
        let cues = [
            SoundCue::CardPick,
            SoundCue::CardPlace,
            SoundCue::CardFlip,
            SoundCue::StockDeal,
            SoundCue::Illegal,
            SoundCue::Undo,
            SoundCue::Hint,
            SoundCue::MenuMove,
            SoundCue::MenuSelect,
            SoundCue::MenuOpen,
            SoundCue::MenuBack,
            SoundCue::MenuToggle,
            SoundCue::MenuUnavailable,
            SoundCue::MenuStep(AudioChannel::GameMusic),
            SoundCue::MenuStep(AudioChannel::MenuMusic),
            SoundCue::MenuStep(AudioChannel::WinMusic),
            SoundCue::MenuStep(AudioChannel::Effects),
        ];
        for cue in cues {
            assert_eq!(cue.channel(), AudioChannel::Effects);
        }
        for id in CelebrationId::ALL {
            assert_eq!(SoundCue::Celebration(id).channel(), AudioChannel::WinMusic);
        }
    }

    #[test]
    fn only_the_ready_status_is_available() {
        assert!(AudioStatus::Ready.is_ready());
        assert!(!AudioStatus::RemoteSession.is_ready());
        assert!(!AudioStatus::NotBuilt.is_ready());
        assert!(!AudioStatus::NoDevice.is_ready());
        assert!(!AudioStatus::StyleFailed.is_ready());
    }
}
