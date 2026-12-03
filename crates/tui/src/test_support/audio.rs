//! The recording audio double and the log it fills.

use std::cell::RefCell;
use std::rc::Rc;

use crate::audio::{Audio, AudioChannel, AudioSettings, AudioStatus, SoundCue};

/// One call to the recording audio double.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioCall {
    Configure(AudioSettings),
    Play(SoundCue),
}

/// What the recording audio double was asked to do; `calls` keeps the order of both lists.
#[derive(Debug, Default)]
pub struct AudioLog {
    pub cues: Vec<SoundCue>,
    pub configured: Vec<AudioSettings>,
    pub calls: Vec<AudioCall>,
}

/// Audio double that records cues and configurations and reports itself ready.
pub struct RecordingAudio(pub Rc<RefCell<AudioLog>>);

impl Audio for RecordingAudio {
    fn status(&self) -> AudioStatus {
        AudioStatus::Ready
    }

    fn configure(&mut self, settings: &AudioSettings) {
        let mut log = self.0.borrow_mut();
        log.configured.push(settings.clone());
        log.calls.push(AudioCall::Configure(settings.clone()));
    }

    fn play(&mut self, cue: SoundCue) {
        let mut log = self.0.borrow_mut();
        log.cues.push(cue);
        log.calls.push(AudioCall::Play(cue));
    }

    fn stop(&mut self, _channel: AudioChannel) {}
}
