//! The player window in the application: it fills the window with the pieces of the library, plays
//! and stops what the window asks for, goes on to the next piece when one ends, applies the changes
//! of timbre and sound, and keeps the background music silent while it is open.

use ratatui::layout::Rect;

use super::{App, Modal};
use crate::app::listen::PieceGroup;
use crate::audio::{AudioChannel, AudioStatus, DEFAULT_PIECE_SPEED, MusicGenre, PieceInfo};
use crate::screens::settings::{LEVEL_ZERO_KEY, output_silence};
use crate::settings::{Settings, SoundField, SoundSlider, Step};
use crate::widgets::overlay::{NotPicked, NowPlaying, PieceRow, PlayerRequest, PlayerSound};

const TAG_WIN: &str = "win";
const TAG_MAIN_MENU: &str = "main-menu";

impl App {
    /// Brings the player window and the sound in step: it runs after every input and whenever a
    /// window opens or closes, so every way out of the player ends its piece and gives the
    /// background music back.
    pub(super) fn settle_player(&mut self) {
        let is_open = matches!(self.overlays.modal, Some(Modal::Player(_)));
        if is_open != self.view.player_open() {
            self.view.set_player_open(is_open);
            if is_open {
                self.settle_sample();
            } else {
                self.services.audio.set_piece_speed(DEFAULT_PIECE_SPEED);
                if self.services.audio.sample_playing() {
                    self.services.audio.stop_sample();
                }
            }
            self.services.audio.hold_music(is_open);
        }
        let Some(Modal::Player(window)) = &mut self.overlays.modal else {
            return;
        };
        let was_playing = window.playing_id().map(str::to_owned);
        let request = window.take_request();
        let by_request = matches!(request, Some(PlayerRequest::Play(_) | PlayerRequest::Stop));
        match request {
            Some(PlayerRequest::Play(id)) => self.services.audio.play_piece(&id),
            Some(PlayerRequest::Stop) => self.services.audio.stop_sample(),
            Some(PlayerRequest::Seek(position)) => self.services.audio.seek_piece(position),
            Some(PlayerRequest::Speed(percent)) => self.services.audio.set_piece_speed(percent),
            Some(PlayerRequest::Timbre(step)) => self.step_timbre(step),
            Some(PlayerRequest::Sound(sound)) => {
                let mut settings = self.settings.clone();
                settings.audio.set_sound(sound);
                self.apply_settings(settings);
            }
            Some(PlayerRequest::Equalizer(equalizer)) => {
                let mut settings = self.settings.clone();
                settings.audio.equalizer = equalizer;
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
        self.services.audio.playing_piece().is_none() && self.services.audio.status().is_ready()
    }

    fn play_next(&mut self, finished: &str) {
        let Some(Modal::Player(window)) = &mut self.overlays.modal else {
            return;
        };
        let Some(id) = window.follow(finished) else {
            return;
        };
        if let Some((width, height)) = self.view.area() {
            window.reveal(Rect::new(0, 0, width, height));
        }
        self.services.audio.play_piece(&id);
        self.refresh_player();
    }

    fn step_timbre(&mut self, step: Step) {
        let settings = SoundField::Style.changed(&self.settings, step, &self.view.sound_styles);
        self.apply_settings(settings);
    }

    fn refresh_player(&mut self) {
        let status = self.services.audio.status();
        let rows = self
            .services
            .audio
            .pieces()
            .iter()
            .map(|piece| piece_row(piece, &self.settings, status))
            .collect();
        let playing = self
            .services
            .audio
            .playing_piece()
            .zip(self.services.audio.piece_position())
            .map(|(id, position)| NowPlaying {
                id: id.to_owned(),
                position,
            });
        let sound = PlayerSound {
            timbre: SoundField::Style.value_text(&self.settings, &self.view.sound_styles),
            sound: self.settings.audio.sound(),
            equalizer: self.settings.audio.equalizer,
            available: status.is_ready(),
        };
        let silence = output_silence(&self.settings, status);
        if let Some(Modal::Player(window)) = &mut self.overlays.modal {
            window.refresh(rows, playing, silence, sound);
        }
    }
}

fn has_tag(piece: &PieceInfo, wanted: &str) -> bool {
    piece.tags.iter().any(|tag| tag == wanted)
}

fn piece_row(piece: &PieceInfo, settings: &Settings, status: AudioStatus) -> PieceRow {
    let (place_key, not_picked) = place_of(piece, settings);
    let level = if has_tag(piece, TAG_WIN) {
        settings.audio.win_music.level
    } else if has_tag(piece, TAG_MAIN_MENU) {
        settings.audio.menu_music.level
    } else {
        settings.audio.game_music.level
    };
    PieceRow {
        id: piece.id.clone(),
        title: piece.title.clone(),
        group_key: PieceGroup::of(piece).map(PieceGroup::label_key),
        place_key,
        not_picked,
        length: piece.length,
        silence: output_silence(settings, status).or((level == 0).then_some(LEVEL_ZERO_KEY)),
    }
}

const OFF_SOUND_KEY: &str = "settings.player.off_sound";
const OFF_GROUP_KEY: &str = "settings.player.off_group";

const fn off_sound() -> NotPicked {
    NotPicked {
        key: OFF_SOUND_KEY,
        name: None,
    }
}

const fn off_group(name: &'static str) -> NotPicked {
    NotPicked {
        key: OFF_GROUP_KEY,
        name: Some(name),
    }
}

/// The localization key of the place where the game plays `piece`, and why `settings` do not let
/// it choose `piece` by itself, if so.
fn place_of(piece: &PieceInfo, settings: &Settings) -> (&'static str, Option<NotPicked>) {
    let audio = &settings.audio;
    let (place_key, reason) = if has_tag(piece, TAG_WIN) {
        ("settings.player.after_win", win_reason(piece, settings))
    } else if has_tag(piece, TAG_MAIN_MENU) {
        (
            "settings.player.main_menu",
            music_reason(
                piece,
                settings,
                audio.menu_music.enabled,
                SoundSlider::Channel(AudioChannel::MenuMusic).label_key(),
            ),
        )
    } else {
        (
            "settings.player.in_game",
            music_reason(
                piece,
                settings,
                audio.game_music.enabled,
                SoundSlider::Channel(AudioChannel::GameMusic).label_key(),
            ),
        )
    };
    let not_picked = if audio.enabled {
        reason
    } else {
        Some(off_sound())
    };
    (place_key, not_picked)
}

fn win_reason(piece: &PieceInfo, settings: &Settings) -> Option<NotPicked> {
    if !settings.audio.win_music.enabled {
        return Some(off_group(
            SoundSlider::Channel(AudioChannel::WinMusic).label_key(),
        ));
    }
    if !family_is_chosen(piece, settings) {
        return Some(NotPicked {
            key: OFF_GROUP_KEY,
            name: PieceGroup::of(piece).map(PieceGroup::label_key),
        });
    }
    None
}

fn music_reason(
    piece: &PieceInfo,
    settings: &Settings,
    channel_on: bool,
    channel_key: &'static str,
) -> Option<NotPicked> {
    if !channel_on {
        return Some(off_group(channel_key));
    }
    let genre = piece.tags.iter().find_map(|tag| MusicGenre::from_id(tag));
    genre
        .filter(|genre| !settings.audio.genres.contains(*genre))
        .map(|genre| off_group(genre.label_key()))
}

/// Whether the win celebration may take the family of `piece`.
fn family_is_chosen(piece: &PieceInfo, settings: &Settings) -> bool {
    match PieceGroup::of(piece) {
        Some(PieceGroup::Win(family)) => settings.win_families().contains(family),
        Some(PieceGroup::Genre(_)) | None => false,
    }
}
