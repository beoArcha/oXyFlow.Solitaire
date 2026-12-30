//! Per-kind order, ensemble polyphony, solo and fireworks checks.

use std::collections::{BTreeSet, HashMap};

use oxysol_music::Role;

use super::tags::{TAG_DRUMS, TAG_TRUMPETS, is_season_genre};
use crate::Sheet;
use crate::bars::Section;
use crate::headers::{SheetKind, TimeSignature, is_plain_digits};
use crate::meta::{Pos, SectionMeta};
use crate::problems::{Problem, ProblemKind};

/// Minimum distinct non-firework roles sounding in each bar of a main section.
const MIN_ENSEMBLE_ROLES: usize = 4;

const SEC_INTRO: &str = "intro";
const SEC_CHORUS: &str = "chorus";
const SEC_VERSE: &str = "verse";
const SEC_OUTRO: &str = "outro";
const SEC_MAIN_1: &str = "main_1";
const SEC_MAIN_2: &str = "main_2";

const MUSIC_ORDER: [&str; 7] = [
    SEC_INTRO, SEC_CHORUS, SEC_VERSE, SEC_CHORUS, SEC_VERSE, SEC_CHORUS, SEC_OUTRO,
];
/// The song form of a season piece: the tune (`chorus`), a variation (`verse`), the tune again.
const SONG_ORDER: [&str; 5] = [SEC_INTRO, SEC_CHORUS, SEC_VERSE, SEC_CHORUS, SEC_OUTRO];
const WIN_ORDER: [&str; 4] = [SEC_INTRO, SEC_MAIN_1, SEC_MAIN_2, SEC_OUTRO];

pub(crate) fn check_kind_rules(sheet: &Sheet, problems: &mut Vec<Problem>) {
    let role_of: HashMap<&str, Role> = sheet
        .parts
        .iter()
        .map(|p| (p.name.as_str(), p.role))
        .collect();
    let meta_by_name: HashMap<&str, &SectionMeta> = sheet
        .meta
        .sections
        .iter()
        .map(|m| (m.name.as_str(), m))
        .collect();
    let bar_ticks = sheet.time.and_then(TimeSignature::bar_ticks).unwrap_or(0);

    match sheet.kind {
        SheetKind::Music => check_music_rules(sheet, &role_of, &meta_by_name, bar_ticks, problems),
        SheetKind::Win => check_win_rules(sheet, &role_of, &meta_by_name, bar_ticks, problems),
        SheetKind::Effect => {}
    }
}

fn check_music_rules(
    sheet: &Sheet,
    role_of: &HashMap<&str, Role>,
    meta_by_name: &HashMap<&str, &SectionMeta>,
    bar_ticks: u32,
    problems: &mut Vec<Problem>,
) {
    let is_season = sheet.tags.iter().any(|tag| is_season_genre(tag));
    let order: &[&str] = if is_season && sheet.order.len() <= SONG_ORDER.len() {
        &SONG_ORDER
    } else {
        &MUSIC_ORDER
    };
    check_order(sheet, order, music_slot_matches, problems);

    for section in &sheet.sections {
        if matches_with_optional_suffix(&section.name, SEC_CHORUS)
            || matches_with_optional_suffix(&section.name, SEC_VERSE)
        {
            let name_pos = meta_by_name
                .get(section.name.as_str())
                .map_or(Pos::default(), |m| m.name_pos);
            check_min_parts_in_section(section, name_pos, bar_ticks, role_of, problems);
        }
    }
}

fn check_win_rules(
    sheet: &Sheet,
    role_of: &HashMap<&str, Role>,
    meta_by_name: &HashMap<&str, &SectionMeta>,
    bar_ticks: u32,
    problems: &mut Vec<Problem>,
) {
    check_order(
        sheet,
        &WIN_ORDER,
        |actual, expected| actual == expected,
        problems,
    );

    let solo_role = win_solo_role(&sheet.tags);
    for section in &sheet.sections {
        let Some(&sec_meta) = meta_by_name.get(section.name.as_str()) else {
            continue;
        };
        if section.name == SEC_INTRO || section.name == SEC_OUTRO {
            if let Some(expected_role) = solo_role {
                check_win_solo_section(section, sec_meta, expected_role, role_of, problems);
            }
        } else if section.name == SEC_MAIN_1 || section.name == SEC_MAIN_2 {
            check_min_parts_in_section(section, sec_meta.name_pos, bar_ticks, role_of, problems);
            check_win_fireworks(section, sec_meta.name_pos, role_of, problems);
        }
    }
}

fn win_solo_role(tags: &[String]) -> Option<Role> {
    let has_drums = tags.iter().any(|t| t == TAG_DRUMS);
    let has_trumpets = tags.iter().any(|t| t == TAG_TRUMPETS);
    match (has_drums, has_trumpets) {
        (true, false) => Some(Role::Drums),
        (false, true) => Some(Role::Brass),
        _ => None,
    }
}

