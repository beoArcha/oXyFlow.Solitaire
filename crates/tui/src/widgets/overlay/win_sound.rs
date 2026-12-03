//! Win-screen celebration playback state and win-sound settings model.

use std::time::{Duration, Instant};

use super::win::{MENU, MUTE_ALWAYS, MUTE_NOW, NEW_GAME, SAME_SEED, SKIP, WIN_SLIDER};
use crate::audio::{AudioStatus, ChannelSettings};
use crate::celebration::{self, CelebrationFrame, CelebrationId};
use crate::settings::Settings;
use crate::widgets::sound_row::{self, SoundRow};

const FOCUS_ORDER: [usize; 7] = [
    WIN_SLIDER,
    MUTE_NOW,
    MUTE_ALWAYS,
    SKIP,
    NEW_GAME,
    SAME_SEED,
    MENU,
];

pub(super) const MUTE_BUTTON_GAP: u16 = 2;

/// Playback and win-sound state owned by `Modal::Win`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinState {
    pub frame: usize,
    pub anim_done: bool,
    pub started_at: Option<Instant>,
    pub reduced_motion: bool,
    pub audio_status: AudioStatus,
    pub sound_enabled: bool,
    pub win_channel: ChannelSettings,
    pub can_mute_now: bool,
    pub muted_now: bool,
    pub stop_sound: bool,
    pub sound_row: SoundRow,
    #[cfg(test)]
    pub frames_override: Option<&'static [CelebrationFrame]>,
}

impl Default for WinState {
    fn default() -> Self {
        Self {
            frame: 0,
            anim_done: true,
            started_at: None,
            reduced_motion: false,
            audio_status: AudioStatus::NoDevice,
            sound_enabled: false,
            win_channel: ChannelSettings::default(),
            can_mute_now: false,
            muted_now: false,
            stop_sound: false,
            sound_row: SoundRow::default(),
            #[cfg(test)]
            frames_override: None,
        }
    }
}

impl WinState {
    /// Initializes playback and win-sound state when opening the win screen.
    pub fn open(
        celebration: CelebrationId,
        now: Instant,
        settings: &Settings,
        audio_status: AudioStatus,
        #[cfg(test)] frames_override: Option<&'static [CelebrationFrame]>,
    ) -> Self {
        let count = {
            #[cfg(test)]
            {
                frames_override.map_or_else(
                    || celebration::spec(celebration).frames.len(),
                    <[CelebrationFrame]>::len,
                )
            }
            #[cfg(not(test))]
            {
                celebration::spec(celebration).frames.len()
            }
        };
        let (frame, anim_done) =
            celebration::frame_at(count, Duration::ZERO, settings.reduced_motion);
        let win_channel = settings.audio.win.clamped();
        let sound_enabled = settings.audio.enabled;
        let can_mute_now = audio_status.is_ready()
            && sound_enabled
            && win_channel.enabled
            && settings.audio.master > 0
            && win_channel.level > 0;
        Self {
            frame,
            anim_done,
            started_at: (!anim_done).then_some(now),
            reduced_motion: settings.reduced_motion,
            audio_status,
            sound_enabled,
            win_channel,
            can_mute_now,
            muted_now: false,
            stop_sound: false,
            sound_row: SoundRow::default(),
            #[cfg(test)]
            frames_override,
        }
    }

    pub fn frames(&self, celebration: CelebrationId) -> &'static [CelebrationFrame] {
        #[cfg(test)]
        if let Some(frames) = self.frames_override {
            return frames;
        }
        celebration::spec(celebration).frames
    }

    pub fn current_frame(&self, celebration: CelebrationId) -> &'static CelebrationFrame {
        self.frames(celebration)
            .get(self.frame)
            .unwrap_or_else(|| celebration::spec(celebration).static_frame())
    }

    pub fn is_animating(&self, celebration: CelebrationId) -> bool {
        !self.anim_done && !self.reduced_motion && self.frames(celebration).len() > 1
    }

    /// Advances the frame at `now`. Returns `true` only when the visible frame or done state
    /// changes.
    pub fn tick(&mut self, celebration: CelebrationId, now: Instant, focus: &mut usize) -> bool {
        if self.anim_done {
            return false;
        }
        let count = self.frames(celebration).len();
        let elapsed = self
            .started_at
            .map_or(Duration::ZERO, |start| now.saturating_duration_since(start));
        let (next, done) = celebration::frame_at(count, elapsed, self.reduced_motion);
        if next == self.frame && done == self.anim_done {
            return false;
        }
        self.frame = next;
        self.anim_done = done;
        if done {
            self.repair_focus(celebration, focus);
        }
        true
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

    pub fn is_reachable(&self, celebration: CelebrationId, index: usize) -> bool {
        match index {
            NEW_GAME | SAME_SEED | MENU => true,
            SKIP => self.is_animating(celebration),
            WIN_SLIDER | MUTE_ALWAYS => self.sound_controls_active(),
            MUTE_NOW => self.can_mute_now(),
            _ => false,
        }
    }

    pub fn repair_focus(&self, celebration: CelebrationId, focus: &mut usize) {
        if !self.is_reachable(celebration, *focus) {
            *focus = NEW_GAME;
        }
    }

    pub fn step_focus(&self, celebration: CelebrationId, focus: &mut usize, forward: bool) {
        self.repair_focus(celebration, focus);
        let pos = FOCUS_ORDER
            .iter()
            .position(|item| *item == *focus)
            .unwrap_or(4);
        let len = FOCUS_ORDER.len();
        for offset in 1..=len {
            let next_pos = if forward {
                (pos + offset) % len
            } else {
                (pos + len - offset % len) % len
            };
            let candidate = FOCUS_ORDER[next_pos];
            if self.is_reachable(celebration, candidate) {
                *focus = candidate;
                return;
            }
        }
    }

    pub fn skip(&mut self, celebration: CelebrationId, focus: &mut usize) {
        self.frame = self.frames(celebration).len().saturating_sub(1);
        self.anim_done = true;
        self.muted_now = true;
        self.stop_sound = true;
        self.repair_focus(celebration, focus);
    }

    pub fn mute_now(&mut self, celebration: CelebrationId, focus: &mut usize) {
        if self.can_mute_now() {
            self.muted_now = true;
            self.stop_sound = true;
            self.repair_focus(celebration, focus);
        }
    }

    pub fn toggle_always(&mut self, celebration: CelebrationId, focus: &mut usize) {
        if !self.sound_controls_active() {
            return;
        }
        self.win_channel.enabled = !self.win_channel.enabled;
        if !self.win_channel.enabled {
            self.muted_now = true;
            self.stop_sound = true;
        }
        self.repair_focus(celebration, focus);
    }

    pub fn step_volume(&mut self, forward: bool) {
        if self.sound_controls_active() {
            self.win_channel = sound_row::step_value(self.win_channel, forward);
        }
    }
}
