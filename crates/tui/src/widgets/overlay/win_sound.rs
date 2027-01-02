//! Win-screen celebration playback state and win-sound settings model.

use std::time::Duration;

use super::win::{MENU, MUTE_ALWAYS, MUTE_NOW, NEW_GAME, SAME_SEED, SKIP, WIN_SLIDER};
use crate::audio::{AudioStatus, ChannelSettings};
use crate::celebration::{self, CelebrationFrame, CelebrationId, Pace};
use crate::clock::Instant;
use crate::settings::Settings;
use crate::widgets::sound_row::{self, SoundRow};

/// Focus order of the win screen's controls, starting at the sound slider.
const FOCUS_ORDER: [usize; 7] = [
    WIN_SLIDER,
    MUTE_NOW,
    MUTE_ALWAYS,
    SKIP,
    NEW_GAME,
    SAME_SEED,
    MENU,
];

/// Playback and win-sound state owned by `Modal::Win`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinState {
    pub frames: &'static [CelebrationFrame],
    pub pace: Pace,
    pub frame: usize,
    pub anim_done: bool,
    pub has_animation: bool,
    pub started_at: Option<Instant>,
    pub audio_status: AudioStatus,
    pub sound_enabled: bool,
    pub win_channel: ChannelSettings,
    pub can_mute_now: bool,
    pub muted_now: bool,
    pub stop_sound: bool,
    pub refused: bool,
    pub undo_note: bool,
    pub sound_row: SoundRow,
}

impl Default for WinState {
    fn default() -> Self {
        Self {
            frames: celebration::spec(CelebrationId::default()).frames,
            pace: Pace::Steady,
            frame: 0,
            anim_done: true,
            has_animation: false,
            started_at: None,
            audio_status: AudioStatus::NoDevice,
            sound_enabled: false,
            win_channel: ChannelSettings::FULL,
            can_mute_now: false,
            muted_now: false,
            stop_sound: false,
            refused: false,
            undo_note: false,
            sound_row: SoundRow::default(),
        }
    }
}

impl WinState {
    /// Initializes playback and win-sound state when opening the win screen.
    pub fn open(
        frames: &'static [CelebrationFrame],
        now: Instant,
        settings: &Settings,
        audio_status: AudioStatus,
    ) -> Self {
        let (frame, anim_done) =
            Pace::Steady.frame_at(frames.len(), Duration::ZERO, settings.reduced_motion);
        let win_channel = settings.audio.win_music.clamped();
        let sound_enabled = settings.audio.enabled;
        let can_mute_now = audio_status.is_ready()
            && sound_enabled
            && win_channel.enabled
            && settings.audio.master > 0
            && win_channel.level > 0;
        Self {
            frames,
            pace: Pace::Steady,
            frame,
            anim_done,
            has_animation: !anim_done,
            started_at: (!anim_done).then_some(now),
            audio_status,
            sound_enabled,
            win_channel,
            can_mute_now,
            muted_now: false,
            stop_sound: false,
            refused: false,
            undo_note: false,
            sound_row: SoundRow::default(),
        }
    }

    /// The same state with its frames changing at `pace`.
    pub fn at_pace(self, pace: Pace) -> Self {
        Self { pace, ..self }
    }

    fn elapsed(&self, now: Instant) -> Duration {
        self.started_at
            .map_or(Duration::ZERO, |start| now.saturating_duration_since(start))
    }

    /// How long the frame shown at `now` still stands, when its end is not left to the interface
    /// tick.
    pub fn time_to_change(&self, now: Instant) -> Option<Duration> {
        if self.anim_done {
            return None;
        }
        let elapsed = self.elapsed(now);
        let change = self.pace.next_change(elapsed)?;
        Some(change.saturating_sub(elapsed))
    }

    pub fn current_frame(&self, celebration: CelebrationId) -> &'static CelebrationFrame {
        self.frames
            .get(self.frame)
            .unwrap_or_else(|| celebration::spec(celebration).static_frame())
    }

    pub fn is_animating(&self) -> bool {
        !self.anim_done
    }

    /// Advances the frame at `now`. Returns `true` only when the visible frame or done state
    /// changes.
    pub fn tick(&mut self, now: Instant, focus: &mut usize) -> bool {
        if self.anim_done {
            return false;
        }
        let elapsed = self.elapsed(now);
        let (next, done) = self.pace.frame_at(self.frames.len(), elapsed, false);
        if next == self.frame && done == self.anim_done {
            return false;
        }
        self.frame = next;
        self.anim_done = done;
        if done {
            self.repair_focus(focus);
        }
        true
    }

    /// Updates the cached audio device status and repairs focus if a control became unreachable.
    pub fn set_audio_status(&mut self, status: AudioStatus, focus: &mut usize) {
        if status == self.audio_status {
            return;
        }
        self.audio_status = status;
        self.repair_focus(focus);
    }

    pub fn sound_controls_active(&self) -> bool {
        self.audio_status.is_ready() && self.sound_enabled
    }

    pub fn can_mute_now(&self) -> bool {
        self.sound_controls_active()
            && self.win_channel.enabled
            && self.can_mute_now
            && !self.muted_now
    }

    pub fn is_reachable(&self, index: usize) -> bool {
        match index {
            NEW_GAME | SAME_SEED | MENU => true,
            SKIP => self.is_animating(),
            WIN_SLIDER | MUTE_ALWAYS => self.sound_controls_active(),
            MUTE_NOW => self.can_mute_now(),
            _ => false,
        }
    }

    pub fn repair_focus(&self, focus: &mut usize) {
        if !self.is_reachable(*focus) {
            *focus = NEW_GAME;
        }
    }

    pub fn step_focus(&self, focus: &mut usize, forward: bool) {
        self.repair_focus(focus);
        let Some(pos) = FOCUS_ORDER.iter().position(|item| *item == *focus) else {
            *focus = NEW_GAME;
            return;
        };
        let len = FOCUS_ORDER.len();
        for offset in 1..=len {
            let next_pos = if forward {
                (pos + offset) % len
            } else {
                (pos + len - offset % len) % len
            };
            let candidate = FOCUS_ORDER[next_pos];
            if self.is_reachable(candidate) {
                *focus = candidate;
                return;
            }
        }
    }

    pub fn skip(&mut self, focus: &mut usize) {
        self.frame = self.frames.len().saturating_sub(1);
        self.anim_done = true;
        self.muted_now = true;
        self.stop_sound = true;
        self.repair_focus(focus);
    }

    pub fn mute_now(&mut self, focus: &mut usize) {
        if !self.can_mute_now() {
            self.refused = true;
            return;
        }
        self.muted_now = true;
        self.stop_sound = true;
        self.repair_focus(focus);
    }

    pub fn apply_win_channel(&mut self, focus: &mut usize, next: ChannelSettings) {
        self.win_channel = next;
        if !next.enabled {
            self.muted_now = true;
            self.stop_sound = true;
        }
        self.repair_focus(focus);
    }

    pub fn toggle_always(&mut self, focus: &mut usize) {
        if !self.sound_controls_active() {
            self.refused = true;
            return;
        }
        let next = ChannelSettings {
            enabled: !self.win_channel.enabled,
            ..self.win_channel
        };
        self.apply_win_channel(focus, next);
    }

    pub fn note_undo(&mut self) {
        self.undo_note = true;
        self.refused = true;
    }

    pub fn step_volume(&mut self, forward: bool) {
        if !self.sound_controls_active() {
            self.refused = true;
            return;
        }
        self.win_channel = sound_row::step_value(self.win_channel, forward);
    }
}
