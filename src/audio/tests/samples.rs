use std::collections::BTreeSet;
use std::time::Duration;

use oxysol_audio::{Assets, Audition, MAX_CLIPS};
use oxysol_tui::audio::SoundSample;
use oxysol_tui::settings::{CelebrationChoice, CelebrationFamilies};

use super::sample::{ROW_COUNT, Row, Turns, clips, listen_plan};
use super::step::load_library;
use super::*;

/// At least as many turns as the largest genre has pieces.
const TURNS: u64 = 16;
const LONGEST_WIN: Duration = Duration::from_secs(5);
const LONGEST_MUSIC: Duration = Duration::from_secs(10);

fn library() -> Arc<Library> {
    Arc::new(load_library(RATE).expect("embedded assets load"))
}

fn every_sample() -> Vec<SoundSample> {
    let mut samples = vec![
        SoundSample::Overall,
        SoundSample::Win(CelebrationFamilies::CLASSIC),
        SoundSample::Music(MusicGenres::ALL),
    ];
    samples.extend(MusicGenre::ALL.map(|genre| SoundSample::Music(only(genre))));
    samples.extend(MusicGenre::ALL.map(SoundSample::Genre));
    samples
}

fn only(genre: MusicGenre) -> MusicGenres {
    let mut genres = MusicGenres::NONE;
    genres.set(genre, true);
    genres
}

/// The families of every win celebration a player can choose, outside and inside seasons.
fn every_win_choice() -> impl Iterator<Item = CelebrationFamilies> {
    let winter = CelebrationFamilies {
        winter_holidays: true,
        ..CelebrationFamilies::NONE
    };
    let both = CelebrationFamilies {
        carnival: true,
        ..winter
    };
    let choices = CelebrationChoice::ALL.map(CelebrationChoice::to_families);
    choices
        .into_iter()
        .chain([
            winter,
            winter.union(CelebrationFamilies::CLASSIC),
            both,
            both.union(CelebrationFamilies::CLASSIC),
        ])
}

fn scenes_of(families: CelebrationFamilies) -> impl Iterator<Item = CelebrationId> {
    CelebrationId::ALL
        .into_iter()
        .filter(move |id| families.contains(id.family()))
}

/// The sounds `sample` can start with over several turns.
fn first_sounds(lib: &Library, sample: SoundSample) -> BTreeSet<&str> {
    (0..TURNS)
        .filter_map(|turn| clips(sample, lib, turn).clips.first().map(|(id, _)| *id))
        .collect()
}

fn all_off() -> AudioOptions {
    let mut options = AudioOptions {
        master: 100,
        genres: MusicGenres::NONE,
        ..AudioOptions::default()
    };
    for channel in [
        &mut options.game_music,
        &mut options.menu_music,
        &mut options.win_music,
        &mut options.effects,
    ] {
        channel.enabled = false;
    }
    options
}

#[test]
fn every_embedded_music_and_win_piece_has_a_title_and_a_length() {
    let lib = library();
    assert!(!lib.pieces().is_empty());
    let (mut music, mut wins) = (0, 0);
    for piece in lib.pieces() {
        assert!(!piece.title.trim().is_empty(), "{} has no title", piece.id);
        assert!(!piece.length.is_zero(), "{} has no length", piece.id);
        if piece.tags.iter().any(|tag| tag == "music") {
            music += 1;
        }
        if piece.tags.iter().any(|tag| tag == "win") {
            wins += 1;
        }
        assert!(
            piece.tags.iter().any(|tag| tag == "music" || tag == "win"),
            "{} is neither a music nor a win piece",
            piece.id
        );
    }
    assert!(music > 0 && wins > 0, "music {music}, win {wins}");
}

