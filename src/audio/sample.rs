//! The sounds of a [`SoundSample`]. Which of several pieces plays changes from sample to sample, so
//! that a sample asked for twice does not repeat itself where there is a choice.

use std::time::Duration;

use oxysol_audio::{Library, ListenPlan};
use oxysol_tui::audio::{MusicGenre, MusicGenres, SoundSample};
use oxysol_tui::settings::CelebrationFamilies;
use oxysol_tui::{CelebrationId, SoundCue};

use super::cue_sound_id;

/// The opening call of `trumpets_1`, up to the rest before the whole band enters.
const WIN_PHRASE: (CelebrationId, Duration) =
    (CelebrationId::Trumpets1, Duration::from_millis(3_800));
const LONGEST_WIN: Duration = Duration::from_secs(5);
const LONGEST_MUSIC: Duration = Duration::from_secs(10);
/// The music a listen of the fade on a win plays before the win starts.
const LISTEN_LEAD: Duration = Duration::from_secs(3);
/// The part of the win piece a listen plays; the rest is cut.
const LISTEN_WIN: Duration = Duration::from_secs(4);
/// The music a listen plays after the win, before it ends.
const LISTEN_TAIL: Duration = Duration::from_secs(2);
/// No effect is as long as this, so effects are never cut.
const LONGEST_EFFECT: Duration = Duration::from_secs(2);

/// The sounds of a sample and the music or win piece it names.
pub(super) struct Chosen<'a> {
    pub clips: Vec<(&'a str, Duration)>,
    pub piece: Option<&'a str>,
}

/// The listen of a win over music and the music piece it names.
pub(super) struct ListenChoice<'a> {
    pub plan: ListenPlan<'a>,
    pub piece: &'a str,
}

/// The listen of a win over music of `genres` and win pieces of `families`, or `None` when no piece
/// of them exists.
pub(super) fn listen_plan(
    genres: MusicGenres,
    families: CelebrationFamilies,
    library: &Library,
    turn: u64,
) -> Option<ListenChoice<'_>> {
    let music = pick(&music_pieces(genres, library), turn)?;
    let win = pick(&win_pieces(families), turn)?;
    Some(ListenChoice {
        plan: ListenPlan {
            music,
            win,
            lead: LISTEN_LEAD,
            win_for: LISTEN_WIN,
            tail: LISTEN_TAIL,
        },
        piece: music,
    })
}

/// The sounds of `sample` in order, with the longest time each may take. `turn` is the number of the
/// sample.
pub(super) fn clips(sample: SoundSample, library: &Library, turn: u64) -> Chosen<'_> {
    match sample {
        SoundSample::Overall => {
            let (phrase, longest) = WIN_PHRASE;
            Chosen {
                clips: vec![effect(SoundCue::CardPlace), (phrase.id(), longest)],
                piece: None,
            }
        }
        SoundSample::Win(families) => chosen(one_of(&win_pieces(families), LONGEST_WIN, turn)),
        SoundSample::Music(genres) => {
            chosen(one_of(&music_pieces(genres, library), LONGEST_MUSIC, turn))
        }
        SoundSample::FadeOnWin { .. } => Chosen {
            clips: Vec::new(),
            piece: None,
        },
    }
}

fn chosen<'a>(piece: Option<(&'a str, Duration)>) -> Chosen<'a> {
    match piece {
        Some((id, longest)) => Chosen {
            clips: vec![(id, longest)],
            piece: Some(id),
        },
        None => Chosen {
            clips: Vec::new(),
            piece: None,
        },
    }
}

fn pick<'a>(pieces: &[&'a str], turn: u64) -> Option<&'a str> {
    let count = u64::try_from(pieces.len()).unwrap_or(u64::MAX).max(1);
    let index = usize::try_from(turn % count).ok()?;
    pieces.get(index).copied()
}

const fn effect(cue: SoundCue) -> (&'static str, Duration) {
    (cue_sound_id(cue), LONGEST_EFFECT)
}

fn one_of<'a>(pieces: &[&'a str], longest: Duration, turn: u64) -> Option<(&'a str, Duration)> {
    let count = u64::try_from(pieces.len()).unwrap_or(u64::MAX).max(1);
    usize::try_from(turn % count)
        .ok()
        .and_then(|index| pieces.get(index))
        .map(|piece| (*piece, longest))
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
