//! The player window in the application: it fills the window with the pieces of the library, plays
//! and stops what the window asks for, goes on to the next piece when one ends, applies the changes
//! of timbre and sound, and keeps the background music silent while it is open.

use ratatui::layout::Rect;

use super::{App, Modal};
use crate::app::listen::piece_group;
use crate::audio::{AudioStatus, MusicGenre, MusicPlace, PieceInfo};
use crate::screens::settings::options::{SoundField, Step};
use crate::screens::settings::{LEVEL_ZERO_KEY, output_silence};
use crate::settings::{CelebrationFamily, Settings};
use crate::widgets::overlay::{NowPlaying, PieceRow, PlayerRequest, PlayerSound};

const TAG_WIN: &str = "win";
const TAG_MAIN_MENU: &str = "main-menu";
const TAG_DRUMS: &str = "drums";

impl App {
    /// Brings the player window and the sound in step: it runs after every input and whenever a
    /// window opens or closes, so every way out of the player ends its piece and gives the
    /// background music back.
    pub(super) fn settle_player(&mut self) {
        let is_open = matches!(self.modal, Some(Modal::Player(_)));
        if is_open != self.player_open {
            self.player_open = is_open;
            if is_open {
                self.settle_sample();
            } else if self.audio.sample_playing() {
                self.audio.stop_sample();
            }
            self.audio.hold_music(is_open);
        }
        let Some(Modal::Player(window)) = &mut self.modal else {
            return;
        };
        let was_playing = window.playing_id().map(str::to_owned);
        let request = window.take_request();
        let by_request = matches!(request, Some(PlayerRequest::Play(_) | PlayerRequest::Stop));
        match request {
            Some(PlayerRequest::Play(id)) => self.audio.play_piece(&id),
            Some(PlayerRequest::Stop) => self.audio.stop_sample(),
            Some(PlayerRequest::Timbre(step)) => self.step_timbre(step),
            Some(PlayerRequest::Sound(sound)) => {
                let mut settings = self.settings.clone();
                settings.audio.set_sound(sound);
                self.apply_settings(settings);
            }
            None => {}
        }
        self.refresh_player();
        if let Some(finished) = was_playing.filter(|_| !by_request && self.has_piece_ended()) {
            self.play_next(&finished);
        }
    }

    /// A piece that fell silent while the output works ended by itself; a lost output or a failed
    /// style is no end.
    fn has_piece_ended(&self) -> bool {
        self.audio.playing_piece().is_none() && self.audio.status().is_ready()
    }

    fn play_next(&mut self, finished: &str) {
        let Some(Modal::Player(window)) = &mut self.modal else {
            return;
        };
        let Some(id) = window.follow(finished) else {
            return;
        };
        if let Some((width, height)) = self.area {
            window.reveal(Rect::new(0, 0, width, height));
        }
        self.audio.play_piece(&id);
        self.refresh_player();
    }

    fn step_timbre(&mut self, step: Step) {
        let settings = SoundField::Style.changed(&self.settings, step, &self.sound_styles);
        self.apply_settings(settings);
    }

    fn refresh_player(&mut self) {
        let status = self.audio.status();
        let rows = self
            .audio
            .pieces()
            .iter()
            .map(|piece| piece_row(piece, &self.settings, status))
            .collect();
        let playing = self
            .audio
            .playing_piece()
            .zip(self.audio.piece_position())
            .map(|(id, position)| NowPlaying {
                id: id.to_owned(),
                position,
            });
        let sound = PlayerSound {
            timbre: SoundField::Style.value_text(&self.settings, &self.sound_styles),
            sound: self.settings.audio.sound(),
            available: status.is_ready(),
        };
        let silence = output_silence(&self.settings, status);
        if let Some(Modal::Player(window)) = &mut self.modal {
            window.refresh(rows, playing, silence, sound);
        }
    }
}

fn has_tag(piece: &PieceInfo, wanted: &str) -> bool {
    piece.tags.iter().any(|tag| tag == wanted)
}

fn piece_row(piece: &PieceInfo, settings: &Settings, status: AudioStatus) -> PieceRow {
    let (place_key, allowed) = place_of(piece, settings);
    let level = if has_tag(piece, TAG_WIN) {
        settings.audio.win.level
    } else {
        settings.audio.music.level
    };
    PieceRow {
        id: piece.id.clone(),
        title: piece.title.clone(),
        group_key: piece_group(piece).map(|(_, key)| key),
        place_key,
        allowed,
        length: piece.length,
        silence: output_silence(settings, status).or((level == 0).then_some(LEVEL_ZERO_KEY)),
    }
}

/// The localization key of the place where the game plays `piece`, and whether `settings` let it.
fn place_of(piece: &PieceInfo, settings: &Settings) -> (&'static str, bool) {
    let audio = &settings.audio;
    if has_tag(piece, TAG_WIN) {
        let allowed = audio.win.enabled && family_is_chosen(piece, settings);
        return ("settings.player.after_win", allowed);
    }
    if has_tag(piece, TAG_MAIN_MENU) {
        let in_menu = audio.music_place == MusicPlace::Everywhere;
        return ("settings.player.main_menu", audio.music.enabled && in_menu);
    }
    let genre = piece.tags.iter().find_map(|tag| MusicGenre::from_id(tag));
    let chosen = genre.is_none_or(|genre| audio.genres.contains(genre));
    ("settings.player.in_game", audio.music.enabled && chosen)
}

/// Whether the win celebration may take the family of `piece`; none chosen means every family.
fn family_is_chosen(piece: &PieceInfo, settings: &Settings) -> bool {
    let family = if has_tag(piece, TAG_DRUMS) {
        CelebrationFamily::DrumRoll
    } else {
        CelebrationFamily::Trumpets
    };
    settings.celebrations.is_empty() || settings.celebrations.contains(family)
}
