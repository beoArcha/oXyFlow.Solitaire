//! The sounds of a [`SoundSample`]. Which of several pieces plays changes from sample to sample, so
//! that a sample asked for twice does not repeat itself where there is a choice.

use std::time::Duration;

use oxysol_audio::{Library, ListenPlan};
use oxysol_tui::audio::{MusicGenre, MusicGenres, SoundSample};
use oxysol_tui::settings::CelebrationFamilies;
use oxysol_tui::{CelebrationId, SoundCue};

use super::cue_sound_id;

const IN_GAME_TAG: &str = "in-game";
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

/// One Sound row that cycles through its own pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Music,
    Genre(MusicGenre),
    FadesOnWin,
    Win,
}

impl Row {
    const fn slot(self) -> usize {
        match self {
            Self::Music => 0,
            Self::Genre(MusicGenre::Jazz) => 1,
            Self::Genre(MusicGenre::Pop) => 2,
            Self::Genre(MusicGenre::Electro) => 3,
            Self::Genre(MusicGenre::Calm) => 4,
            Self::Genre(MusicGenre::Holiday) => 5,
            Self::FadesOnWin => 6,
            Self::Win => 7,
        }
    }
}

const ROW_COUNT: usize = 8;

/// Per-row sample turns: a new sample of a row takes its next turn, while `Overall` takes none.
#[derive(Debug, Clone)]
pub(super) struct Turns {
    counters: [u64; ROW_COUNT],
}

impl Turns {
    pub(super) const fn new(first: u64) -> Self {
        Self {
            counters: [first; ROW_COUNT],
        }
    }

    pub(super) fn next(&mut self, sample: SoundSample) -> u64 {
        let Some(row) = row_of(sample) else {
            return 0;
        };
        let counter = &mut self.counters[row.slot()];
        let turn = *counter;
        *counter = turn.wrapping_add(1);
        turn
    }
}

const fn row_of(sample: SoundSample) -> Option<Row> {
    match sample {
        SoundSample::Overall => None,
        SoundSample::Music(_) => Some(Row::Music),
        SoundSample::Genre(genre) => Some(Row::Genre(genre)),
        SoundSample::FadeOnWin { .. } => Some(Row::FadesOnWin),
        SoundSample::Win(_) => Some(Row::Win),
    }
}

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
    let music = pick(&board_pieces(genres, library), turn)?;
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
        SoundSample::Genre(genre) => chosen(one_of(
            &library.music_with_tag(genre.id()),
            LONGEST_MUSIC,
            turn,
        )),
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

/// The win piece of a celebration. The two winter scenes borrow a fanfare until their own pieces are
/// written.
pub(crate) const fn win_sound_id(id: CelebrationId) -> &'static str {
    match id {
        CelebrationId::FireworksEve => CelebrationId::Trumpets1.id(),
        CelebrationId::EveOfYule => CelebrationId::Trumpets2.id(),
        CelebrationId::DrumRoll1
        | CelebrationId::DrumRoll2
        | CelebrationId::Trumpets1
        | CelebrationId::Trumpets2 => id.id(),
    }
}

/// No family switched on means those of every season, as after a win.
fn win_pieces(families: CelebrationFamilies) -> Vec<&'static str> {
    let allowed = if families.is_empty() {
        CelebrationFamilies::CLASSIC
    } else {
        families
    };
    CelebrationId::ALL
        .into_iter()
        .filter(|id| allowed.contains(id.family()))
        .map(win_sound_id)
        .collect()
}

fn music_pieces(genres: MusicGenres, library: &Library) -> Vec<&str> {
    MusicGenre::ALL
        .into_iter()
        .filter(|genre| genres.contains(*genre))
        .flat_map(|genre| library.music_with_tag(genre.id()))
        .collect()
}

/// A win happens only on the board, so no piece of the main menu can play under it.
fn board_pieces(genres: MusicGenres, library: &Library) -> Vec<&str> {
    let on_the_board = library.music_with_tag(IN_GAME_TAG);
    music_pieces(genres, library)
        .into_iter()
        .filter(|piece| on_the_board.contains(piece))
        .collect()
}
