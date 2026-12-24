//! The draw of the main menu: a piece without a genre is always in it, a piece with one only while
//! the genre is on.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::*;
use crate::settings::Settings;
use crate::test_support::{RATE, TestBundle, load_with_manifest, note_midi, settings_with};
use crate::{FileAsset, Tag};

const WELCOME: &str = "menu_welcome";
const CAROL: &str = "menu_carol";
const JAZZ: &str = "menu_jazz";
const GAME: &str = "game_jazz";
const MANIFEST: &str = concat!(
    "version = 1\n",
    "[[sound]]\nid = \"game_jazz\"\nkind = \"music\"\ntitle = \"G\"\n",
    "tags = [\"in-game\", \"jazz\"]\nfile = \"music/short.mid\"\n",
    "[[sound]]\nid = \"menu_welcome\"\nkind = \"music\"\ntitle = \"W\"\n",
    "tags = [\"main-menu\"]\nfile = \"music/short.mid\"\n",
    "[[sound]]\nid = \"menu_carol\"\nkind = \"music\"\ntitle = \"C\"\n",
    "tags = [\"main-menu\", \"holiday\"]\nfile = \"music/short.mid\"\n",
    "[[sound]]\nid = \"menu_jazz\"\nkind = \"music\"\ntitle = \"J\"\n",
    "tags = [\"main-menu\", \"jazz\"]\nfile = \"music/short.mid\"\n",
    "[[sound]]\nid = \"win\"\nkind = \"win\"\ntitle = \"T\"\n",
    "tags = [\"trumpets\"]\nfile = \"music/short.mid\"\n",
);
const SEEDS: u64 = 16;
const DRAWS: usize = 12;
/// Longer than one short piece with its release, shorter than two.
const ONE_PIECE: usize = RATE as usize / 5;
/// The frames of the lead, the win and the tail of a listen.
const LISTEN_PART: u32 = 1_024;
const AUDIBLE: f32 = 0.001;

fn library() -> Arc<Library> {
    let bundle = TestBundle::new();
    let short = note_midi(55, 120);
    let files = [FileAsset {
        path: "music/short.mid",
        bytes: &short,
    }];
    let library = load_with_manifest(MANIFEST, &bundle.styles(), &files, RATE);
    Arc::new(library.expect("the manifest loads"))
}

fn genres(jazz: bool, holiday: bool) -> Settings {
    settings_with(
        "default",
        100,
        true,
        &[("jazz", jazz, 100), ("holiday", holiday, 100)],
    )
}

fn in_menu(library: &Arc<Library>, settings: &Settings, seed: u64) -> Engine {
    let mut engine = Engine::new(Arc::clone(library), seed);
    engine.apply(Command::Configure(library.mix(settings)));
    engine.apply(Command::Scene(menu(library)));
    engine
}

fn menu(library: &Library) -> Option<Tag> {
    library.tag("main-menu")
}

fn playing(engine: &Engine) -> String {
    engine.current_music().expect("a piece plays").to_owned()
}

/// The pieces that play one after another while the menu stays open, a piece that starts again after
/// its end included. The position in the music goes back only when a piece starts.
fn played(engine: &mut Engine) -> Vec<String> {
    let mut pieces = vec![playing(engine)];
    let mut last_position = engine.music.position();
    let mut block = [0.0; INTERNAL_BLOCK];
    for _ in 0..DRAWS * ONE_PIECE / INTERNAL_BLOCK {
        engine.fill(&mut block);
        let position = engine.music.position();
        if position.is_some() && position < last_position {
            pieces.push(playing(engine));
        }
        last_position = position.or(last_position);
    }
    pieces
}

fn assert_no_repeat(pieces: &[String]) {
    assert!(pieces.len() > 2, "{pieces:?}");
    for pair in pieces.windows(2) {
        assert_ne!(pair[0], pair[1], "immediate repeat in {pieces:?}");
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |loudest, s| loudest.max(s.abs()))
}

fn assert_only(engine: &mut Engine, piece: &str) {
    let pieces = played(engine);
    assert!(pieces.len() > 1, "{pieces:?}");
    assert!(pieces.iter().all(|played| played == piece), "{pieces:?}");
}

fn drawn(library: &Arc<Library>, settings: &Settings) -> BTreeSet<String> {
    (0..SEEDS)
        .flat_map(|seed| played(&mut in_menu(library, settings, seed)))
        .collect()
}

fn set(pieces: &[&str]) -> BTreeSet<String> {
    pieces.iter().map(|&piece| piece.to_owned()).collect()
}

