//! Tag vocabulary and per-kind tag combination checks.

use std::collections::HashSet;

use crate::Sheet;
use crate::headers::SheetKind;
use crate::meta::Pos;
use crate::problems::{Problem, ProblemKind};

/// A piece for the game needs a genre; one for the main menu may have one.
const IN_GAME_TAG: &str = "in-game";
pub(super) const TAG_DRUMS: &str = "drums";
pub(super) const TAG_TRUMPETS: &str = "trumpets";
const ORDINARY_GENRES: [&str; 4] = ["jazz", "pop", "electro", "calm"];
/// Music genres that belong to a season.
const SEASON_GENRES: [&str; 3] = ["holiday", "carnival", "valentine"];
/// Win piece tags that belong to a season, beside [`SEASON_GENRES`].
const SEASON_WIN_TAGS: [&str; 3] = ["winter", "confetti", "sweetheart"];
const MUSIC_PRIMARY_TAGS: [&str; 2] = [IN_GAME_TAG, "main-menu"];
const WIN_PRIMARY_TAGS: [&str; 2] = [TAG_DRUMS, TAG_TRUMPETS];
const EFFECT_PRIMARY_TAGS: [&str; 2] = ["board", "interface"];
const EFFECT_FURTHER_TAGS: [&str; 2] = ["move", "notice"];

pub(crate) fn check_tags(sheet: &Sheet, problems: &mut Vec<Problem>) {
    let mut seen = HashSet::new();
    let mut unique_tags = Vec::with_capacity(sheet.tags.len());

    for (idx, tag) in sheet.tags.iter().enumerate() {
        let pos = sheet
            .meta
            .tag_positions
            .get(idx)
            .copied()
            .unwrap_or(sheet.meta.tags_pos);
        if !seen.insert(tag.as_str()) {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::DuplicateTag { tag: tag.clone() },
            ));
            continue;
        }
        if !is_known_tag(tag) {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::UnknownTag { tag: tag.clone() },
            ));
            continue;
        }
        unique_tags.push((tag.as_str(), pos));
    }

    match sheet.kind {
        SheetKind::Music => check_music_tags(&unique_tags, sheet.meta.tags_pos, problems),
        SheetKind::Win => check_win_tags(&unique_tags, sheet.meta.tags_pos, problems),
        SheetKind::Effect => check_effect_tags(&unique_tags, sheet.meta.tags_pos, problems),
    }
}

fn is_known_tag(tag: &str) -> bool {
    MUSIC_PRIMARY_TAGS.contains(&tag)
        || is_genre_tag(tag)
        || WIN_PRIMARY_TAGS.contains(&tag)
        || SEASON_WIN_TAGS.contains(&tag)
        || EFFECT_PRIMARY_TAGS.contains(&tag)
        || EFFECT_FURTHER_TAGS.contains(&tag)
}

pub(super) fn is_season_genre(tag: &str) -> bool {
    SEASON_GENRES.contains(&tag)
}

fn is_genre_tag(tag: &str) -> bool {
    ORDINARY_GENRES.contains(&tag) || is_season_genre(tag)
}

#[cfg(test)]
pub(crate) fn genre_tags() -> impl Iterator<Item = &'static str> {
    ORDINARY_GENRES.into_iter().chain(SEASON_GENRES)
}

fn check_music_tags(tags: &[(&str, Pos)], header_pos: Pos, problems: &mut Vec<Problem>) {
    let mut primaries = Vec::new();
    let mut genres = Vec::new();

    for &(tag, pos) in tags {
        if MUSIC_PRIMARY_TAGS.contains(&tag) {
            primaries.push((tag, pos));
        } else if is_genre_tag(tag) {
            genres.push((tag, pos));
        } else {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::TagNotAllowedForKind {
                    tag: tag.to_owned(),
                    kind: SheetKind::Music.as_str(),
                },
            ));
        }
    }

    check_primary_count(
        &primaries,
        SheetKind::Music.as_str(),
        "`in-game`, `main-menu`",
        "`in-game` and `main-menu`",
        header_pos,
        problems,
    );

    let is_in_game = primaries.iter().any(|&(tag, _)| tag == IN_GAME_TAG);
    if is_in_game && genres.is_empty() {
        problems.push(Problem::new(
            header_pos.line,
            header_pos.column,
            ProblemKind::MissingGenreTag,
        ));
    } else if let Some(&(_, pos)) = genres.get(1) {
        problems.push(Problem::new(
            pos.line,
            pos.column,
            ProblemKind::ConflictingGenreTags,
        ));
    }
}

fn check_win_tags(tags: &[(&str, Pos)], header_pos: Pos, problems: &mut Vec<Problem>) {
    let mut primaries = Vec::new();
    for &(tag, pos) in tags {
        if WIN_PRIMARY_TAGS.contains(&tag) {
            primaries.push((tag, pos));
        } else if !SEASON_WIN_TAGS.contains(&tag) {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::TagNotAllowedForKind {
                    tag: tag.to_owned(),
                    kind: SheetKind::Win.as_str(),
                },
            ));
        }
    }
    check_primary_count(
        &primaries,
        SheetKind::Win.as_str(),
        "`drums`, `trumpets`",
        "`drums` and `trumpets`",
        header_pos,
        problems,
    );
}

fn check_effect_tags(tags: &[(&str, Pos)], header_pos: Pos, problems: &mut Vec<Problem>) {
    let mut primaries = Vec::new();
    let mut further = Vec::new();

    for &(tag, pos) in tags {
        if EFFECT_PRIMARY_TAGS.contains(&tag) {
            primaries.push((tag, pos));
        } else if EFFECT_FURTHER_TAGS.contains(&tag) {
            further.push((tag, pos));
        } else {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::TagNotAllowedForKind {
                    tag: tag.to_owned(),
                    kind: SheetKind::Effect.as_str(),
                },
            ));
        }
    }

    check_primary_count(
        &primaries,
        SheetKind::Effect.as_str(),
        "`board`, `interface`",
        "`board` and `interface`",
        header_pos,
        problems,
    );

    if further.len() > 1 {
        let pos = further[1].1;
        problems.push(Problem::new(
            pos.line,
            pos.column,
            ProblemKind::ConflictingEffectTags,
        ));
    }
}

fn check_primary_count(
    primaries: &[(&str, Pos)],
    kind: &'static str,
    expected: &'static str,
    group: &'static str,
    header_pos: Pos,
    problems: &mut Vec<Problem>,
) {
    if primaries.is_empty() {
        problems.push(Problem::new(
            header_pos.line,
            header_pos.column,
            ProblemKind::MissingPrimaryTag { kind, expected },
        ));
    } else if primaries.len() > 1 {
        let pos = primaries[1].1;
        problems.push(Problem::new(
            pos.line,
            pos.column,
            ProblemKind::ConflictingPrimaryTags { kind, group },
        ));
    }
}