fn check_win_solo_section(
    section: &Section,
    sec_meta: &SectionMeta,
    expected_role: Role,
    role_of: &HashMap<&str, Role>,
    problems: &mut Vec<Problem>,
) {
    let mut has_solo_note = false;
    for (part_name, events) in &section.tracks {
        let Some(&role) = role_of.get(part_name.as_str()) else {
            continue;
        };
        if role == expected_role {
            if !events.is_empty() {
                has_solo_note = true;
            }
            continue;
        }
        let pos = sec_meta
            .part_positions
            .get(part_name.as_str())
            .copied()
            .unwrap_or(sec_meta.name_pos);
        problems.push(Problem::new(
            pos.line,
            pos.column,
            ProblemKind::UnexpectedPartInWinSolo {
                section: section.name.clone(),
                part: part_name.clone(),
                expected_role: expected_role.name(),
            },
        ));
    }
    if !has_solo_note {
        problems.push(Problem::new(
            sec_meta.name_pos.line,
            sec_meta.name_pos.column,
            ProblemKind::MissingWinSolo {
                section: section.name.clone(),
                role: expected_role.name(),
            },
        ));
    }
}

fn check_win_fireworks(
    section: &Section,
    name_pos: Pos,
    role_of: &HashMap<&str, Role>,
    problems: &mut Vec<Problem>,
) {
    let has_fireworks = section.tracks.iter().any(|(part_name, events)| {
        role_of.get(part_name.as_str()) == Some(&Role::Fireworks) && !events.is_empty()
    });
    if !has_fireworks {
        problems.push(Problem::new(
            name_pos.line,
            name_pos.column,
            ProblemKind::MissingWinFireworks {
                section: section.name.clone(),
            },
        ));
    }
}

fn check_min_parts_in_section(
    section: &Section,
    name_pos: Pos,
    bar_ticks: u32,
    role_of: &HashMap<&str, Role>,
    problems: &mut Vec<Problem>,
) {
    if bar_ticks == 0 || section.length_ticks == 0 {
        return;
    }
    let bar_count = section.length_ticks / bar_ticks;
    for bar_idx in 0..bar_count {
        let bar_start = bar_idx * bar_ticks;
        let bar_end = bar_start + bar_ticks;
        let count = count_sounding_roles(section, bar_start, bar_end, role_of);
        if count < MIN_ENSEMBLE_ROLES {
            problems.push(Problem::new(
                name_pos.line,
                name_pos.column,
                ProblemKind::TooFewPartsInBar {
                    section: section.name.clone(),
                    bar: (bar_idx + 1) as usize,
                    count,
                    min: MIN_ENSEMBLE_ROLES,
                },
            ));
        }
    }
}

fn count_sounding_roles(
    section: &Section,
    bar_start: u32,
    bar_end: u32,
    role_of: &HashMap<&str, Role>,
) -> usize {
    let mut roles = BTreeSet::new();
    for (part_name, events) in &section.tracks {
        let Some(&role) = role_of.get(part_name.as_str()) else {
            continue;
        };
        if role == Role::Fireworks {
            continue;
        }
        let active = events.iter().any(|ev| {
            ev.duration_ticks > 0
                && ev.start_tick < bar_end
                && ev.start_tick.saturating_add(ev.duration_ticks) > bar_start
        });
        if active {
            roles.insert(role);
        }
    }
    roles.len()
}

fn check_order(
    sheet: &Sheet,
    expected: &[&str],
    matcher: fn(&str, &str) -> bool,
    problems: &mut Vec<Problem>,
) {
    let order_pos = sheet.meta.order_pos.unwrap_or(sheet.meta.tempo_pos);
    let positions = &sheet.meta.order_positions;
    if let Some(pos) = find_order_mismatch(&sheet.order, positions, order_pos, expected, matcher) {
        problems.push(Problem::new(
            pos.line,
            pos.column,
            ProblemKind::InvalidOrderForKind {
                kind: sheet.kind.as_str(),
                expected: expected.join(" "),
            },
        ));
    }
}

fn find_order_mismatch(
    order: &[String],
    positions: &[Pos],
    order_pos: Pos,
    expected: &[&str],
    matcher: fn(&str, &str) -> bool,
) -> Option<Pos> {
    for (idx, exp) in expected.iter().enumerate() {
        match order.get(idx) {
            Some(actual) if matcher(actual, exp) => {}
            Some(_) => return Some(positions.get(idx).copied().unwrap_or(order_pos)),
            None => return Some(order_pos),
        }
    }
    if order.len() > expected.len() {
        return Some(positions.get(expected.len()).copied().unwrap_or(order_pos));
    }
    None
}

fn music_slot_matches(actual: &str, expected: &str) -> bool {
    match expected {
        SEC_CHORUS | SEC_VERSE => matches_with_optional_suffix(actual, expected),
        _ => actual == expected,
    }
}

fn matches_with_optional_suffix(actual: &str, base: &str) -> bool {
    actual == base
        || actual
            .strip_prefix(base)
            .and_then(|rest| rest.strip_prefix('_'))
            .is_some_and(is_plain_digits)
}
