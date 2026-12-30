//! Per-key tolerant reading of the stored settings JSON. A value this build cannot
//! read counts as missing for its own key only; the paths that had to fall back to their
//! default are returned so the caller can log each one and keep the stored value in the row.

use oxysol_tui::Settings;
use serde_json::{Map, Value};

#[cfg(test)]
#[path = "settings_read_tests.rs"]
mod tests;

/// Separator between nested JSON object keys in reported unreadable-setting paths.
const PATH_SEPARATOR: &str = ".";

/// Reads the settings from a stored JSON value. A whole value this build cannot read is an
/// error, as before; inside an object, each unreadable leaf path is dropped so every other
/// key keeps its stored value. The returned paths are sorted.
pub(super) fn read(value: &Value) -> Result<(Settings, Vec<String>), serde_json::Error> {
    match serde_json::from_value::<Settings>(value.clone()) {
        Ok(settings) => Ok((settings, Vec::new())),
        Err(error) => {
            let Value::Object(stored) = value else {
                return Err(error);
            };
            let mut cleaned = stored.clone();
            let mut bad = Vec::new();
            prune_object(&mut cleaned, &[], &mut bad);
            let settings = serde_json::from_value::<Settings>(Value::Object(cleaned))?;
            bad.sort();
            Ok((settings, bad))
        }
    }
}

/// The copy of the stored row to keep for the next merge: at each bad path its parent carries
/// the loaded value, so an unchanged setting compares equal to `kept` and the merge leaves the
/// stored (unreadable) value in the row until the player changes that setting. The parent is
/// the baseline because loading can rewrite a sibling (an unreadable audio switch turns the
/// loaded master level into the default), and only the normalized parent keeps the merge from
/// mistaking that rewrite for a player change.
pub(super) fn sanitized(stored: &Value, settings: &Settings, bad: &[String]) -> Value {
    if bad.is_empty() {
        return stored.clone();
    }
    let Ok(loaded) = serde_json::to_value(settings) else {
        return stored.clone();
    };
    let mut kept = stored.clone();
    for path in bad {
        let segments: Vec<String> = path.split(PATH_SEPARATOR).map(str::to_owned).collect();
        let parent = if segments.len() > 1 {
            &segments[..segments.len() - 1]
        } else {
            &segments[..]
        };
        match value_at(&loaded, parent) {
            Some(value) => set_at(&mut kept, parent, value.clone()),
            None => remove_at(&mut kept, parent),
        }
    }
    kept
}

/// The kept copy of the stored row, completed at every path the file did not name with the loaded
/// value, so an older file's missing keys are not mistaken for changes in the first save.
pub(super) fn completed(stored: &Value, settings: &Settings, bad: &[String]) -> Value {
    let kept = sanitized(stored, settings, bad);
    let Ok(loaded) = serde_json::to_value(settings) else {
        return kept;
    };
    complete(&kept, &loaded)
}

fn complete(kept: &Value, loaded: &Value) -> Value {
    match (kept, loaded) {
        (Value::Object(kept_map), Value::Object(loaded_map)) => {
            let mut filled = kept_map.clone();
            for (key, loaded_value) in loaded_map {
                match filled.get(key) {
                    Some(kept_value) => {
                        filled.insert(key.clone(), complete(kept_value, loaded_value));
                    }
                    None => {
                        filled.insert(key.clone(), loaded_value.clone());
                    }
                }
            }
            Value::Object(filled)
        }
        _ => kept.clone(),
    }
}

fn prune_object(map: &mut Map<String, Value>, prefix: &[String], bad: &mut Vec<String>) {
    for key in map.keys().cloned().collect::<Vec<_>>() {
        let Some(value) = map.get(&key).cloned() else {
            continue;
        };
        let mut path = prefix.to_vec();
        path.push(key.clone());
        if readable(&path, &value) {
            continue;
        }
        if !prune_nested(map, &key, &path, &value, bad) {
            map.remove(&key);
            bad.push(path_name(&path));
        }
    }
}

fn prune_nested(
    map: &mut Map<String, Value>,
    key: &str,
    path: &[String],
    value: &Value,
    bad: &mut Vec<String>,
) -> bool {
    let Value::Object(mut nested) = value.clone() else {
        return false;
    };
    if nested.is_empty() {
        return false;
    }
    prune_object(&mut nested, path, bad);
    let pruned = Value::Object(nested);
    if !readable(path, &pruned) {
        let name = path_name(path);
        let prefix = format!("{name}{PATH_SEPARATOR}");
        bad.retain(|entry| entry != &name && !entry.starts_with(&prefix));
        return false;
    }
    map.insert(key.to_owned(), pruned);
    true
}

fn readable(path: &[String], value: &Value) -> bool {
    let mut probe = value.clone();
    for segment in path.iter().rev() {
        let mut object = Map::new();
        object.insert(segment.clone(), probe);
        probe = Value::Object(object);
    }
    serde_json::from_value::<Settings>(probe).is_ok()
}

fn path_name(path: &[String]) -> String {
    path.join(PATH_SEPARATOR)
}

fn value_at<'a>(root: &'a Value, segments: &[String]) -> Option<&'a Value> {
    let mut current = root;
    for segment in segments {
        let Value::Object(map) = current else {
            return None;
        };
        current = map.get(segment)?;
    }
    Some(current)
}

fn set_at(node: &mut Value, segments: &[String], value: Value) {
    let [first, rest @ ..] = segments else {
        return;
    };
    let Value::Object(map) = node else {
        return;
    };
    if rest.is_empty() {
        map.insert(first.clone(), value);
        return;
    }
    if let Some(child) = map.get_mut(first) {
        set_at(child, rest, value);
    }
}

fn remove_at(node: &mut Value, segments: &[String]) {
    let [first, rest @ ..] = segments else {
        return;
    };
    let Value::Object(map) = node else {
        return;
    };
    if rest.is_empty() {
        map.remove(first);
        return;
    }
    if let Some(child) = map.get_mut(first) {
        remove_at(child, rest);
    }
}