#[test]
fn every_sample_is_heard_in_every_style_with_every_row_off_and_keeps_its_limit() {
    let lib = library();
    for style in style_list() {
        for sample in every_sample() {
            let parts = clips(sample, &lib, 0).clips;
            assert!((1..=MAX_CLIPS).contains(&parts.len()), "{sample:?}");
            let longest: Duration = parts.iter().map(|(_, longest)| *longest).sum();
            let mut resolved = [None; MAX_CLIPS];
            for (slot, (id, longest)) in resolved.iter_mut().zip(&parts) {
                *slot = lib.clip(id, *longest);
                assert!(slot.is_some(), "{sample:?} has no sound {id}");
            }
            let mut engine = configured_engine(&lib, &style.id, all_off(), 1);
            engine.apply(Command::Audition(Audition {
                id: 1,
                clips: resolved,
            }));
            let heard = render_engine(&mut engine, SECOND);
            assert!(peak(&heard) > 1e-3, "{sample:?} in {}", style.id);
            let rest = longest.as_secs() as usize + 1;
            render_engine(&mut engine, rest * SECOND);
            assert_eq!(engine.finished_audition(), 1, "{sample:?}");
        }
    }
}

#[test]
fn the_sound_and_its_timbre_are_a_card_and_a_short_win_phrase() {
    let lib = library();
    let chosen = clips(SoundSample::Overall, &lib, 0);
    assert_eq!(chosen.piece, None, "the sound sample names no piece");
    let parts = chosen.clips;
    let [(card, _), (phrase, longest)] = parts[..] else {
        panic!("two sounds expected: {parts:?}");
    };
    assert_eq!(card, "card_place");
    assert!(CelebrationId::from_id(phrase).is_some());
    assert!(longest < LONGEST_WIN);
}

#[test]
fn a_win_sample_is_a_piece_of_the_chosen_celebration_for_at_most_five_seconds() {
    let lib = library();
    for families in every_win_choice() {
        let expected: BTreeSet<&str> = scenes_of(families).map(CelebrationId::id).collect();
        assert_eq!(first_sounds(&lib, SoundSample::Win(families)), expected);
        let chosen = clips(SoundSample::Win(families), &lib, 0);
        let [(id, longest)] = chosen.clips[..] else {
            panic!("one piece expected");
        };
        assert_eq!(chosen.piece, Some(id));
        assert_eq!(longest, LONGEST_WIN);
    }
}

#[test]
fn the_pieces_of_a_win_sample_are_all_different() {
    let lib = library();
    for families in every_win_choice() {
        let scenes = scenes_of(families).count();
        let played: BTreeSet<Option<&str>> = (0..)
            .take(scenes)
            .map(|turn| clips(SoundSample::Win(families), &lib, turn).piece)
            .collect();
        assert_eq!(played.len(), scenes, "{families:?}: {played:?}");
    }
}

#[test]
fn a_music_sample_is_a_piece_of_an_allowed_genre_for_at_most_ten_seconds() {
    let lib = library();
    for genre in MusicGenre::ALL {
        let expected: BTreeSet<&str> = lib.music_with_tag(genre.id()).into_iter().collect();
        assert!(!expected.is_empty());
        for sample in [SoundSample::Music(only(genre)), SoundSample::Genre(genre)] {
            assert_eq!(first_sounds(&lib, sample), expected, "{sample:?}");
            let chosen = clips(sample, &lib, 0);
            let [(id, longest)] = chosen.clips[..] else {
                panic!("one piece expected for {sample:?}");
            };
            assert_eq!(chosen.piece, Some(id));
            assert_eq!(longest, LONGEST_MUSIC);
        }
    }
    let all = first_sounds(&lib, SoundSample::Music(MusicGenres::ALL));
    assert!(all.len() >= MusicGenre::ALL.len());
    let chosen = clips(SoundSample::Music(MusicGenres::ALL), &lib, 0);
    let [(id, longest)] = chosen.clips[..] else {
        panic!("one piece expected");
    };
    assert_eq!(chosen.piece, Some(id));
    assert_eq!(longest, LONGEST_MUSIC);
}

