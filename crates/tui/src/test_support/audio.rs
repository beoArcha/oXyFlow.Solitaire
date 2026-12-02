//! The recording audio double and the log it fills.

use std::cell::RefCell;
use std::rc::Rc;

use crate::audio::{Audio, AudioChannel, AudioSettings, AudioStatus, SoundCue};

/// What the recording audio double was asked to do.
#[derive(Debug, Default)]
pub struct AudioLog {
    pub cues: Vec<SoundCue>,
    pub configured: Vec<AudioSettings>,
}

/// Audio double that records cues and configurations and reports itself ready.
pub struct RecordingAudio(pub Rc<RefCell<AudioLog>>);

impl Audio for RecordingAudio {
    fn status(&self) -> AudioStatus {
        AudioStatus::Ready
    }

    fn configure(&mut self, settings: &AudioSettings) {
        self.0.borrow_mut().configured.push(settings.clone());
    }

    fn play(&mut self, cue: SoundCue) {
        self.0.borrow_mut().cues.push(cue);
    }

    fn stop(&mut self, _channel: AudioChannel) {}
}
