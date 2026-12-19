//! CycloneDX SBOM generation, version stamping, and bundle archiving.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value};

use super::name::{sbom_bundle_file_name, sbom_bundle_stem, sbom_file_stem, strip_tag_prefix};
use super::{ReleaseError, TempPathGuard, ensure_parent_dir, io_error, run_process};

pub const DEFAULT_OUT_DIR: &str = "dist";
const SBOM_FORMAT: &str = "json";
const SBOM_SPEC_VERSION: &str = "1.5";
const SBOM_JSON_SUFFIX: &str = ".sbom.cdx.json";
const WORKSPACE_BOM_PREFIX: &str = "path+file://";
const WORKSPACE_NAME_PREFIX: &str = "oxysol";

/// Stamps the computed release version onto workspace `oxysol*` components of a CycloneDX SBOM.
///
/// `Cargo.toml` carries the minor version (`x.y.0`), while the release tag carries the computed
/// patch (`x.y.patch`). `cargo-cyclonedx` reads `Cargo.toml` directly, so this updates only the
/// workspace `oxysol*` components (`metadata.component`, its nested targets, and `path+file://`
/// workspace crates) plus matching `dependencies[]` references, leaving third-party crates intact.
pub fn stamp_sbom_version(json_text: &str, version: &str) -> Result<String, ReleaseError> {
    let target_version = strip_tag_prefix(version)?;
    let mut root: Value =
        serde_json::from_str(json_text).map_err(|source| ReleaseError::JsonParse {
            path: PathBuf::from("sbom.cdx.json"),
            source,
        })?;
    let mut rewrites = BTreeMap::new();
    let metadata_component = root
        .get_mut("metadata")
        .and_then(|meta| meta.get_mut("component"))
        .and_then(Value::as_object_mut)
        .ok_or(ReleaseError::MissingSbomField {
            field: "metadata.component",
        })?;
    stamp_component(metadata_component, &target_version, &mut rewrites);
    stamp_workspace_components(&mut root, &target_version, &mut rewrites);
    rewrite_dependencies(&mut root, &rewrites);
    serde_json::to_string_pretty(&root)
        .map(|mut text| {
            text.push('\n');
            text
        })
        .map_err(|source| ReleaseError::JsonSerialize { source })
}

pub fn generate(
    root: &Path,
    target: &str,
    version: &str,
    no_default_features: bool,
    out_dir: &Path,
) -> Result<PathBuf, ReleaseError> {
    let stem = sbom_file_stem(target, version)?;
    let file_name = format!("{stem}.json");
    let raw_path = root.join(&file_name);
    let _guard = TempPathGuard(raw_path.clone());
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root).args([
        "cyclonedx",
        "--manifest-path",
        "Cargo.toml",
        "--format",
        SBOM_FORMAT,
        "--spec-version",
        SBOM_SPEC_VERSION,
        "--target",
        target,
    ]);
    if no_default_features {
        cmd.arg("--no-default-features");
    }
    cmd.args(["--override-filename", &stem]);
    run_process(&mut cmd, "cargo cyclonedx")?;
    let raw_text = fs::read_to_string(&raw_path).map_err(|source| io_error(&raw_path, source))?;
    let stamped = stamp_sbom_version(&raw_text, version)?;
    fs::create_dir_all(out_dir).map_err(|source| io_error(out_dir, source))?;
    let final_path = out_dir.join(&file_name);
    fs::write(&final_path, stamped).map_err(|source| io_error(&final_path, source))?;
    Ok(final_path)
}

pub fn bundle(
    tag: &str,
    input_dir: &Path,
    out: Option<&Path>,
    remove_sources: bool,
) -> Result<PathBuf, ReleaseError> {
    let bundle_stem = sbom_bundle_stem(tag)?;
    let out_path = match out {
        Some(path) => path.to_path_buf(),
        None => input_dir.join(sbom_bundle_file_name(tag)?),
    };
    let sources = collect_sbom_files(input_dir)?;
    if sources.is_empty() {
        return Err(ReleaseError::NoSbomFiles {
            dir: input_dir.to_path_buf(),
        });
    }
    let stage_root = env::temp_dir().join(format!("{bundle_stem}-{}", std::process::id()));
    let _guard = TempPathGuard(stage_root.clone());
    stage_sboms(&stage_root.join(&bundle_stem), &sources)?;
    ensure_parent_dir(&out_path)?;
    let mut cmd = Command::new("tar");
    cmd.arg("-C")
        .arg(&stage_root)
        .arg("-czf")
        .arg(&out_path)
        .arg(&bundle_stem);
    run_process(&mut cmd, "tar")?;
    if remove_sources {
        remove_sboms(&sources)?;
    }
    Ok(out_path)
}

fn stage_sboms(stage_dir: &Path, sources: &[(String, PathBuf)]) -> Result<(), ReleaseError> {
    fs::create_dir_all(stage_dir).map_err(|source| io_error(stage_dir, source))?;
    for (name, src) in sources {
        let dst = stage_dir.join(name);
        fs::copy(src, &dst).map_err(|source| io_error(&dst, source))?;
    }
    Ok(())
}

