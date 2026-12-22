//! The sample of the Sound tab. It lives as long as the row it was started for would start the same
//! one, so every way out of that row ends it in [`App::settle_sample`].

use super::App;
use crate::action::Screen;
use crate::audio::{MusicGenre, PieceInfo, SoundSample};
use crate::screens::PlayingPiece;
use crate::screens::settings::options::Field;
use crate::settings::CelebrationChoice;

const WIN_FAMILIES: [(&str, &str); 2] = [
    ("drums", CelebrationChoice::DrumRoll.label_key()),
    ("trumpets", CelebrationChoice::Trumpets.label_key()),
];

impl App {
    /// Starts the sample of the focused row, stops it while it plays, or switches to it from the
    /// sample of another row that plays.
    pub(super) fn toggle_sample(&mut self) {
        let wanted = self.wanted_sample();
        if self.audio.sample_playing() {
            let playing = self.sample;
            self.end_sample();
            if wanted == playing {
                return;
            }
        }
        self.sample = wanted;
        if let Some((_, sample)) = self.sample {
            self.audio.start_sample(sample);
            self.refresh_sample_piece();
        }
    }

    /// Ends a sample whose row no longer asks for it, and forgets one that ended by itself.
    pub(super) fn settle_sample(&mut self) {
        if self.sample.is_none() {
            self.sample_piece = None;
            return;
        }
        if !self.audio.sample_playing() {
            self.sample = None;
            self.sample_piece = None;
        } else if self.wanted_sample() != self.sample {
            self.end_sample();
        } else {
            self.refresh_sample_piece();
        }
    }

    fn end_sample(&mut self) {
        self.sample = None;
        self.sample_piece = None;
        self.audio.stop_sample();
    }

    fn refresh_sample_piece(&mut self) {
        let Some((_, sample)) = self.sample else {
            self.sample_piece = None;
            return;
        };
        if matches!(sample, SoundSample::Overall) {
            self.sample_piece = None;
            return;
        }
        let Some(id) = self.audio.playing_piece().map(str::to_owned) else {
            self.sample_piece = None;
            return;
        };
        let pieces = self.audio.pieces();
        self.sample_piece = pieces
            .iter()
            .find(|piece| piece.id == id)
            .and_then(|piece| piece_line(piece, pieces));
    }

    fn wanted_sample(&self) -> Option<(Field, SoundSample)> {
        let in_reach = !self.quit
            && self.screen == Screen::Settings
            && !self.modal_takes_keys()
            && !self.too_small();
        in_reach
            .then(|| {
                self.screens
                    .settings
                    .sample(&self.settings, self.audio.status())
            })
            .flatten()
    }
}

fn piece_line(piece: &PieceInfo, pieces: &[PieceInfo]) -> Option<PlayingPiece> {
    let (tag, group_key) = piece_group(piece)?;
    piece_in_group(piece, pieces, tag, group_key)
}

/// The tag and the localization key of the genre or the win family of `piece`; `None` for a piece
/// of neither, as the one of the main menu.
pub(super) fn piece_group(piece: &PieceInfo) -> Option<(&'static str, &'static str)> {
    if let Some(genre) = piece.tags.iter().find_map(|tag| MusicGenre::from_id(tag)) {
        return Some((genre.id(), genre.label_key()));
    }
    WIN_FAMILIES
        .into_iter()
        .find(|(tag, _)| piece.tags.iter().any(|candidate| candidate == tag))
}

fn piece_in_group(
    piece: &PieceInfo,
    pieces: &[PieceInfo],
    tag: &str,
    group_key: &'static str,
) -> Option<PlayingPiece> {
    let matching: Vec<&PieceInfo> = pieces
        .iter()
        .filter(|candidate| candidate.tags.iter().any(|candidate| candidate == tag))
        .collect();
    let index = matching
        .iter()
        .position(|candidate| candidate.id == piece.id)?
        + 1;
    Some(PlayingPiece {
        title: piece.title.clone(),
        group_key,
        index,
        count: matching.len(),
    })
}
