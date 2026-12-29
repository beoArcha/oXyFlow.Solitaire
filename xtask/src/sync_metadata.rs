//! `sync-metadata`: keeps `metadata.toml` and the Cargo manifests in agreement.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, Item, TableLike, Value};

#[derive(Debug, thiserror::Error)]
pub enum SyncMetadataError {
    #[error("cannot locate the workspace root")]
    WorkspaceRoot,
    #[error("cannot read `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse Cargo.toml: {0}")]
    ParseCargo(#[source] toml_edit::TomlError),
    #[error("cannot parse metadata.toml: {0}")]
    ParseMetadata(#[source] toml_edit::TomlError),
    #[error("missing `[project]` table in metadata.toml")]
    MissingProjectTable,
    #[error("missing `[project].{0}` key in metadata.toml")]
    MissingProjectKey(&'static str),
    #[error("invalid `[workspace]` table in Cargo.toml")]
    InvalidWorkspace,
    #[error("invalid `[workspace.package]` table in Cargo.toml")]
    InvalidWorkspacePackage,
    #[error("workspace metadata in Cargo.toml is out of sync with metadata.toml")]
    OutOfSync,
}

fn workspace_root() -> Result<PathBuf, SyncMetadataError> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or(SyncMetadataError::WorkspaceRoot)
}

fn project_string<'a>(
    project: &'a dyn TableLike,
    key: &'static str,
) -> Result<&'a str, SyncMetadataError> {
    project
        .get(key)
        .and_then(|item| item.as_str())
        .ok_or(SyncMetadataError::MissingProjectKey(key))
}

fn update_table_key(table: &mut dyn TableLike, key: &str, new_value: &str) {
    if let Some(val) = table.get_mut(key).and_then(Item::as_value_mut) {
        if val.as_str() == Some(new_value) {
            return;
        }
        let decor = val.decor().clone();
        *val = Value::from(new_value);
        *val.decor_mut() = decor;
        return;
    }
    table.insert(key, Item::Value(Value::from(new_value)));
}

/// Syncs workspace package metadata in `cargo_toml` using fields from `metadata_toml`.
pub fn sync(cargo_toml: &str, metadata_toml: &str) -> Result<String, SyncMetadataError> {
    let metadata_doc: DocumentMut = metadata_toml
        .parse()
        .map_err(SyncMetadataError::ParseMetadata)?;
    let project = metadata_doc
        .get("project")
        .and_then(|item| item.as_table_like())
        .ok_or(SyncMetadataError::MissingProjectTable)?;

    let version = project_string(project, "version")?;
    let description = project_string(project, "description")?;
    let license = project_string(project, "license")?;
    let repository = project_string(project, "repository_url")?;

    let uses_crlf = cargo_toml.contains("\r\n");
    let mut cargo_doc: DocumentMut = cargo_toml
        .replace("\r\n", "\n")
        .parse()
        .map_err(SyncMetadataError::ParseCargo)?;

    let ws = cargo_doc
        .entry("workspace")
        .or_insert(Item::Table(toml_edit::Table::new()))
        .as_table_like_mut()
        .ok_or(SyncMetadataError::InvalidWorkspace)?;

    let pkg = ws
        .entry("package")
        .or_insert(Item::Table(toml_edit::Table::new()))
        .as_table_like_mut()
        .ok_or(SyncMetadataError::InvalidWorkspacePackage)?;

    update_table_key(pkg, "version", version);
    update_table_key(pkg, "description", description);
    update_table_key(pkg, "license", license);
    update_table_key(pkg, "repository", repository);

    let output = cargo_doc.to_string();
    if uses_crlf {
        Ok(output.replace('\n', "\r\n"))
    } else {
        Ok(output)
    }
}

pub fn run(check: bool) -> Result<(), SyncMetadataError> {
    run_at(&workspace_root()?, check)
}

fn run_at(root: &Path, check: bool) -> Result<(), SyncMetadataError> {
    let cargo_path = root.join(crate::CARGO_TOML);
    let metadata_path = root.join(crate::METADATA_FILE);

    let cargo_text = fs::read_to_string(&cargo_path).map_err(|source| SyncMetadataError::Io {
        path: cargo_path.clone(),
        source,
    })?;
    let metadata_text =
        fs::read_to_string(&metadata_path).map_err(|source| SyncMetadataError::Io {
            path: metadata_path.clone(),
            source,
        })?;

    let synced_text = sync(&cargo_text, &metadata_text)?;

    if check {
        if synced_text != cargo_text {
            return Err(SyncMetadataError::OutOfSync);
        }
    } else if synced_text != cargo_text {
        fs::write(&cargo_path, synced_text).map_err(|source| SyncMetadataError::Write {
            path: cargo_path,
            source,
        })?;
    }

    Ok(())
}

#[cfg(test)]
mod tests;
