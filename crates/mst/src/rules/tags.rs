//! Tag vocabulary and per-kind tag combination checks.

use std::collections::HashSet;

use crate::Sheet;
use crate::headers::SheetKind;
use crate::meta::Pos;
use crate::problems::{Problem, ProblemKind};

const MUSIC_PRIMARY_TAGS: [&str; 2] = ["in-game", "main-menu"];
const MUSIC_GENRE_TAGS: [&str; 5] = ["jazz", "pop", "electro", "calm", "holiday"];
const WIN_PRIMARY_TAGS: [&str; 2] = ["drums", "trumpets"];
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
        || MUSIC_GENRE_TAGS.contains(&tag)
        || WIN_PRIMARY_TAGS.contains(&tag)
        || EFFECT_PRIMARY_TAGS.contains(&tag)
        || EFFECT_FURTHER_TAGS.contains(&tag)
}

fn check_music_tags(tags: &[(&str, Pos)], header_pos: Pos, problems: &mut Vec<Problem>) {
    let mut primaries = Vec::new();
    let mut genres = Vec::new();

    for &(tag, pos) in tags {
        if MUSIC_PRIMARY_TAGS.contains(&tag) {
            primaries.push((tag, pos));
        } else if MUSIC_GENRE_TAGS.contains(&tag) {
            genres.push((tag, pos));
        } else {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::TagNotAllowedForKind {
                    tag: tag.to_owned(),
                    kind: "music",
                },
            ));
        }
    }

    check_primary_count(
        &primaries,
        "music",
        "`in-game`, `main-menu`",
        "`in-game` and `main-menu`",
        header_pos,
        problems,
    );

    let has_in_game = primaries.iter().any(|&(t, _)| t == "in-game");
    let has_main_menu = primaries.iter().any(|&(t, _)| t == "main-menu");
    if has_in_game && genres.is_empty() {
        problems.push(Problem::new(
            header_pos.line,
            header_pos.column,
            ProblemKind::MissingGenreTag,
        ));
    } else if has_in_game && genres.len() > 1 {
        let pos = genres[1].1;
        problems.push(Problem::new(
            pos.line,
            pos.column,
            ProblemKind::ConflictingGenreTags,
        ));
    } else if has_main_menu && !has_in_game {
        for &(tag, pos) in &genres {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::GenreWithoutInGame {
                    tag: tag.to_owned(),
                },
            ));
        }
    }
}

fn check_win_tags(tags: &[(&str, Pos)], header_pos: Pos, problems: &mut Vec<Problem>) {
    let mut primaries = Vec::new();
    for &(tag, pos) in tags {
        if WIN_PRIMARY_TAGS.contains(&tag) {
            primaries.push((tag, pos));
        } else {
            problems.push(Problem::new(
                pos.line,
                pos.column,
                ProblemKind::TagNotAllowedForKind {
                    tag: tag.to_owned(),
                    kind: "win",
                },
            ));
        }
    }
    check_primary_count(
        &primaries,
        "win",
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
                    kind: "effect",
                },
            ));
        }
    }

    check_primary_count(
        &primaries,
        "effect",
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