#[test]
fn every_sample_row_has_a_distinct_slot_below_row_count() {
    let rows = std::iter::once(Row::Music)
        .chain(MusicGenre::ALL.map(Row::Genre))
        .chain([Row::FadesOnWin, Row::Win]);
    let mut slots = BTreeSet::new();
    for row in rows {
        let slot = row.slot();
        assert!(slot < ROW_COUNT, "{row:?}: slot {slot} >= {ROW_COUNT}");
        assert!(slots.insert(slot), "{row:?}: duplicate slot {slot}");
    }
    assert_eq!(slots.len(), ROW_COUNT);
}

#[test]
fn each_sample_row_takes_its_own_turn_and_overall_takes_none() {
    let mut turns = Turns::new(0);
    assert_eq!(turns.next(SoundSample::Overall), 0);
    assert_eq!(turns.next(SoundSample::Music(MusicGenres::ALL)), 0);
    assert_eq!(turns.next(SoundSample::Music(MusicGenres::ALL)), 1);
    for genre in MusicGenre::ALL {
        assert_eq!(turns.next(SoundSample::Genre(genre)), 0, "{genre:?}");
        assert_eq!(turns.next(SoundSample::Genre(genre)), 1, "{genre:?}");
    }
    let fade = SoundSample::FadeOnWin {
        genres: MusicGenres::ALL,
        families: CelebrationFamilies::CLASSIC,
    };
    assert_eq!(turns.next(fade), 0);
    assert_eq!(turns.next(fade), 1);
    let win = SoundSample::Win(CelebrationFamilies::CLASSIC);
    assert_eq!(turns.next(win), 0);
    assert_eq!(turns.next(win), 1);
    assert_eq!(turns.next(SoundSample::Overall), 0);
}

#[test]
fn a_fade_on_win_sample_is_a_listen_of_an_allowed_piece_and_a_win_piece() {
    let lib = library();
    let jazz = lib.music_with_tag(MusicGenre::Jazz.id());
    for families in every_win_choice() {
        let mut wins = BTreeSet::new();
        for turn in 0..TURNS {
            let Some(choice) = listen_plan(only(MusicGenre::Jazz), families, &lib, turn) else {
                panic!("a listen expected for {families:?}");
            };
            let plan = choice.plan;
            assert_eq!(choice.piece, plan.music, "a listen names its music piece");
            assert!(jazz.contains(&plan.music));
            wins.insert(plan.win);
            assert_eq!(plan.lead, Duration::from_secs(3));
            assert_eq!(plan.win_for, Duration::from_secs(4));
            assert_eq!(plan.tail, Duration::from_secs(2));
            assert!(lib.sound(plan.music).is_some() && lib.sound(plan.win).is_some());
        }
        let allowed: BTreeSet<&str> = scenes_of(families).map(CelebrationId::id).collect();
        assert_eq!(wins, allowed, "{families:?}");
    }
}

#[test]
fn a_menu_piece_is_in_the_samples_of_its_genre_but_never_under_a_win() {
    const MANIFEST: &str = concat!(
        "version = 1\n",
        "[[sound]]\nid = \"on_the_board\"\nkind = \"music\"\ntitle = \"B\"\n",
        "tags = [\"in-game\", \"holiday\"]\nfile = \"music/calm_001.mid\"\n",
        "[[sound]]\nid = \"in_the_menu\"\nkind = \"music\"\ntitle = \"M\"\n",
        "tags = [\"main-menu\", \"holiday\"]\nfile = \"music/calm_001.mid\"\n",
    );
    let assets = Assets {
        manifest: MANIFEST,
        ..*assets::embedded()
    };
    let lib = Library::load(&assets, RATE).expect("the manifest loads");
    let holiday = only(MusicGenre::Holiday);
    let both = BTreeSet::from(["on_the_board", "in_the_menu"]);
    assert_eq!(first_sounds(&lib, SoundSample::Music(holiday)), both);
    assert_eq!(
        first_sounds(&lib, SoundSample::Genre(MusicGenre::Holiday)),
        both
    );
    for turn in 0..TURNS {
        let choice = listen_plan(holiday, CelebrationFamilies::CLASSIC, &lib, turn);
        assert_eq!(choice.expect("a listen").piece, "on_the_board");
    }
}
