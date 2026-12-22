//! The listen: a sample of a win over music. A music piece plays, then a win starts over it through
//! the same path as a real win, so the music fades out and back in when "Fades on a win" is on, and
//! plays on under the win when it is off. The win piece is cut after its short length. When the
//! listen ends, the music of the game is put back as it was.

use std::time::Duration;

use super::{Engine, MUSIC_GAIN};
use crate::library::{SoundKey, Tag};

/// A listen named by its sounds and durations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenPlan<'a> {
    pub music: &'a str,
    pub win: &'a str,
    pub lead: Duration,
    pub win_for: Duration,
    pub tail: Duration,
}

/// A listen in frames. `id` numbers it as an audition is numbered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listen {
    pub id: u32,
    pub music: SoundKey,
    pub win: SoundKey,
    pub lead: u32,
    pub win_frames: u32,
    pub tail: u32,
}

/// The parts of a listen, in the order they play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Lead,
    Win,
    Cut,
    Tail,
}

#[derive(Debug, Clone, Copy)]
struct Running {
    listen: Listen,
    music_entry: usize,
    saved_music: Option<usize>,
    saved_position: Option<u64>,
    phase: Phase,
    frames_left: u32,
}

#[derive(Debug, Default)]
pub(super) struct ListenVoice {
    running: Option<Running>,
    finished: u32,
}

impl ListenVoice {
    pub(super) fn finished(&self) -> u32 {
        self.finished
    }
}

impl Engine {
    pub(super) fn listen_active(&self) -> bool {
        self.listen.running.is_some()
    }

    pub(super) fn listen_in_win(&self) -> bool {
        self.listen
            .running
            .is_some_and(|running| running.phase == Phase::Win)
    }

    /// Whether `tag` names the music or the win of the running listen.
    pub(super) fn listen_uses_tag(&self, tag: Tag) -> bool {
        self.listen.running.is_some_and(|running| {
            self.library.entry_has_tag(running.music_entry, tag)
                || self
                    .library
                    .shared_entry(running.listen.win)
                    .is_some_and(|entry| self.library.entry_has_tag(entry, tag))
        })
    }

    pub(super) fn start_listen(&mut self, listen: Listen) {
        self.end_listen();
        self.audition.end();
        self.win.stop();
        self.win_entry = None;
        let saved_music = self.current_music;
        let saved_position = self.music.position();
        let Some(music_entry) = self.library.shared_entry(listen.music) else {
            self.listen.finished = listen.id;
            return;
        };
        if !self.start_music_entry(music_entry, None) {
            self.listen.finished = listen.id;
            return;
        }
        self.listen.running = Some(Running {
            listen,
            music_entry,
            saved_music,
            saved_position,
            phase: Phase::Lead,
            frames_left: listen.lead,
        });
    }

    pub(super) fn end_listen(&mut self) {
        let Some(running) = self.listen.running.take() else {
            return;
        };
        self.music.stop();
        self.win.stop();
        self.win_entry = None;
        self.listen.finished = running.listen.id;
        self.music_fade = if self.music_held { 0.0 } else { 1.0 };
        match (running.saved_music, running.saved_position) {
            (Some(entry), Some(position))
                if self.playlist.contains(entry)
                    && self.start_music_entry(entry, Some(position)) => {}
            _ if self.playlist.len() > 0 => self.start_next_music(),
            _ => self.stop_music(),
        }
    }

    pub(super) fn follow_listen_level(&mut self) {
        if let Some(running) = self.listen.running {
            let target = MUSIC_GAIN * self.mix.gain(running.music_entry);
            self.music_gain.ramp_to(target, self.gain_ramp_samples);
        }
    }

    /// Moves the listen to its next phase at the start of a block, once the frames of the current one
    /// have been rendered.
    pub(super) fn advance_listen(&mut self) {
        let Some(mut running) = self.listen.running else {
            return;
        };
        let spent = running.frames_left == 0;
        match running.phase {
            Phase::Lead if spent => self.start_listen_win(&mut running),
            Phase::Win if self.win.is_finished() => self.end_listen_win(&mut running),
            Phase::Win if spent => {
                self.win_gain.ramp_to(0.0, self.gain_ramp_samples);
                running.phase = Phase::Cut;
            }
            Phase::Cut if self.win.is_finished() || self.win_gain.is_settled_zero() => {
                self.end_listen_win(&mut running);
            }
            Phase::Tail if spent => {
                self.end_listen();
                return;
            }
            _ => {}
        }
        self.listen.running = Some(running);
    }

    /// Counts the frames rendered in the current phase of the listen.
    pub(super) fn count_listen(&mut self, frames: u32) {
        if let Some(running) = self.listen.running.as_mut() {
            running.frames_left = running.frames_left.saturating_sub(frames);
        }
    }

    fn start_listen_win(&mut self, running: &mut Running) {
        if let Some(entry) = self.library.shared_entry(running.listen.win) {
            self.start_win(entry);
        }
        running.phase = Phase::Win;
        running.frames_left = running.listen.win_frames;
    }

    fn end_listen_win(&mut self, running: &mut Running) {
        self.win.stop();
        self.win_entry = None;
        running.phase = Phase::Tail;
        running.frames_left = running.listen.tail;
    }

    fn start_music_entry(&mut self, entry: usize, position: Option<u64>) -> bool {
        let Some(seq) = self.library.entry_sequence(entry) else {
            return false;
        };
        let was_finished = self.music.is_finished();
        let started = match position {
            Some(position) => self.music.start_at(seq, position),
            None => self.music.start(seq),
        };
        if started.is_err() {
            return false;
        }
        self.current_music = Some(entry);
        self.music_fade = if position.is_some() && self.music_held {
            0.0
        } else {
            1.0
        };
        let target_gain = MUSIC_GAIN * self.mix.gain(entry);
        if was_finished {
            self.music_gain.snap(target_gain);
        } else {
            self.music_gain.ramp_to(target_gain, self.gain_ramp_samples);
        }
        true
    }

    #[cfg(test)]
    pub(super) fn listen_phase(&self) -> Option<Phase> {
        self.listen.running.map(|running| running.phase)
    }
}
