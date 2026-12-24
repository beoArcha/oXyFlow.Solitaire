//! The audio double of the harness: it makes no sound, records what the application asks for, and
//! plays samples and pieces on the clock of the ticks.
//!
//! The pieces are those of the embedded library, and the choice of a sample is the code of the game.
//! Its real output cannot run here, because it plays on a thread and a stream of its own, and the
//! simulated one of the driver exists only in development builds.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use oxysol::audio::assets;
use oxysol_audio::Library;
use oxysol_tui::audio::{AudioChannel, PieceInfo, SoundSample};
use oxysol_tui::{Audio, AudioSettings, AudioStatus, SoundCue};

#[path = "../../../src/audio/sample.rs"]
mod sample;

/// The rate the library is loaded at; the lengths of its pieces do not depend on it.
const SAMPLE_RATE: u32 = 44_100;

/// The name that the shared code looks up for the card that begins the sample of the timbre. No
/// other cue is part of a sample.
const fn cue_sound_id(_cue: SoundCue) -> &'static str {
    "card_place"
}

/// The sounds embedded in the game, loaded once for all tests.
fn embedded() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        Library::load(assets::embedded(), SAMPLE_RATE).expect("the embedded sounds load")
    })
}

/// The music and win pieces that the game carries, in the order of the player window.
pub(crate) fn library() -> Vec<PieceInfo> {
    let pieces = embedded().pieces().iter();
    let translated = pieces.map(|piece| PieceInfo {
        id: piece.id.clone(),
        title: piece.title.clone(),
        tags: piece.tags.clone(),
        length: piece.length,
    });
    translated.collect()
}

/// What sounds now: a sample or a whole piece.
#[derive(Debug, Clone)]
struct Playing {
    /// The place of the piece in the library; `None` for the sample that names no piece.
    piece: Option<usize>,
    is_sample: bool,
    length: Duration,
    started: Option<Instant>,
    position: Duration,
}

/// What the double was asked for and what it does now.
#[derive(Debug)]
pub(crate) struct Sound {
    pub(crate) cues: Vec<SoundCue>,
    pub(crate) status: AudioStatus,
    /// The samples and the ids of the pieces asked for so far, in order, whether or not an output
    /// could play them.
    pub(crate) samples: Vec<SoundSample>,
    pub(crate) pieces: Vec<String>,
    /// The settings the application gave last.
    pub(crate) settings: Option<AudioSettings>,
    /// Whether the background music is held silent.
    pub(crate) music_held: bool,
    playing: Option<Playing>,
}

impl Sound {
    pub(crate) fn new(status: AudioStatus) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            cues: Vec::new(),
            status,
            samples: Vec::new(),
            pieces: Vec::new(),
            settings: None,
            music_held: false,
            playing: None,
        }))
    }

    /// What sounds now; nothing does without an output.
    fn playing(&self) -> Option<&Playing> {
        self.playing.as_ref().filter(|_| self.status.is_ready())
    }

    /// Whether a sample or a piece sounds.
    pub(crate) fn is_playing(&self) -> bool {
        self.playing().is_some()
    }

    fn start(&mut self, piece: Option<usize>, is_sample: bool, length: Duration) {
        self.playing = self.status.is_ready().then_some(Playing {
            piece,
            is_sample,
            length,
            started: None,
            position: Duration::ZERO,
        });
    }
}

/// The [`Audio`] half of [`Sound`], which the application owns.
pub(crate) struct RecordingAudio {
    sound: Rc<RefCell<Sound>>,
    library: Vec<PieceInfo>,
    turns: sample::Turns,
}

impl RecordingAudio {
    pub(crate) fn new(sound: &Rc<RefCell<Sound>>, library: Vec<PieceInfo>) -> Self {
        Self {
            sound: Rc::clone(sound),
            library,
            turns: sample::Turns::new(0),
        }
    }

    fn place_of(&self, id: &str) -> Option<usize> {
        self.library.iter().position(|piece| piece.id == id)
    }

    /// The piece that the game names for `sample`, and how long the sample plays.
    fn choose(&mut self, sample: SoundSample) -> (Option<&'static str>, Duration) {
        let turn = self.turns.next(sample);
        if let SoundSample::FadeOnWin { genres, families } = sample {
            let choice = sample::listen_plan(genres, families, embedded(), turn);
            let choice = choice.expect("the library has music and wins");
            let plan = choice.plan;
            return (Some(choice.piece), plan.lead + plan.win_for + plan.tail);
        }
        let chosen = sample::clips(sample, embedded(), turn);
        let lengths = chosen.clips.iter().map(|(id, longest)| {
            let piece = self.place_of(id).map(|place| self.library[place].length);
            piece.map_or(*longest, |length| length.min(*longest))
        });
        (chosen.piece, lengths.sum())
    }
}

impl Audio for RecordingAudio {
    fn status(&self) -> AudioStatus {
        self.sound.borrow().status
    }

    fn configure(&mut self, settings: &AudioSettings) {
        self.sound.borrow_mut().settings = Some(settings.clone());
    }

    fn play(&mut self, cue: SoundCue) {
        self.sound.borrow_mut().cues.push(cue);
    }

    fn stop(&mut self, _channel: AudioChannel) {}

    fn start_sample(&mut self, sample: SoundSample) {
        let (piece, length) = self.choose(sample);
        let piece = piece.and_then(|id| self.place_of(id));
        let mut sound = self.sound.borrow_mut();
        sound.samples.push(sample);
        sound.start(piece, true, length);
    }

    fn play_piece(&mut self, id: &str) {
        let place = self.place_of(id).expect("the library has the piece");
        let mut sound = self.sound.borrow_mut();
        sound.pieces.push(id.to_owned());
        sound.start(Some(place), false, self.library[place].length);
    }

    fn piece_position(&self) -> Option<Duration> {
        let sound = self.sound.borrow();
        let piece = sound.playing().filter(|playing| !playing.is_sample);
        piece.map(|playing| playing.position)
    }

    fn hold_music(&mut self, held: bool) {
        self.sound.borrow_mut().music_held = held;
    }

    fn stop_sample(&mut self) {
        self.sound.borrow_mut().playing = None;
    }

    fn sample_playing(&self) -> bool {
        self.sound.borrow().is_playing()
    }

    fn pieces(&self) -> &[PieceInfo] {
        &self.library
    }

    fn playing_piece(&self) -> Option<&str> {
        let place = self.sound.borrow().playing()?.piece?;
        Some(&self.library[place].id)
    }

    fn tick(&mut self, now: Instant) {
        let mut sound = self.sound.borrow_mut();
        let is_ready = sound.status.is_ready();
        let Some(playing) = &mut sound.playing else {
            return;
        };
        let started = *playing.started.get_or_insert(now);
        playing.position = now.saturating_duration_since(started);
        if playing.position >= playing.length || !is_ready {
            sound.playing = None;
        }
    }
}
