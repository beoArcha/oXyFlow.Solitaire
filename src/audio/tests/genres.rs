use std::collections::BTreeSet;
use std::sync::Arc;

use oxysol_audio::{Command, Library};
use oxysol_tui::audio::{AudioOptions, MusicGenre, MusicGenres};
use toml::Value;

#[path = "../genre_pieces.rs"]
mod genre_pieces;

use super::{RATE, configured_engine};
use crate::audio::assets;
use genre_pieces::{GENRES, genres_without_piece};

fn sounds(manifest: &str) -> Vec<Value> {
    let table: toml::Table = toml::from_str(manifest).expect("manifest parses");
    table["sound"].as_array().expect("sound array").clone()
}

#[test]
fn the_build_checks_the_genres_of_the_settings() {
    assert_eq!(GENRES, MusicGenre::ALL.map(MusicGenre::id));
}

#[test]
fn every_genre_of_the_embedded_manifest_has_a_piece() {
    let shipped = sounds(assets::embedded().manifest);
    assert!(genres_without_piece(&shipped).is_empty());
}

#[test]
fn a_genre_counts_only_with_an_in_game_music_piece() {
    let partial = sounds(
        r#"
        [[sound]]
        kind = "music"
        tags = ["in-game", "jazz"]
        [[sound]]
        kind = "music"
        tags = ["main-menu", "pop"]
        [[sound]]
        kind = "win"
        tags = ["in-game", "electro"]
        [[sound]]
        kind = "music"
        "#,
    );
    assert_eq!(
        genres_without_piece(&partial),
        ["pop", "electro", "calm", "holiday", "carnival", "valentine"]
    );
    assert_eq!(genres_without_piece(&[]), GENRES);
}

const PLAYLIST_SEEDS: u64 = 64;

fn first_pieces(lib: &Arc<Library>, scene: &str, genres: MusicGenres) -> Vec<String> {
    let mut options = AudioOptions {
        master: 100,
        genres,
        ..AudioOptions::default()
    };
    options.game_music.enabled = true;
    options.menu_music.enabled = true;
    (0..PLAYLIST_SEEDS)
        .map(|seed| {
            let mut engine = configured_engine(lib, "default", options, seed);
            engine.apply(Command::Scene(lib.tag(scene)));
            engine
                .current_music()
                .map(str::to_owned)
                .expect("a piece plays")
        })
        .collect()
}

#[test]
fn the_playlist_plays_a_season_piece_only_while_its_genre_is_on() {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let by_default = first_pieces(&lib, "in-game", MusicGenres::CLASSIC);
    for genre in [
        MusicGenre::Holiday,
        MusicGenre::Carnival,
        MusicGenre::Valentine,
    ] {
        let season = lib.music_with_tag(genre.id());
        assert!(!season.is_empty(), "{genre:?}");
        let is_of_season = |piece: &String| season.contains(&piece.as_str());
        assert!(!by_default.iter().any(is_of_season), "{genre:?}");

        let mut only = MusicGenres::NONE;
        only.set(genre, true);
        let chosen = first_pieces(&lib, "in-game", only);
        assert!(chosen.iter().all(is_of_season), "{genre:?}");
    }
}

fn drawn_in_menu(lib: &Arc<Library>, genres: MusicGenres) -> BTreeSet<String> {
    first_pieces(lib, "main-menu", genres).into_iter().collect()
}

fn piece_set(pieces: &[&str]) -> BTreeSet<String> {
    pieces.iter().map(ToString::to_string).collect()
}

fn assert_menu_genre_switch(genre: MusicGenre, id: &str) {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let mut only = MusicGenres::NONE;
    only.set(genre, true);
    assert_eq!(drawn_in_menu(&lib, only), piece_set(&["menu_001", id]));
    let mut without = MusicGenres::ALL;
    without.set(genre, false);
    assert!(!drawn_in_menu(&lib, without).contains(id));
}

/// The pieces of the main menu that are drawn with the genres of every season.
const CLASSIC_MENU: [&str; 5] = ["menu_001", "menu_004", "menu_005", "menu_006", "menu_007"];

#[test]
fn the_menu_has_its_two_pieces_of_a_season_only_while_the_genre_is_on() {
    let lib = Arc::new(Library::load(assets::embedded(), RATE).expect("embedded assets load"));
    let classic = MusicGenres::CLASSIC;
    assert_eq!(drawn_in_menu(&lib, classic), piece_set(&CLASSIC_MENU));
    for (genre, pieces) in [
        (MusicGenre::Holiday, ["menu_002", "menu_003"]),
        (MusicGenre::Carnival, ["menu_008", "menu_009"]),
    ] {
        let mut with_season = classic;
        with_season.set(genre, true);
        let mut expected = piece_set(&CLASSIC_MENU);
        expected.extend(piece_set(&pieces));
        assert_eq!(drawn_in_menu(&lib, with_season), expected, "{genre:?}");
    }
}

#[test]
fn the_menu_plays_its_electro_piece_only_while_the_genre_is_on() {
    assert_menu_genre_switch(MusicGenre::Electro, "menu_006");
}

#[test]
fn the_menu_plays_its_calm_piece_only_while_the_genre_is_on() {
    assert_menu_genre_switch(MusicGenre::Calm, "menu_007");
}

#[test]
fn the_menu_plays_its_jazz_piece_only_while_the_genre_is_on() {
    assert_menu_genre_switch(MusicGenre::Jazz, "menu_005");
}

#[test]
fn the_menu_plays_its_pop_piece_only_while_the_genre_is_on() {
    assert_menu_genre_switch(MusicGenre::Pop, "menu_004");
}
