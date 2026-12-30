//! Fast-forward replay of MIDI events for seeking inside a [`Sequence`] without heap allocation.

use super::Synth;
use super::voice::NoteStart;
use crate::sequence::{Event, EventKind};

impl Synth {
    /// Moves the playing sequence to `position` samples while reconstructing notes that started
    /// before `position` and still sound there. Previously sounding voices fade out over 2 ms and
    /// reconstructed voices fade in over 2 ms. A position at or past the end stops the sequence with
    /// the same 2 ms fade-out.
    pub fn seek_to(&mut self, position: u64) {
        let Some(playback) = self.playback.take() else {
            return;
        };
        self.cut_active_voices();
        let sequence = playback.sequence;
        let position = position.min(sequence.length());
        if position >= sequence.length() {
            self.voices_fade = 1.0;
            return;
        }
        let cursor = sequence
            .events()
            .partition_point(|event| event.sample < position);
        self.replay_until(&sequence.events()[..cursor], position);
        self.voices_fade = 0.0;
        self.playback = Some(super::Playback {
            sequence,
            cursor,
            position,
            position_frac: 0,
        });
    }

    fn replay_until(&mut self, events: &[Event], target: u64) {
        self.seek_times.fill(0);
        self.started_notes = 0;
        for &event in events {
            match event.kind {
                EventKind::NoteOn {
                    channel,
                    key,
                    velocity,
                    program,
                } => self.replay_note_on(
                    event.sample,
                    NoteStart {
                        channel,
                        key,
                        velocity,
                    },
                    program,
                ),
                EventKind::NoteOff { channel, key } => {
                    self.replay_note_off(event.sample, channel, key);
                }
            }
        }
        self.advance_replayed_voices(target);
    }

    fn replay_note_on(&mut self, sample: u64, note: NoteStart, program: u8) {
        let Some(timbre) = self.kit.timbre_for(note.channel, note.key, program) else {
            return;
        };
        self.retire_released_at(sample);
        self.started_notes += 1;
        let order = self.started_notes;
        let sample_rate = self.sample_rate as f32;
        let Some(index) = self.select_voice() else {
            return;
        };
        if let Some(voice) = self.voices.get_mut(index) {
            voice.start(note, &timbre, sample_rate, order);
        }
        if let Some(time) = self.seek_times.get_mut(index) {
            *time = sample;
        }
    }

    fn replay_note_off(&mut self, sample: u64, channel: u8, key: u8) {
        let index = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, voice)| voice.is_held(channel, key))
            .min_by_key(|(_, voice)| voice.order())
            .map(|(index, _)| index);
        let Some(index) = index else {
            return;
        };
        let elapsed = sample.saturating_sub(self.seek_times.get(index).copied().unwrap_or(0));
        if let Some(voice) = self.voices.get_mut(index) {
            voice.advance_fast(elapsed);
            voice.release();
        }
        if let Some(time) = self.seek_times.get_mut(index) {
            *time = sample;
        }
    }

    fn retire_released_at(&mut self, sample: u64) {
        for (voice, time) in self.voices.iter_mut().zip(self.seek_times.iter_mut()) {
            if voice.is_released() {
                voice.advance_fast(sample.saturating_sub(*time));
                *time = sample;
            }
        }
    }

    fn advance_replayed_voices(&mut self, target: u64) {
        for (voice, time) in self.voices.iter_mut().zip(self.seek_times.iter_mut()) {
            if voice.is_active() {
                voice.advance_fast(target.saturating_sub(*time));
                if voice.is_silent_sustain() {
                    voice.silence();
                }
            }
            *time = target;
        }
    }
}