#[test]
fn the_menu_draws_the_piece_without_a_genre_and_those_of_the_genres_that_are_on() {
    let library = library();
    for (jazz, holiday, expected) in [
        (true, true, set(&[WELCOME, JAZZ, CAROL])),
        (false, true, set(&[WELCOME, CAROL])),
        (true, false, set(&[WELCOME, JAZZ])),
        (false, false, set(&[WELCOME])),
    ] {
        assert_eq!(
            drawn(&library, &genres(jazz, holiday)),
            expected,
            "jazz {jazz}, holiday {holiday}"
        );
    }
}

#[test]
fn another_piece_plays_at_the_end_and_when_the_menu_opens_again() {
    let library = library();
    let settings = genres(false, true);
    for seed in 0..SEEDS {
        let mut engine = in_menu(&library, &settings, seed);
        assert_no_repeat(&played(&mut engine));
        let before = playing(&engine);
        engine.apply(Command::Scene(library.tag("in-game")));
        engine.apply(Command::Scene(menu(&library)));
        assert_ne!(playing(&engine), before, "seed {seed}");
    }
}

#[test]
fn a_genre_switched_off_ends_its_piece_in_the_menu_and_keeps_another_one() {
    let library = library();
    let on = genres(false, true);
    let off = library.mix(&genres(false, false));
    let mut ended = 0;
    for seed in 0..SEEDS {
        let mut engine = in_menu(&library, &on, seed);
        ended += usize::from(playing(&engine) == CAROL);
        engine.apply(Command::Configure(off));
        assert_eq!(playing(&engine), WELCOME, "seed {seed}");
        assert_only(&mut engine, WELCOME);
    }
    assert!((1..SEEDS as usize).contains(&ended));
}

#[test]
fn a_menu_piece_never_plays_in_the_game() {
    let library = library();
    for seed in 0..SEEDS {
        let mut engine = in_menu(&library, &genres(true, true), seed);
        engine.apply(Command::Scene(library.tag("in-game")));
        assert_only(&mut engine, GAME);
    }
}

#[test]
fn the_only_piece_of_the_menu_starts_again_after_its_end_and_is_heard() {
    let library = library();
    let mut engine = in_menu(&library, &genres(false, false), 1);
    let mut first = [0.0; ONE_PIECE];
    engine.fill(&mut first);
    let mut second = [0.0; ONE_PIECE];
    engine.fill(&mut second);
    assert!(peak(&first) > AUDIBLE);
    assert!(peak(&second) > AUDIBLE);
    assert_only(&mut engine, WELCOME);
}

/// What holds the menu piece back while its genre is switched off.
#[derive(Debug, Clone, Copy)]
enum Interruption {
    Win,
    Listen,
    Board,
}

impl Interruption {
    fn start(self, engine: &mut Engine, library: &Library) {
        let win = library.sound("win").expect("a win");
        engine.apply(match self {
            Self::Win => Command::Play(win),
            Self::Listen => Command::Listen(Listen {
                id: 1,
                music: library.sound(GAME).expect("a piece of the game"),
                win,
                lead: LISTEN_PART,
                win_frames: LISTEN_PART,
                tail: LISTEN_PART,
            }),
            Self::Board => Command::Scene(library.tag("in-game")),
        });
        engine.fill(&mut [0.0; INTERNAL_BLOCK]);
    }

    fn end(self, engine: &mut Engine, library: &Library) {
        match self {
            Self::Win => {}
            Self::Listen => {
                engine.fill(&mut [0.0; 4 * LISTEN_PART as usize]);
                assert!(!engine.listen_active());
            }
            Self::Board => engine.apply(Command::Scene(menu(library))),
        }
    }
}

#[test]
fn a_piece_whose_genre_goes_off_behind_a_win_a_listen_or_the_board_does_not_come_back() {
    let library = library();
    let on = genres(true, true);
    let off = library.mix(&genres(true, false));
    for interruption in [Interruption::Win, Interruption::Listen, Interruption::Board] {
        let mut interrupted = 0;
        for seed in 0..SEEDS {
            let mut engine = in_menu(&library, &on, seed);
            if playing(&engine) != CAROL {
                continue;
            }
            interrupted += 1;
            interruption.start(&mut engine, &library);
            engine.apply(Command::Configure(off));
            interruption.end(&mut engine, &library);
            let pieces = played(&mut engine);
            assert_no_repeat(&pieces);
            assert!(
                pieces.iter().all(|piece| piece == WELCOME || piece == JAZZ),
                "{interruption:?}, seed {seed}: {pieces:?}"
            );
        }
        assert!(interrupted > 0, "{interruption:?}");
    }
}
