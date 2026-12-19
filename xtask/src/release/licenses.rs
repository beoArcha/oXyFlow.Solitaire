//! Target-filtered `THIRD-PARTY-LICENSES.md` generation using `cargo-about`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use toml_edit::{Array, DocumentMut, Item, Value};

use super::name::validate_target;
use super::{ReleaseError, TempPathGuard, ensure_parent_dir, io_error, run_process};

const ABOUT_CONFIG_FILE: &str = "about.toml";
const ABOUT_TEMPLATE_FILE: &str = "about.hbs";
pub const DEFAULT_OUTPUT_FILE: &str = "THIRD-PARTY-LICENSES.md";
const TARGETS_KEY: &str = "targets";

/// Rewrites `about.toml` text so its `targets` list contains only `target`.
pub fn single_target_config(config_text: &str, target: &str) -> Result<String, ReleaseError> {
    validate_target(target)?;
    let mut doc: DocumentMut = config_text
        .parse()
        .map_err(|source| ReleaseError::TomlParse {
            path: PathBuf::from(ABOUT_CONFIG_FILE),
            source,
        })?;
    let mut targets = Array::new();
    targets.push(target);
    doc[TARGETS_KEY] = Item::Value(Value::Array(targets));
    Ok(doc.to_string())
}

pub fn generate(
    root: &Path,
    target: &str,
    no_default_features: bool,
    out: &Path,
) -> Result<(), ReleaseError> {
    validate_target(target)?;
    let config_path = root.join(ABOUT_CONFIG_FILE);
    let config_text =
        fs::read_to_string(&config_path).map_err(|source| io_error(&config_path, source))?;
    let filtered = single_target_config(&config_text, target)?;
    let temp_path =
        env::temp_dir().join(format!("oxysol-about-{}-{target}.toml", std::process::id()));
    fs::write(&temp_path, filtered).map_err(|source| io_error(&temp_path, source))?;
    let _guard = TempPathGuard(temp_path.clone());
    ensure_parent_dir(out)?;
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["about", "generate", "--locked", "--fail", "--config"])
        .arg(&temp_path);
    if no_default_features {
        cmd.arg("--no-default-features");
    }
    cmd.arg(ABOUT_TEMPLATE_FILE).arg("-o").arg(out);
    run_process(&mut cmd, "cargo about")
}
