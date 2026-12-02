//! Sound style parsing into a display name and an [`oxysol_music::Kit`].

use std::collections::BTreeMap;

use oxysol_music::{Hit, Kit, KitError, Role, Timbre};
use serde::Deserialize;
use thiserror::Error;

/// Failure to parse or validate a `style.toml`.
#[derive(Debug, Error)]
pub enum StyleError {
    #[error("style.toml is not valid TOML for the style schema")]
    Parse(#[from] toml::de::Error),
    #[error("unknown or unpitched role `{0}` in [role]")]
    UnknownRole(String),
    #[error("unknown hit `{0}` in [hit]")]
    UnknownHit(String),
    #[error(transparent)]
    Kit(#[from] KitError),
}

/// A parsed `style.toml` with its optional display name and complete timbre kit.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub name: Option<String>,
    pub kit: Kit,
}

#[derive(Deserialize)]
struct RawName {
    name: Option<String>,
}

/// Reads the display `name` from a `style.toml` without requiring complete timbre definitions.
pub fn parse_name(text: &str) -> Option<String> {
    let raw: RawName = toml::from_str(text).ok()?;
    raw.name.filter(|name| !name.trim().is_empty())
}

#[derive(Deserialize)]
struct RawStyle {
    name: Option<String>,
    #[serde(default)]
    role: BTreeMap<String, Timbre>,
    #[serde(default)]
    hit: BTreeMap<String, Timbre>,
}

impl Style {
    pub fn parse(text: &str) -> Result<Self, StyleError> {
        let raw: RawStyle = toml::from_str(text)?;
        let kit = convert_kit(raw.role, raw.hit)?;
        let name = raw.name.filter(|value| !value.trim().is_empty());
        Ok(Self { name, kit })
    }
}

fn convert_kit(
    raw_roles: BTreeMap<String, Timbre>,
    raw_hits: BTreeMap<String, Timbre>,
) -> Result<Kit, StyleError> {
    let mut roles = BTreeMap::new();
    for (key, timbre) in raw_roles {
        let role = Role::from_name(&key)
            .filter(|role| role.is_pitched())
            .ok_or(StyleError::UnknownRole(key))?;
        roles.insert(role, timbre);
    }
    let mut hits = BTreeMap::new();
    for (key, timbre) in raw_hits {
        let hit = Hit::from_name(&key).ok_or(StyleError::UnknownHit(key))?;
        hits.insert(hit, timbre);
    }
    Ok(Kit::new(roles, hits)?)
}

#[cfg(test)]
mod tests;