fn remove_sboms(sources: &[(String, PathBuf)]) -> Result<(), ReleaseError> {
    for (_, src) in sources {
        fs::remove_file(src).map_err(|source| io_error(src, source))?;
    }
    Ok(())
}

fn collect_sbom_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, ReleaseError> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|source| io_error(dir, source))? {
        let entry = entry.map_err(|source| io_error(dir, source))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name.ends_with(SBOM_JSON_SUFFIX) {
            files.push((name, path));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn stamp_workspace_components(
    root: &mut Value,
    new_version: &str,
    rewrites: &mut BTreeMap<String, String>,
) {
    let Some(components) = root.get_mut("components").and_then(Value::as_array_mut) else {
        return;
    };
    for component in components {
        let Some(obj) = component.as_object_mut() else {
            continue;
        };
        if is_workspace_oxysol_component(obj) {
            stamp_component(obj, new_version, rewrites);
        }
    }
}

fn is_workspace_oxysol_component(obj: &Map<String, Value>) -> bool {
    let is_local = obj
        .get("bom-ref")
        .and_then(Value::as_str)
        .is_some_and(|value| value.starts_with(WORKSPACE_BOM_PREFIX));
    let is_oxysol = obj.get("name").and_then(Value::as_str).is_some_and(|name| {
        name == WORKSPACE_NAME_PREFIX || name.starts_with(&format!("{WORKSPACE_NAME_PREFIX}-"))
    });
    is_local && is_oxysol
}

fn stamp_component(
    obj: &mut Map<String, Value>,
    new_version: &str,
    rewrites: &mut BTreeMap<String, String>,
) {
    let Some(old_version) = obj
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    if old_version == new_version {
        return;
    }
    obj.insert("version".to_owned(), Value::String(new_version.to_owned()));
    rewrite_bom_ref(obj, &old_version, new_version, rewrites);
    rewrite_purl(obj, &old_version, new_version);
    if let Some(children) = obj.get_mut("components").and_then(Value::as_array_mut) {
        for child in children {
            if let Some(child_obj) = child.as_object_mut() {
                stamp_component(child_obj, new_version, rewrites);
            }
        }
    }
}

fn rewrite_bom_ref(
    obj: &mut Map<String, Value>,
    old_version: &str,
    new_version: &str,
    rewrites: &mut BTreeMap<String, String>,
) {
    let Some(old_ref) = obj
        .get("bom-ref")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return;
    };
    let needle = format!("@{old_version}");
    let replacement = format!("@{new_version}");
    let new_ref = replace_version_token(&old_ref, &needle, &replacement);
    if new_ref != old_ref {
        rewrites.insert(old_ref, new_ref.clone());
        obj.insert("bom-ref".to_owned(), Value::String(new_ref));
    }
}

fn rewrite_purl(obj: &mut Map<String, Value>, old_version: &str, new_version: &str) {
    let Some(old_purl) = obj.get("purl").and_then(Value::as_str).map(str::to_owned) else {
        return;
    };
    let needle = format!("@{old_version}");
    let replacement = format!("@{new_version}");
    let new_purl = replace_version_token(&old_purl, &needle, &replacement);
    if new_purl != old_purl {
        obj.insert("purl".to_owned(), Value::String(new_purl));
    }
}

fn replace_version_token(value: &str, needle: &str, replacement: &str) -> String {
    let Some(pos) = value.find(needle) else {
        return value.to_owned();
    };
    let after = pos + needle.len();
    let valid_boundary = value
        .as_bytes()
        .get(after)
        .is_none_or(|byte| matches!(byte, b'?' | b' ' | b'#'));
    if !valid_boundary {
        return value.to_owned();
    }
    format!("{}{replacement}{}", &value[..pos], &value[after..])
}

fn rewrite_dependencies(root: &mut Value, rewrites: &BTreeMap<String, String>) {
    if rewrites.is_empty() {
        return;
    }
    let Some(deps) = root.get_mut("dependencies").and_then(Value::as_array_mut) else {
        return;
    };
    for dep in deps {
        if let Some(obj) = dep.as_object_mut() {
            rewrite_dep_entry(obj, rewrites);
        }
    }
}

fn rewrite_dep_entry(obj: &mut Map<String, Value>, rewrites: &BTreeMap<String, String>) {
    if let Some(new_ref) = obj
        .get("ref")
        .and_then(Value::as_str)
        .and_then(|old_ref| rewrites.get(old_ref))
        .cloned()
    {
        obj.insert("ref".to_owned(), Value::String(new_ref));
    }
    let Some(depends_on) = obj.get_mut("dependsOn").and_then(Value::as_array_mut) else {
        return;
    };
    for item in depends_on {
        if let Some(new_ref) = item.as_str().and_then(|old_ref| rewrites.get(old_ref)) {
            *item = Value::String(new_ref.clone());
        }
    }
}
