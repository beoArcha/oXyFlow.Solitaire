//! The audio contract. The application (`oxysol`) implements it; the TUI only emits cues.

mod genres;
mod options;
mod sample;
#[cfg(any(test, feature = "dev"))]
pub(crate) mod simulated;
pub use genres::{MusicGenre, MusicGenres, MusicPlace};
pub use options::{AudioOptions, AudioSettings, ChannelSettings, SILENT};
pub use sample::SoundSample;

use std::time::{Duration, Instant};

use crate::celebration::CelebrationId;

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
    Music,
    Game,
    Win,
    Menu,
}

impl AudioChannel {
    pub const ALL: [Self; 4] = [Self::Music, Self::Game, Self::Win, Self::Menu];
}

impl SoundCue {
    /// The effects channel that plays this cue. A level step is heard on the channel it adjusts, but
    /// the music already plays its new level, so a step of the music sounds in the menu.
    pub const fn channel(self) -> AudioChannel {
        match self {
            Self::Celebration(_) => AudioChannel::Win,
            Self::MenuStep(channel @ (AudioChannel::Game | AudioChannel::Win)) => channel,
            Self::MenuMove
            | Self::MenuSelect
            | Self::MenuOpen
            | Self::MenuBack
            | Self::MenuToggle
            | Self::MenuStep(AudioChannel::Music | AudioChannel::Menu)
            | Self::MenuUnavailable => AudioChannel::Menu,
            Self::CardPick
            | Self::CardPlace
            | Self::CardFlip
            | Self::StockDeal
            | Self::Illegal
            | Self::Undo
            | Self::Hint => AudioChannel::Game,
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
        audio.stop(AudioChannel::Win);
        audio.stop(AudioChannel::Music);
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
        assert_eq!(MusicGenre::from_id("unknown"), None);
        let mut genres = MusicGenres::default();
        assert!(!genres.is_empty());
        for genre in MusicGenre::ALL {
            assert_eq!(genres.contains(genre), genre != MusicGenre::Holiday);
            genres.set(genre, false);
            assert!(!genres.contains(genre));
        }
        assert!(genres.is_empty());
        assert_eq!(genres, MusicGenres::NONE);
        assert_eq!(MusicPlace::default(), MusicPlace::InGameOnly);
    }

    #[test]
    fn every_cue_belongs_to_its_effects_channel() {
        let cues = [
            (SoundCue::CardPick, AudioChannel::Game),
            (SoundCue::CardPlace, AudioChannel::Game),
            (SoundCue::CardFlip, AudioChannel::Game),
            (SoundCue::StockDeal, AudioChannel::Game),
            (SoundCue::Illegal, AudioChannel::Game),
            (SoundCue::Undo, AudioChannel::Game),
            (SoundCue::Hint, AudioChannel::Game),
            (SoundCue::MenuMove, AudioChannel::Menu),
            (SoundCue::MenuSelect, AudioChannel::Menu),
            (SoundCue::MenuOpen, AudioChannel::Menu),
            (SoundCue::MenuBack, AudioChannel::Menu),
            (SoundCue::MenuToggle, AudioChannel::Menu),
            (SoundCue::MenuUnavailable, AudioChannel::Menu),
            (SoundCue::MenuStep(AudioChannel::Menu), AudioChannel::Menu),
            (SoundCue::MenuStep(AudioChannel::Music), AudioChannel::Menu),
            (SoundCue::MenuStep(AudioChannel::Game), AudioChannel::Game),
            (SoundCue::MenuStep(AudioChannel::Win), AudioChannel::Win),
        ];
        for (cue, channel) in cues {
            assert_eq!(cue.channel(), channel);
        }
        for id in CelebrationId::ALL {
            assert_eq!(SoundCue::Celebration(id).channel(), AudioChannel::Win);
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
