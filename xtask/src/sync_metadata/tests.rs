use std::fs;

use crate::test_support::TempDir;

use super::*;

const METADATA_SAMPLE: &str = r#"[project]
organization = "oXyFlow"
repository = "oXyFlow.Solitaire"
product = "oXySol"
binary = "oxysol"
version = "0.2.0"
description = "Modern Solitaire"
license = "MIT OR Apache-2.0"
repository_url = "https://github.com/beoArcha/oXyFlow.Solitaire"
"#;

const CARGO_SAMPLE: &str = r#"# Top comment
[workspace]
members = [".", "xtask"]

# Package table comment
[workspace.package]
version = "0.1.0" # version inline
edition = "2024"
license = "MIT"
# repository comment
repository = "https://github.com/old/repo"
"#;

#[test]
fn test_values_are_copied() {
    let synced = match sync(CARGO_SAMPLE, METADATA_SAMPLE) {
        Ok(content) => content,
        Err(err) => panic!("sync failed: {err:?}"),
    };
    assert!(synced.contains("version = \"0.2.0\" # version inline"));
    assert!(synced.contains("description = \"Modern Solitaire\""));
    assert!(synced.contains("license = \"MIT OR Apache-2.0\""));
    assert!(synced.contains("repository = \"https://github.com/beoArcha/oXyFlow.Solitaire\""));
}

#[test]
fn test_comments_and_ordering_survive() {
    let synced = match sync(CARGO_SAMPLE, METADATA_SAMPLE) {
        Ok(content) => content,
        Err(err) => panic!("sync failed: {err:?}"),
    };
    assert!(synced.contains("# Top comment"));
    assert!(synced.contains("# Package table comment"));
    assert!(synced.contains("# version inline"));
    assert!(synced.contains("# repository comment"));

    let version_pos = synced
        .find("version = \"0.2.0\"")
        .expect("version line is present");
    let edition_pos = synced
        .find("edition = \"2024\"")
        .expect("edition line is present");
    let license_pos = synced
        .find("license = \"MIT OR Apache-2.0\"")
        .expect("license line is present");
    let repo_pos = synced
        .find("repository = \"https://github.com/beoArcha/oXyFlow.Solitaire\"")
        .expect("repository line is present");

    assert!(version_pos < edition_pos);
    assert!(edition_pos < license_pos);
    assert!(license_pos < repo_pos);
}

#[test]
fn test_already_synced_input_is_returned_unchanged() {
    let first_pass = match sync(CARGO_SAMPLE, METADATA_SAMPLE) {
        Ok(content) => content,
        Err(err) => panic!("sync failed: {err:?}"),
    };
    let second_pass = match sync(&first_pass, METADATA_SAMPLE) {
        Ok(content) => content,
        Err(err) => panic!("resync failed: {err:?}"),
    };
    assert_eq!(first_pass, second_pass);
}

#[test]
fn test_crlf_input_keeps_crlf_and_stays_in_sync() {
    let lf = sync(CARGO_SAMPLE, METADATA_SAMPLE).unwrap();
    let crlf_input = lf.replace('\n', "\r\n");
    let crlf_output = sync(&crlf_input, METADATA_SAMPLE).unwrap();
    assert_eq!(crlf_output, crlf_input);
}

#[test]
fn test_missing_project_table_is_error() {
    let metadata_without_project = r#"
[other]
version = "0.1.0"
"#;
    let err = match sync(CARGO_SAMPLE, metadata_without_project) {
        Ok(_) => panic!("expected MissingProjectTable error"),
        Err(err) => err,
    };
    assert!(matches!(err, SyncMetadataError::MissingProjectTable));
}

