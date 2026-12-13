//! The rule options of a `start` command. The names, the values and the lists of the errors come
//! from the definitions the rules carry, never from a list kept here.

use oxysol_core::{GameOptions, OptionDef, OptionValues, Variant};
use serde_json::Value;

use super::ProtocolError;
use super::offered::MENU;

/// The options `variant` is dealt with: the defaults, with every requested value applied. `game` is
/// the name the request used, which the errors repeat.
pub(super) fn options_of(
    variant: Variant,
    game: &str,
    requested: Option<&Value>,
) -> Result<GameOptions, ProtocolError> {
    let Some(requested) = requested else {
        return Ok(GameOptions::DEFAULT);
    };
    let Some(requested) = requested.as_object() else {
        return Err(ProtocolError::OptionsNotAnObject);
    };
    let mut options = GameOptions::DEFAULT;
    for (name, value) in requested {
        let definition = definition_of(variant, game, name)?;
        let index = index_of(definition, value)?;
        if !definition.apply(&mut options, index) {
            return Err(ProtocolError::OptionValue {
                name: name.clone(),
                value: plain_of(value),
                known: values_of(definition),
            });
        }
    }
    Ok(options.for_variant(variant))
}

/// The options of a `start` that opens the menu: none, because the menu deals no game, and any
/// option asked for is refused.
pub(super) fn menu_options(requested: Option<&Value>) -> Result<GameOptions, ProtocolError> {
    let Some(requested) = requested else {
        return Ok(GameOptions::DEFAULT);
    };
    let Some(requested) = requested.as_object() else {
        return Err(ProtocolError::OptionsNotAnObject);
    };
    match requested.keys().next() {
        Some(name) => Err(ProtocolError::NoRuleOptions {
            name: name.clone(),
            game: MENU.to_owned(),
        }),
        None => Ok(GameOptions::DEFAULT),
    }
}

/// The definition of `name` for `variant`, or the error that says why it has none.
fn definition_of(variant: Variant, game: &str, name: &str) -> Result<OptionDef, ProtocolError> {
    let options = variant.rules().options();
    if let Some(definition) = options.iter().find(|definition| definition.name == name) {
        return Ok(*definition);
    }
    if !has_option(name) {
        return Err(ProtocolError::UnknownOption {
            name: name.to_owned(),
            known: all_names(),
        });
    }
    if options.is_empty() {
        return Err(ProtocolError::NoRuleOptions {
            name: name.to_owned(),
            game: game.to_owned(),
        });
    }
    Err(ProtocolError::OptionOfAnotherGame {
        name: name.to_owned(),
        game: game.to_owned(),
        known: names_of(options),
    })
}

/// One rule option as the `new_game` schema offers it: its name, its values (default first) and the
/// stable keys of the games that take it.
pub(super) struct OfferedOption {
    pub name: &'static str,
    pub values: OptionValues,
    pub games: Vec<String>,
}

/// Every rule option of every variant, once each, in menu order, with the games that take it.
pub(super) fn offered_options() -> Vec<OfferedOption> {
    let mut offered: Vec<OfferedOption> = Vec::new();
    for variant in Variant::ALL {
        for option in variant.rules().options() {
            let game = variant.rules().key().to_owned();
            match offered.iter_mut().find(|seen| seen.name == option.name) {
                Some(seen) => seen.games.push(game),
                None => offered.push(OfferedOption {
                    name: option.name,
                    values: option.values,
                    games: vec![game],
                }),
            }
        }
    }
    offered
}

fn index_of(definition: OptionDef, value: &Value) -> Result<usize, ProtocolError> {
    let name = definition.name.to_owned();
    match definition.values {
        OptionValues::Bool => {
            value
                .as_bool()
                .map(usize::from)
                .ok_or_else(|| ProtocolError::OptionType {
                    name,
                    expected: "true or false".to_owned(),
                    got: text_of(value),
                })
        }
        OptionValues::Choices(choices) => {
            let Some(text) = value.as_str() else {
                return Err(ProtocolError::OptionType {
                    name,
                    expected: format!("one of: {}", values_of(definition)),
                    got: text_of(value),
                });
            };
            choices
                .iter()
                .position(|choice| *choice == text)
                .ok_or_else(|| ProtocolError::OptionValue {
                    name,
                    value: text.to_owned(),
                    known: values_of(definition),
                })
        }
    }
}

fn has_option(name: &str) -> bool {
    offered_options().iter().any(|option| option.name == name)
}

/// The names of every rule option of every variant, in menu order, once each.
fn all_names() -> String {
    offered_options()
        .iter()
        .map(|option| option.name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn names_of(options: &[OptionDef]) -> String {
    options
        .iter()
        .map(|option| option.name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn values_of(definition: OptionDef) -> String {
    definition.values.as_strs().join(", ")
}

/// The text of a value as the error names it: the JSON text, which quotes a string.
fn text_of(value: &Value) -> String {
    format!("`{value}`")
}

/// The text of a value as the error names a value the option does not take: a string without its
/// quotes, anything else as the JSON text.
fn plain_of(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}
