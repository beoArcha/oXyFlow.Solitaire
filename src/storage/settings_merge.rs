//! The key-by-key merge of one window's settings into the stored JSON (O-152). It is pure so the
//! rules are tested without a database.

use serde_json::{Map, Value};

/// The settings to write: `new` wins for the keys it changed against `kept`, and every other key
/// keeps its `stored` value.
pub(super) fn merge(stored: &Value, kept: &Value, new: &Value) -> Value {
    let (Value::Object(new_map), Value::Object(kept_map)) = (new, kept) else {
        return new.clone();
    };
    let mut merged = match stored {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };
    for (key, new_value) in new_map {
        let kept_value = kept_map.get(key);
        match kept_value {
            Some(kept_value) if kept_value == new_value => {}
            Some(kept_value @ Value::Object(_)) if new_value.is_object() => {
                let nested = match merged.get(key) {
                    Some(stored_value @ Value::Object(_)) => {
                        merge(stored_value, kept_value, new_value)
                    }
                    _ => new_value.clone(),
                };
                merged.insert(key.clone(), nested);
            }
            _ => {
                merged.insert(key.clone(), new_value.clone());
            }
        }
    }
    Value::Object(merged)
}

/// The JSON a save writes: `stored` is merged when it parses as an object and this window kept
/// one, and `new` replaces it otherwise.
pub(super) fn merged_json(stored: &str, kept: Option<&Value>, new: &Value) -> Value {
    let Ok(stored) = serde_json::from_str::<Value>(stored) else {
        return new.clone();
    };
    match kept {
        Some(kept) if stored.is_object() && kept.is_object() => merge(&stored, kept, new),
        _ => new.clone(),
    }
}

#[cfg(test)]
#[path = "settings_merge_tests.rs"]
mod tests;