#[test]
fn test_missing_project_key_is_error() {
    let missing_version = r#"[project]
description = "Solitaire"
license = "MIT"
repository_url = "https://example.com"
"#;
    let err = match sync(CARGO_SAMPLE, missing_version) {
        Ok(_) => panic!("expected error"),
        Err(err) => err,
    };
    assert!(matches!(
        err,
        SyncMetadataError::MissingProjectKey("version")
    ));

    let missing_desc = r#"[project]
version = "0.1.0"
license = "MIT"
repository_url = "https://example.com"
"#;
    let err = match sync(CARGO_SAMPLE, missing_desc) {
        Ok(_) => panic!("expected error"),
        Err(err) => err,
    };
    assert!(matches!(
        err,
        SyncMetadataError::MissingProjectKey("description")
    ));

    let missing_lic = r#"[project]
version = "0.1.0"
description = "Solitaire"
repository_url = "https://example.com"
"#;
    let err = match sync(CARGO_SAMPLE, missing_lic) {
        Ok(_) => panic!("expected error"),
        Err(err) => err,
    };
    assert!(matches!(
        err,
        SyncMetadataError::MissingProjectKey("license")
    ));

    let missing_repo = r#"[project]
version = "0.1.0"
description = "Solitaire"
license = "MIT"
"#;
    let err = match sync(CARGO_SAMPLE, missing_repo) {
        Ok(_) => panic!("expected error"),
        Err(err) => err,
    };
    assert!(matches!(
        err,
        SyncMetadataError::MissingProjectKey("repository_url")
    ));
}

#[test]
fn test_parse_metadata_is_error() {
    let malformed_metadata = "[project\nversion = \"0.1.0\"\n";
    let err = match sync(CARGO_SAMPLE, malformed_metadata) {
        Ok(_) => panic!("expected ParseMetadata error"),
        Err(err) => err,
    };
    assert!(matches!(err, SyncMetadataError::ParseMetadata(_)));
}

#[test]
fn test_parse_cargo_is_error() {
    let malformed_cargo = "[workspace\nmembers = [\".\"]\n";
    let err = match sync(malformed_cargo, METADATA_SAMPLE) {
        Ok(_) => panic!("expected ParseCargo error"),
        Err(err) => err,
    };
    assert!(matches!(err, SyncMetadataError::ParseCargo(_)));
}

#[test]
fn test_invalid_workspace_is_error() {
    let err = match sync("workspace = 42\n", METADATA_SAMPLE) {
        Ok(_) => panic!("expected InvalidWorkspace error"),
        Err(err) => err,
    };
    assert!(matches!(err, SyncMetadataError::InvalidWorkspace));
}

#[test]
fn test_invalid_workspace_package_is_error() {
    let cargo = "[workspace]\npackage = 42\n";
    let err = match sync(cargo, METADATA_SAMPLE) {
        Ok(_) => panic!("expected InvalidWorkspacePackage error"),
        Err(err) => err,
    };
    assert!(matches!(err, SyncMetadataError::InvalidWorkspacePackage));
}

fn write_workspace(dir: &TempDir, cargo_text: &str) {
    fs::write(dir.path().join("Cargo.toml"), cargo_text).unwrap();
    fs::write(dir.path().join("metadata.toml"), METADATA_SAMPLE).unwrap();
}

#[test]
fn run_at_check_mode_accepts_synced_workspace() {
    let dir = TempDir::new("sync-metadata-synced");
    let synced = sync(CARGO_SAMPLE, METADATA_SAMPLE).unwrap();
    write_workspace(&dir, &synced);
    assert!(matches!(run_at(dir.path(), true), Ok(())));
    let after = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert_eq!(after, synced);
}

#[test]
fn run_at_check_mode_rejects_out_of_sync_workspace() {
    let dir = TempDir::new("sync-metadata-stale-check");
    write_workspace(&dir, CARGO_SAMPLE);
    let err = match run_at(dir.path(), true) {
        Ok(()) => panic!("expected OutOfSync error"),
        Err(err) => err,
    };
    assert!(matches!(err, SyncMetadataError::OutOfSync));
    let after = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert_eq!(after, CARGO_SAMPLE);
}

#[test]
fn run_at_write_mode_rewrites_out_of_sync_cargo() {
    let dir = TempDir::new("sync-metadata-stale-write");
    write_workspace(&dir, CARGO_SAMPLE);
    assert!(matches!(run_at(dir.path(), false), Ok(())));
    let after = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert_eq!(after, sync(CARGO_SAMPLE, METADATA_SAMPLE).unwrap());
}

#[test]
fn run_at_missing_cargo_is_io_error() {
    let dir = TempDir::new("sync-metadata-missing");
    match run_at(dir.path(), true) {
        Ok(()) => panic!("expected Io error for a missing Cargo.toml"),
        Err(SyncMetadataError::Io { path, .. }) => {
            assert_eq!(path, dir.path().join("Cargo.toml"));
        }
        Err(other) => panic!("expected Io error, got {other:?}"),
    }
}
