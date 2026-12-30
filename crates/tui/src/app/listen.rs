//! The sample of the Sound tab. It lives as long as the row it was started for would start the same
//! one, so every way out of that row ends it in [`App::settle_sample`].

use super::App;
use crate::action::Screen;
use crate::audio::{MusicGenre, PieceInfo, SoundSample};
use crate::settings::{CelebrationChoice, CelebrationFamilies, CelebrationFamily, SoundField};
use crate::view::PlayingPiece;

/// The tags of the win families. A winter piece also has the tag of its solo, so `winter` is first.
const WIN_FAMILIES: [(&str, CelebrationFamily); 3] = [
    ("winter", CelebrationFamily::WinterHolidays),
    ("drums", CelebrationFamily::DrumRoll),
    ("trumpets", CelebrationFamily::Trumpets),
];

/// What the interface names a piece by. The piece of the main menu without a genre is in none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PieceGroup {
    Genre(MusicGenre),
    Win(CelebrationFamily),
}

impl PieceGroup {
    pub(super) fn of(piece: &PieceInfo) -> Option<Self> {
        let genre = piece.tags.iter().find_map(|tag| MusicGenre::from_id(tag));
        let family = WIN_FAMILIES
            .into_iter()
            .find(|(tag, _)| piece.tags.iter().any(|candidate| candidate == tag));
        genre
            .map(Self::Genre)
            .or(family.map(|(_, family)| Self::Win(family)))
    }

    pub(super) const fn label_key(self) -> &'static str {
        match self {
            Self::Genre(genre) => genre.label_key(),
            Self::Win(family) => {
                CelebrationChoice::from_families(CelebrationFamilies::only(family)).label_key()
            }
        }
    }
}

impl App {
    /// Starts the sample of the focused row, stops it while it plays, or switches to it from the
    /// sample of another row that plays.
    pub(super) fn toggle_sample(&mut self) {
        let wanted = self.wanted_sample();
        if self.services.audio.sample_playing() {
            let playing = self.view.sample;
            self.end_sample();
            if wanted == playing {
                return;
            }
        }
        self.view.sample = wanted;
        if let Some((_, sample)) = self.view.sample {
            self.services.audio.start_sample(sample);
            self.refresh_sample_piece();
        }
    }

    /// Ends a sample whose row no longer asks for it, and forgets one that ended by itself.
    pub(super) fn settle_sample(&mut self) {
        if self.view.sample.is_none() {
            self.view.set_sample_piece(None);
            return;
        }
        if !self.services.audio.sample_playing() {
            self.view.clear_sample();
        } else if self.wanted_sample() != self.view.sample {
            self.end_sample();
        } else {
            self.refresh_sample_piece();
        }
    }

    fn end_sample(&mut self) {
        self.view.clear_sample();
        self.services.audio.stop_sample();
    }

    fn refresh_sample_piece(&mut self) {
        let Some((_, sample)) = self.view.sample else {
            self.view.set_sample_piece(None);
            return;
        };
        if matches!(sample, SoundSample::Overall) {
            self.view.set_sample_piece(None);
            return;
        }
        let Some(id) = self.services.audio.playing_piece().map(str::to_owned) else {
            self.view.set_sample_piece(None);
            return;
        };
        let pieces = self.services.audio.pieces();
        let piece = pieces
            .iter()
            .find(|piece| piece.id == id)
            .and_then(|piece| piece_line(piece, pieces));
        self.view.set_sample_piece(piece);
    }

    fn wanted_sample(&self) -> Option<(SoundField, SoundSample)> {
        let in_reach = !self.quit
            && self.screen == Screen::Settings
            && !self.modal_takes_keys()
            && !self.too_small();
        in_reach
            .then(|| {
                self.screens
                    .settings
                    .sample(&self.settings, self.services.audio.status())
            })
            .flatten()
    }
}

fn piece_line(piece: &PieceInfo, pieces: &[PieceInfo]) -> Option<PlayingPiece> {
    let group = PieceGroup::of(piece)?;
    let matching: Vec<&PieceInfo> = pieces
        .iter()
        .filter(|candidate| PieceGroup::of(candidate) == Some(group))
        .collect();
    let index = matching
        .iter()
        .position(|candidate| candidate.id == piece.id)?
        + 1;
    Some(PlayingPiece {
        title: piece.title.clone(),
        group_key: group.label_key(),
        index,
        count: matching.len(),
    })
}
