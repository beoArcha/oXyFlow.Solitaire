use oxysol_tui::audio::MusicGenre;
use toml::Value;

#[path = "../genre_pieces.rs"]
mod genre_pieces;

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
    assert_eq!(genres_without_piece(&partial), ["pop", "electro", "calm"]);
    assert_eq!(genres_without_piece(&[]), GENRES);
}
