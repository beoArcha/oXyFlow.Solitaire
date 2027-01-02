//! The music genres and the check that each has an in-game piece. `build.rs` includes this file with
//! `#[path]`, so it uses nothing from this crate.

use toml::Value;

const KIND_MUSIC: &str = "music";
const TAG_IN_GAME: &str = "in-game";

/// The ids of `MusicGenre::ALL`, repeated because the build script cannot link `oxysol-tui`; a test
/// keeps the two equal.
pub const GENRES: [&str; 7] = [
    "jazz",
    "pop",
    "electro",
    "calm",
    "holiday",
    "carnival",
    "valentine",
];

/// The genres that no in-game music piece among the manifest's `sounds` has as a tag.
pub fn genres_without_piece(sounds: &[Value]) -> Vec<&'static str> {
    GENRES
        .into_iter()
        .filter(|genre| !sounds.iter().any(|sound| is_piece_of(sound, genre)))
        .collect()
}

fn is_piece_of(sound: &Value, genre: &str) -> bool {
    let has_tag = |tag: &str| {
        sound
            .get("tags")
            .and_then(Value::as_array)
            .is_some_and(|tags| tags.iter().any(|value| value.as_str() == Some(tag)))
    };
    sound.get("kind").and_then(Value::as_str) == Some(KIND_MUSIC)
        && has_tag(TAG_IN_GAME)
        && has_tag(genre)
}
