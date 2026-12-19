//! The cycle exception list (T-97): one entry per listed top-level cycle,
//! each with a reason and the card that removes it.

use std::collections::BTreeSet;

/// The cards an exception may name as the one that removes its cycle.
pub const EXCEPTION_CARDS: [&str; 4] = ["P9-36", "P9-37", "P9-38", "P9-48"];

/// One listed cycle, identified by its exact top-level module set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exception {
    pub package: String,
    pub modules: BTreeSet<String>,
    pub reason: String,
    pub card: String,
}

fn parse_modules(value: Option<&toml::Value>) -> Result<BTreeSet<String>, String> {
    let entries = value
        .and_then(toml::Value::as_array)
        .ok_or_else(|| "needs a modules list".to_owned())?;
    let mut modules: BTreeSet<String> = BTreeSet::new();
    for entry in entries {
        let name = entry
            .as_str()
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| "has an empty module name".to_owned())?;
        if !modules.insert(name.to_owned()) {
            return Err("repeats a module".to_owned());
        }
    }
    Ok(modules)
}

fn parse_exception(entry: &toml::Value) -> Result<Exception, String> {
    let fields = entry
        .as_table()
        .ok_or_else(|| "must be a table".to_owned())?;
    let field = |key: &str| {
        fields
            .get(key)
            .and_then(toml::Value::as_str)
            .map(str::to_owned)
    };
    let package = field("package")
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "needs a package".to_owned())?;
    let reason = field("reason")
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "has no reason".to_owned())?;
    let card = field("card")
        .filter(|value| EXCEPTION_CARDS.contains(&value.as_str()))
        .ok_or_else(|| "needs a card (P9-36, P9-37, P9-38 or P9-48)".to_owned())?;
    let modules = parse_modules(fields.get("modules"))?;
    if modules.is_empty() {
        return Err("needs at least one module".to_owned());
    }
    Ok(Exception {
        package,
        modules,
        reason,
        card,
    })
}

/// The exception list of `text`; malformed, duplicate or card-less entries fail.
pub(crate) fn parse_exceptions(text: &str) -> Result<Vec<Exception>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|err| format!("cycle-exceptions.toml does not parse: {err}"))?;
    let entries = table
        .get("exception")
        .and_then(toml::Value::as_array)
        .ok_or_else(|| "cycle-exceptions.toml needs [[exception]] entries".to_owned())?;
    let mut exceptions = Vec::new();
    let mut seen: BTreeSet<(String, Vec<String>)> = BTreeSet::new();
    for (index, entry) in entries.iter().enumerate() {
        let exception = parse_exception(entry)
            .map_err(|problem| format!("exception #{} {problem}", index + 1))?;
        let key = (
            exception.package.clone(),
            exception.modules.iter().cloned().collect::<Vec<String>>(),
        );
        if !seen.insert(key) {
            return Err(format!(
                "exception #{} duplicates an earlier entry",
                index + 1
            ));
        }
        exceptions.push(exception);
    }
    Ok(exceptions)
}

fn key_of(package: &str, modules: &BTreeSet<String>) -> (String, String) {
    (
        package.to_owned(),
        modules.iter().cloned().collect::<Vec<String>>().join(","),
    )
}

/// Why the warnings and the exception list disagree: an unlisted cycle, or a
/// listed cycle that is gone or has changed (a stale entry).
pub fn exception_errors(
    warnings: &BTreeSet<(String, String)>,
    exceptions: &[Exception],
) -> Vec<String> {
    let listed: BTreeSet<(String, String)> = exceptions
        .iter()
        .map(|e| key_of(&e.package, &e.modules))
        .collect();
    let mut errors = Vec::new();
    for (package, members) in warnings {
        if !listed.contains(&(package.clone(), members.clone())) {
            errors.push(format!(
                "unlisted cycle in {package}: {{{members}}}; add an exception or remove the cycle"
            ));
        }
    }
    for exception in exceptions {
        let (package, members) = key_of(&exception.package, &exception.modules);
        if !warnings.contains(&(package.clone(), members.clone())) {
            errors.push(format!(
                "stale exception in {package}: {{{members}}}; the cycle is gone or changed, re-cut the entry"
            ));
        }
    }
    errors
}
