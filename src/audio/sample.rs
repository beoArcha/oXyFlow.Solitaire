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

/// What a sample plays: clips in order, or a listen of the fade on a win.
pub(super) enum Playback<'a> {
    Clips(Vec<(&'a str, Duration)>),
    Listen(ListenPlan<'a>),
}

/// What `sample` plays. `turn` is the number of the sample.
pub(super) fn playback(sample: SoundSample, library: &Library, turn: u64) -> Playback<'_> {
    match sample {
        SoundSample::FadeOnWin {
            genres,
            families,
            fades,
        } => listen_plan(genres, families, fades, library, turn)
            .map_or_else(|| Playback::Clips(Vec::new()), Playback::Listen),
        other => Playback::Clips(clips(other, library, turn)),
    }
}

fn listen_plan(
    genres: MusicGenres,
    families: CelebrationFamilies,
    fades: bool,
    library: &Library,
    turn: u64,
) -> Option<ListenPlan<'_>> {
    Some(ListenPlan {
        music: pick(&music_pieces(genres, library), turn)?,
        win: pick(&win_pieces(families), turn)?,
        fades,
        lead: LISTEN_LEAD,
        win_for: LISTEN_WIN,
        tail: LISTEN_TAIL,
    })
}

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
        SoundSample::FadeOnWin { .. } => Vec::new(),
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
