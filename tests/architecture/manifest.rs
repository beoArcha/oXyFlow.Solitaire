//! Manifest reading (each file once per run) and the generic manifest check.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::rules::{MANIFEST_RULES, ManifestRule, SectionRule};

fn cache() -> &'static Mutex<HashMap<PathBuf, (String, toml::Table)>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, (String, toml::Table)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn manifest_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// The raw text of one manifest, read once per run.
pub fn manifest_text(relative: &str) -> String {
    read_manifest(relative).0
}

/// The parsed form of one manifest, read once per run.
pub fn manifest_table(relative: &str) -> toml::Table {
    read_manifest(relative).1
}

fn read_manifest(relative: &str) -> (String, toml::Table) {
    let path = manifest_path(relative);
    let mut cache = cache()
        .lock()
        .expect("the manifest cache lock must not be poisoned");
    if let Some(found) = cache.get(&path) {
        return found.clone();
    }
    let read_message = format!("failed to read {}", path.display());
    let text = std::fs::read_to_string(&path).expect(&read_message);
    let parse_message = format!("failed to parse {}", path.display());
    let table: toml::Table = toml::from_str(&text).expect(&parse_message);
    cache.insert(path, (text.clone(), table.clone()));
    (text, table)
}

/// The manifest paths of the workspace members declared in the root manifest.
pub fn workspace_manifests() -> Vec<String> {
    let root = manifest_table("Cargo.toml");
    let members = root
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
        .expect("Cargo.toml must declare [workspace] members");
    members
        .iter()
        .filter_map(toml::Value::as_str)
        .map(|member| {
            if member == "." {
                "Cargo.toml".to_string()
            } else {
                format!("{member}/Cargo.toml")
            }
        })
        .collect()
}

/// The rule row of one manifest; a manifest without a row fails the calling test.
pub fn manifest_rule(relative: &str) -> &'static ManifestRule {
    let message = format!("no manifest rule row for {relative}");
    MANIFEST_RULES
        .iter()
        .find(|rule| rule.manifest == relative)
        .expect(&message)
}

pub fn declares(section: Option<&toml::Value>, dependency: &str) -> bool {
    section
        .and_then(toml::Value::as_table)
        .is_some_and(|deps| deps.contains_key(dependency))
}

fn check_section(
    manifest: &str,
    section_name: &str,
    parsed: &toml::Table,
    rule: SectionRule,
    section_forbidden: &[&str],
    forbidden_everywhere: &[&str],
) {
    let section = parsed.get(section_name);
    match rule {
        SectionRule::Empty => assert!(
            section.is_none(),
            "{manifest} must not declare [{section_name}]"
        ),
        SectionRule::Allow(allowed) => {
            let deps = section.and_then(toml::Value::as_table);
            assert!(deps.is_some(), "missing [{section_name}] in {manifest}");
            let Some(deps) = deps else { return };
            for key in deps.keys() {
                assert!(
                    allowed.contains(&key.as_str()),
                    "{manifest} [{section_name}] contains forbidden dependency: {key}"
                );
            }
        }
    }
    for dep in section_forbidden.iter().chain(forbidden_everywhere.iter()) {
        assert!(
            !declares(section, dep),
            "{manifest} [{section_name}] must not depend on {dep}"
        );
    }
}

/// Every assertion of the manifest row named `relative`.
pub fn check_manifest(relative: &str) {
    check_manifest_rule(manifest_rule(relative));
}

/// Every assertion of one manifest row, with the row's manifest in each message.
pub fn check_manifest_rule(rule: &ManifestRule) {
    let relative = rule.manifest;
    let parsed = manifest_table(relative);
    check_section(
        relative,
        "dependencies",
        &parsed,
        rule.dependencies,
        rule.dependencies_forbidden,
        rule.forbidden,
    );
    check_section(
        relative,
        "dev-dependencies",
        &parsed,
        rule.dev_dependencies,
        rule.dev_dependencies_forbidden,
        rule.forbidden,
    );
    check_section(
        relative,
        "build-dependencies",
        &parsed,
        rule.build_dependencies,
        rule.build_dependencies_forbidden,
        rule.forbidden,
    );
    for dep in rule.required {
        assert!(
            declares(parsed.get("dependencies"), dep),
            "{relative} [dependencies] must depend on {dep}"
        );
    }
    for dep in rule.optional {
        if let Some(table) = parsed
            .get("dependencies")
            .and_then(|deps| deps.get(*dep))
            .and_then(toml::Value::as_table)
        {
            assert_eq!(
                table.get("optional").and_then(toml::Value::as_bool),
                Some(true),
                "{dep} in {relative} must be optional"
            );
        }
    }
    for dep in rule.without_default_features {
        let entry = parsed
            .get("dependencies")
            .and_then(|deps| deps.get(*dep))
            .and_then(toml::Value::as_table);
        assert_eq!(
            entry
                .and_then(|table| table.get("default-features"))
                .and_then(toml::Value::as_bool),
            Some(false),
            "{dep} in {relative} must set default-features = false"
        );
    }
    for (feature, needle) in rule.features_contain {
        let entries = parsed
            .get("features")
            .and_then(|features| features.get(*feature))
            .and_then(toml::Value::as_array);
        assert!(
            entries.is_some_and(|arr| arr.iter().any(|value| value.as_str() == Some(*needle))),
            "{relative} feature {feature} must contain {needle}"
        );
    }
    if rule.publish_false {
        assert_eq!(
            parsed
                .get("package")
                .and_then(|pkg| pkg.get("publish"))
                .and_then(toml::Value::as_bool),
            Some(false),
            "{relative} must set publish = false"
        );
    }
}
