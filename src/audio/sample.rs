//! The sounds of a [`SoundSample`]. Which of several pieces plays changes from sample to sample, so
//! that a sample asked for twice does not repeat itself where there is a choice.

use std::time::Duration;

use oxysol_audio::Library;
use oxysol_tui::audio::{MusicGenre, MusicGenres, SoundSample};
use oxysol_tui::settings::CelebrationFamilies;
use oxysol_tui::{CelebrationId, SoundCue};

use super::cue_sound_id;

/// The opening call of `trumpets_1`, up to the rest before the whole band enters.
const WIN_PHRASE: (CelebrationId, Duration) =
    (CelebrationId::Trumpets1, Duration::from_millis(3_800));
const LONGEST_WIN: Duration = Duration::from_secs(5);
const LONGEST_MUSIC: Duration = Duration::from_secs(10);
/// No effect is as long as this, so effects are never cut.
const LONGEST_EFFECT: Duration = Duration::from_secs(2);

/// The sounds of `sample` in order, with the longest time each may take. `turn` is the number of the
/// sample.
pub(super) fn clips(sample: SoundSample, library: &Library, turn: u64) -> Vec<(&str, Duration)> {
    match sample {
        SoundSample::Overall => {
            let (phrase, longest) = WIN_PHRASE;
            vec![effect(SoundCue::CardPlace), (phrase.id(), longest)]
        }
        SoundSample::Game => vec![effect(SoundCue::CardPlace)],
        SoundSample::Menu => vec![effect(SoundCue::MenuSelect)],
        SoundSample::Win(families) => one_of(&win_pieces(families), LONGEST_WIN, turn),
        SoundSample::Music(genres) => one_of(&music_pieces(genres, library), LONGEST_MUSIC, turn),
    }
}

const fn effect(cue: SoundCue) -> (&'static str, Duration) {
    (cue_sound_id(cue), LONGEST_EFFECT)
}

fn one_of<'a>(pieces: &[&'a str], longest: Duration, turn: u64) -> Vec<(&'a str, Duration)> {
    let count = u64::try_from(pieces.len()).unwrap_or(u64::MAX).max(1);
    usize::try_from(turn % count)
        .ok()
        .and_then(|index| pieces.get(index))
        .map(|piece| (*piece, longest))
        .into_iter()
        .collect()
}

/// No family switched on means any of them, as after a win.
fn win_pieces(families: CelebrationFamilies) -> Vec<&'static str> {
    CelebrationId::ALL
        .into_iter()
        .filter(|id| families.is_empty() || families.contains(id.family()))
        .map(CelebrationId::id)
        .collect()
}

fn music_pieces(genres: MusicGenres, library: &Library) -> Vec<&str> {
    MusicGenre::ALL
        .into_iter()
        .filter(|genre| genres.contains(*genre))
        .flat_map(|genre| library.music_with_tag(genre.id()))
        .collect()
}
