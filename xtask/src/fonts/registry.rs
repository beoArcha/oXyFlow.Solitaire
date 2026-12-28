//! The glyph registry `assets/cards/codepoints.toml`: keys, code points, reserved ranges and the block
//! of each season.

use std::collections::BTreeMap;
use std::fs;
use std::ops::RangeInclusive;
use std::path::Path;

use super::{FontsError, PAIR_HALVES, SEASONS_GROUP};

#[cfg(test)]
mod tests;

const CARD_CODES: RangeInclusive<u32> = 0xE6BC..=0xE6FF;
const SEASON_CODES: RangeInclusive<u32> = 0xE400..=0xE5EF;
const RANGES: &str = "U+E6BC–U+E6FF or U+E400–U+E5EF";
const GROUPS: [&str; 3] = ["fronts", "backs", SEASONS_GROUP];

/// Registry keys (`<fronts|backs|seasons>/<style>/<name>`) and their code points.
pub type Glyphs = BTreeMap<String, u32>;

/// The code points of each season, by its id.
type Blocks = BTreeMap<String, RangeInclusive<u32>>;

pub fn read_registry(path: &Path) -> Result<Glyphs, FontsError> {
    let text = fs::read_to_string(path).map_err(|source| FontsError::Io {
        path: path.to_owned(),
        source,
    })?;
    parse_registry(path, &text)
}

pub fn parse_registry(path: &Path, text: &str) -> Result<Glyphs, FontsError> {
    parse(text).map_err(|reason| FontsError::Registry {
        path: path.to_owned(),
        reason,
    })
}

fn parse(text: &str) -> Result<Glyphs, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|error| format!("not valid TOML: {error}"))?;
    let blocks = season_blocks(table.get("season"))?;
    let glyphs = unique_glyphs(table.get("glyphs"), &blocks)?;
    check_pairs(&glyphs)?;
    check_reserved(table.get("reserved"))?;
    Ok(glyphs)
}

fn unique_glyphs(entries: Option<&toml::Value>, blocks: &Blocks) -> Result<Glyphs, String> {
    let entries = entries
        .and_then(toml::Value::as_table)
        .ok_or_else(|| "there is no [glyphs] table".to_owned())?;
    let mut glyphs = Glyphs::new();
    let mut owners: BTreeMap<u32, &str> = BTreeMap::new();
    for (key, value) in entries {
        let code = checked_code(key, value, blocks)?;
        if let Some(other) = owners.insert(code, key) {
            return Err(format!(
                "`{key}` and `{other}` both use U+{code:04X}; a code point is used once"
            ));
        }
        glyphs.insert(key.clone(), code);
    }
    Ok(glyphs)
}

fn checked_code(key: &str, value: &toml::Value, blocks: &Blocks) -> Result<u32, String> {
    let (group, style) = split_key(key).ok_or_else(|| {
        format!("`{key}` is not `<fronts|backs|seasons>/<style>/<name>` in lowercase ASCII")
    })?;
    let code = value
        .as_str()
        .and_then(parse_code)
        .ok_or_else(|| format!("`{key}` needs a hexadecimal code point within {RANGES}"))?;
    let of_a_season = group == SEASONS_GROUP || SEASON_CODES.contains(&code);
    let in_its_block = blocks.get(style).is_some_and(|block| block.contains(&code));
    if of_a_season && !in_its_block {
        return Err(format!(
            "`{key}` has U+{code:04X}, which is not in the block of a [[season]] `{style}`"
        ));
    }
    Ok(code)
}

/// A picture of a season is one drawing over two cells, so both halves exist and stand side by side.
fn check_pairs(glyphs: &Glyphs) -> Result<(), String> {
    let [left, right] = PAIR_HALVES;
    for (key, code) in glyphs {
        if !key.starts_with(SEASONS_GROUP) {
            continue;
        }
        let complete = if let Some(name) = key.strip_suffix(left) {
            glyphs.get(&format!("{name}{right}")) == Some(&(code + 1))
        } else if let Some(name) = key.strip_suffix(right) {
            glyphs.contains_key(&format!("{name}{left}"))
        } else {
            false
        };
        if !complete {
            return Err(format!(
                "`{key}` needs both halves, `<name>{left}` and `<name>{right}`, at two code points in a row"
            ));
        }
    }
    Ok(())
}

fn season_blocks(seasons: Option<&toml::Value>) -> Result<Blocks, String> {
    let mut blocks = Blocks::new();
    for season in tables(seasons, "season")? {
        let id = season
            .get("id")
            .and_then(toml::Value::as_str)
            .filter(|id| valid_name(id));
        let range = code_range(season)
            .filter(|(first, last)| SEASON_CODES.contains(first) && SEASON_CODES.contains(last));
        let (Some(id), Some((first, last))) = (id, range) else {
            return Err(
                "a [[season]] needs an `id` in lowercase ASCII, and `first` and `last` within U+E400–U+E5EF"
                    .to_owned(),
            );
        };
        let taken = blocks.iter().find(|(other, block)| {
            *other == id || (first <= *block.end() && *block.start() <= last)
        });
        if let Some((other, _)) = taken {
            return Err(format!(
                "the [[season]] `{id}` overlaps the [[season]] `{other}`"
            ));
        }
        blocks.insert(id.to_owned(), first..=last);
    }
    Ok(blocks)
}

fn check_reserved(reserved: Option<&toml::Value>) -> Result<(), String> {
    if tables(reserved, "reserved")?
        .into_iter()
        .all(|range| code_range(range).is_some())
    {
        Ok(())
    } else {
        Err(format!(
            "a [[reserved]] range needs `first` and `last` code points within {RANGES}, first ≤ last"
        ))
    }
}

fn tables<'a>(value: Option<&'a toml::Value>, name: &str) -> Result<Vec<&'a toml::Table>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|items| items.iter().map(toml::Value::as_table).collect())
        .ok_or_else(|| format!("[[{name}]] must be an array of tables"))
}

fn code_range(table: &toml::Table) -> Option<(u32, u32)> {
    let code = |name: &str| {
        table
            .get(name)
            .and_then(toml::Value::as_str)
            .and_then(parse_code)
    };
    let (first, last) = (code("first")?, code("last")?);
    let one_range = SEASON_CODES.contains(&first) == SEASON_CODES.contains(&last);
    (first <= last && one_range).then_some((first, last))
}

fn parse_code(text: &str) -> Option<u32> {
    let code = u32::from_str_radix(text, 16).ok()?;
    (CARD_CODES.contains(&code) || SEASON_CODES.contains(&code)).then_some(code)
}

/// The group and the style of a well-formed key.
fn split_key(key: &str) -> Option<(&str, &str)> {
    let parts: Vec<&str> = key.split('/').collect();
    match parts.as_slice() {
        [group, style, name] if GROUPS.contains(group) && valid_name(style) && valid_name(name) => {
            Some((group, style))
        }
        _ => None,
    }
}

pub(super) fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
