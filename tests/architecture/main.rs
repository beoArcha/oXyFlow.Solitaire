//! Architecture boundary tests.
//!
//! Validates dependency boundaries and engine purity across workspace crates.

use std::path::{Path, PathBuf};

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn core_dependencies_contain_only_serde_and_thiserror() {
    assert_allowed_dependencies("crates/core/Cargo.toml", &["serde", "thiserror"]);
}

#[test]
fn tui_dependencies_contain_no_disallowed_crates() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cargo_path = manifest_dir.join("crates/tui/Cargo.toml");
    let content = std::fs::read_to_string(&cargo_path);
    assert!(content.is_ok(), "failed to read {}", cargo_path.display());
    let Ok(content) = content else {
        return;
    };

    let parsed = toml::from_str::<toml::Table>(&content);
    assert!(parsed.is_ok(), "failed to parse {}", cargo_path.display());
    let Ok(parsed) = parsed else {
        return;
    };

    let deps = parsed.get("dependencies").and_then(toml::Value::as_table);
    assert!(
        deps.is_some(),
        "missing [dependencies] in {}",
        cargo_path.display()
    );
    let Some(deps) = deps else {
        return;
    };

    let forbidden = [
        "oxysol",
        "oxysol-audio",
        "oxysol-music",
        "serde_json",
        "directories",
        "cpal",
        "midly",
        "rusqlite",
    ];
    for dep in forbidden {
        assert!(
            !deps.contains_key(dep),
            "crates/tui/Cargo.toml [dependencies] contains forbidden dependency: {dep}"
        );
    }
}

fn assert_allowed_dependencies(manifest_path: &str, allowed: &[&str]) {
    let (_, parsed) = read_manifest(manifest_path);
    let deps = parsed.get("dependencies").and_then(toml::Value::as_table);
    assert!(deps.is_some(), "missing [dependencies] in {manifest_path}");
    let Some(deps) = deps else {
        return;
    };
    for key in deps.keys() {
        assert!(
            allowed.contains(&key.as_str()),
            "{manifest_path} [dependencies] contains forbidden dependency: {key}"
        );
    }
}

#[test]
fn music_dependencies_contain_only_midly_serde_and_thiserror() {
    assert_allowed_dependencies("crates/music/Cargo.toml", &["midly", "serde", "thiserror"]);
    let (_, parsed) = read_manifest("crates/music/Cargo.toml");
    for section in ["dev-dependencies", "build-dependencies"] {
        assert!(
            parsed.get(section).is_none(),
            "crates/music/Cargo.toml must not declare [{section}]"
        );
    }
}

#[test]
fn audio_dependencies_contain_only_allowed_crates() {
    assert_allowed_dependencies(
        "crates/audio/Cargo.toml",
        &[
            "oxysol-music",
            "serde",
            "toml",
            "thiserror",
            "tracing",
            "cpal",
        ],
    );
    let (_, parsed) = read_manifest("crates/audio/Cargo.toml");
    for section in ["dev-dependencies", "build-dependencies"] {
        assert!(
            parsed.get(section).is_none(),
            "crates/audio/Cargo.toml must not declare [{section}]"
        );
    }
    if let Some(cpal) = parsed
        .get("dependencies")
        .and_then(|deps| deps.get("cpal"))
        .and_then(toml::Value::as_table)
    {
        assert_eq!(
            cpal.get("optional").and_then(toml::Value::as_bool),
            Some(true),
            "cpal in crates/audio/Cargo.toml must be optional"
        );
    }
}

#[test]
fn mst_dependencies_contain_only_oxysol_music_midly_and_thiserror() {
    assert_allowed_dependencies(
        "crates/mst/Cargo.toml",
        &["oxysol-music", "midly", "thiserror"],
    );
    let (_, parsed) = read_manifest("crates/mst/Cargo.toml");
    for section in ["dev-dependencies", "build-dependencies"] {
        assert!(
            parsed.get(section).is_none(),
            "crates/mst/Cargo.toml must not declare [{section}]"
        );
    }
}

#[test]
fn core_and_tui_do_not_depend_on_music_or_audio() {
    for member in ["crates/core/Cargo.toml", "crates/tui/Cargo.toml"] {
        let (_, parsed) = read_manifest(member);
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for dep in ["oxysol-music", "oxysol-audio"] {
                assert!(
                    !declares(parsed.get(section), dep),
                    "{member} [{section}] must not depend on {dep}"
                );
            }
        }
    }
}

#[test]
fn root_does_not_depend_on_cpal_or_runtime_music() {
    let (_, parsed) = read_manifest("Cargo.toml");
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        assert!(
            !declares(parsed.get(section), "cpal"),
            "Cargo.toml [{section}] must not depend on cpal directly"
        );
    }
    for section in ["dependencies", "build-dependencies"] {
        assert!(
            !declares(parsed.get(section), "oxysol-music"),
            "Cargo.toml [{section}] must not depend on oxysol-music directly"
        );
    }
}

#[test]
fn game_packages_do_not_depend_on_mst() {
    for member in [
        "Cargo.toml",
        "crates/audio/Cargo.toml",
        "crates/core/Cargo.toml",
        "crates/music/Cargo.toml",
        "crates/tui/Cargo.toml",
    ] {
        let (_, parsed) = read_manifest(member);
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            assert!(
                !declares(parsed.get(section), "oxysol-mst"),
                "{member} [{section}] must not depend on oxysol-mst"
            );
        }
    }
}

#[test]
fn core_source_contains_no_io_time_process_or_printing() {
    assert_no_forbidden_patterns("crates/core/src");
}

#[test]
fn music_source_contains_no_io_time_process_or_printing() {
    assert_no_forbidden_patterns("crates/music/src");
}

#[test]
fn mst_source_contains_no_io_time_process_or_printing() {
    assert_no_forbidden_patterns("crates/mst/src");
}

#[test]
fn audio_source_contains_no_io_fs_env_net_process_or_printing() {
    assert_no_forbidden_patterns_from(
        "crates/audio/src",
        &[
            "std::fs",
            "std::io",
            "std::env",
            "std::net",
            "std::process",
            "println!",
            "eprintln!",
        ],
    );
}

fn assert_no_forbidden_patterns(relative_dir: &str) {
    let forbidden_patterns = [
        "std::fs",
        "std::io",
        "std::env",
        "std::time",
        "std::net",
        "std::process",
        "std::thread",
        "println!",
        "eprintln!",
    ];
    assert_no_forbidden_patterns_from(relative_dir, &forbidden_patterns);
}

fn assert_no_forbidden_patterns_from(relative_dir: &str, forbidden_patterns: &[&str]) {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let src_dir = manifest_dir.join(relative_dir);
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files);
    assert!(
        !files.is_empty(),
        "expected to find .rs files in {}",
        src_dir.display()
    );

    for file in &files {
        let content = std::fs::read_to_string(file);
        assert!(content.is_ok(), "failed to read {}", file.display());
        let Ok(content) = content else {
            return;
        };

        for pattern in forbidden_patterns {
            assert!(
                !content.contains(pattern),
                "file {} contains forbidden pattern `{pattern}`",
                file.display()
            );
        }
    }
}

#[test]
fn core_lib_does_not_contain_pub_mod_games() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib_rs = manifest_dir.join("crates/core/src/lib.rs");
    let content = std::fs::read_to_string(&lib_rs);
    assert!(content.is_ok(), "failed to read {}", lib_rs.display());
    let Ok(content) = content else {
        return;
    };

    assert!(
        !content.contains("pub mod games"),
        "crates/core/src/lib.rs must not contain `pub mod games`"
    );
}

fn read_manifest(relative: &str) -> (String, toml::Table) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let content = std::fs::read_to_string(&path);
    assert!(content.is_ok(), "failed to read {}", path.display());
    let content = content.unwrap_or_default();
    let parsed = toml::from_str::<toml::Table>(&content);
    assert!(parsed.is_ok(), "failed to parse {}", path.display());
    (content, parsed.unwrap_or_default())
}

fn declares(table: Option<&toml::Value>, dependency: &str) -> bool {
    table
        .and_then(toml::Value::as_table)
        .is_some_and(|deps| deps.contains_key(dependency))
}

#[test]
fn rusqlite_is_declared_only_by_the_root_package() {
    let (_, root) = read_manifest("Cargo.toml");
    assert!(
        declares(root.get("dependencies"), "rusqlite"),
        "the root package must depend on rusqlite"
    );
    assert!(
        declares(
            root.get("workspace").and_then(|w| w.get("dependencies")),
            "rusqlite"
        ),
        "rusqlite must be a workspace dependency"
    );

    for member in [
        "crates/audio/Cargo.toml",
        "crates/core/Cargo.toml",
        "crates/mst/Cargo.toml",
        "crates/music/Cargo.toml",
        "crates/tui/Cargo.toml",
        "xtask/Cargo.toml",
    ] {
        let (content, _) = read_manifest(member);
        assert!(
            !content.contains("rusqlite"),
            "{member} must not mention rusqlite"
        );
    }
}

fn read_source(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    let content = std::fs::read_to_string(&path);
    assert!(content.is_ok(), "failed to read {}", path.display());
    content.unwrap_or_default()
}

#[test]
fn main_installs_the_panic_hook_before_the_terminal_starts() {
    let main = read_source("src/main.rs");
    let hook = main.find("panic_hook::install(");
    let run = main.find("oxysol_tui::run(");
    assert!(hook.is_some(), "src/main.rs must install the panic hook");
    assert!(run.is_some(), "src/main.rs must call oxysol_tui::run");
    assert!(
        hook < run,
        "the panic hook must be installed before oxysol_tui::run"
    );
}

const PROJECT_PACKAGES: [&str; 9] = [
    "oxysol",
    "oxysol-audio",
    "oxysol-core",
    "oxysol-mcp",
    "oxysol-mst",
    "oxysol-music",
    "oxysol-snapshot",
    "oxysol-tui",
    "xtask",
];

fn assert_isolated_dev_package(manifest_path: &str, allowed: &[&str]) {
    assert_allowed_dependencies(manifest_path, allowed);
    let (_, parsed) = read_manifest(manifest_path);
    assert_eq!(
        parsed
            .get("package")
            .and_then(|pkg| pkg.get("publish"))
            .and_then(toml::Value::as_bool),
        Some(false),
        "{manifest_path} must set publish = false"
    );
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        for project_pkg in PROJECT_PACKAGES {
            assert!(
                !declares(parsed.get(section), project_pkg),
                "{manifest_path} [{section}] must not depend on {project_pkg}"
            );
        }
    }
}

#[test]
fn snapshot_depends_on_no_project_package_and_only_allowed_crates() {
    assert_isolated_dev_package(
        "dev/snapshot/Cargo.toml",
        &["ratatui", "resvg", "thiserror"],
    );
}

#[test]
fn mcp_depends_on_no_project_package_and_only_allowed_crates() {
    assert_isolated_dev_package(
        "dev/mcp-server/Cargo.toml",
        &[
            "base64",
            "rmcp",
            "serde",
            "serde_json",
            "tempfile",
            "thiserror",
            "tokio",
        ],
    );
}

#[test]
fn product_packages_do_not_depend_on_dev_tooling() {
    for member in [
        "crates/audio/Cargo.toml",
        "crates/core/Cargo.toml",
        "crates/mst/Cargo.toml",
        "crates/music/Cargo.toml",
        "crates/tui/Cargo.toml",
    ] {
        let (_, parsed) = read_manifest(member);
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for dep in ["oxysol-snapshot", "oxysol-mcp", "resvg"] {
                assert!(
                    !declares(parsed.get(section), dep),
                    "{member} [{section}] must not depend on {dep}"
                );
            }
        }
    }

    let (_, root) = read_manifest("Cargo.toml");
    for section in ["dev-dependencies", "build-dependencies"] {
        for dep in ["oxysol-snapshot", "oxysol-mcp"] {
            assert!(
                !declares(root.get(section), dep),
                "Cargo.toml [{section}] must not depend on {dep}"
            );
        }
    }
    for (dep, feature) in [("oxysol-snapshot", "dev-bridge"), ("oxysol-mcp", "dev-mcp")] {
        if let Some(table) = root
            .get("dependencies")
            .and_then(|deps| deps.get(dep))
            .and_then(toml::Value::as_table)
        {
            assert_eq!(
                table.get("optional").and_then(toml::Value::as_bool),
                Some(true),
                "{dep} in Cargo.toml must be optional (feature {feature} only)"
            );
        }
    }
    let (_, xtask) = read_manifest("xtask/Cargo.toml");
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        assert!(
            !declares(xtask.get(section), "oxysol-mcp"),
            "xtask/Cargo.toml [{section}] must not depend on oxysol-mcp"
        );
    }
    if let Some(snapshot) = xtask
        .get("dependencies")
        .and_then(|deps| deps.get("oxysol-snapshot"))
        .and_then(toml::Value::as_table)
    {
        assert_eq!(
            snapshot.get("optional").and_then(toml::Value::as_bool),
            Some(true),
            "oxysol-snapshot in xtask/Cargo.toml must be optional (feature art only)"
        );
    }
    let default_features = root
        .get("features")
        .and_then(|f| f.get("default"))
        .and_then(toml::Value::as_array);
    assert!(
        default_features.is_some_and(|arr| !arr.iter().any(|v| matches!(
            v.as_str(),
            Some("dev-bridge" | "dev-mcp" | "oxysol-snapshot" | "oxysol-mcp")
        ))),
        "Cargo.toml default features must not enable dev-bridge, dev-mcp, oxysol-snapshot, or oxysol-mcp"
    );
}

#[test]
fn the_binary_uses_the_console_subsystem_and_no_console_api() {
    let mut files = Vec::new();
    collect_rs_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(!files.is_empty());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for forbidden in ["windows_subsystem", "AttachConsole", "AllocConsole"] {
            assert!(
                !text.contains(forbidden),
                "{} must not mention {forbidden} (decision T-10)",
                file.display()
            );
        }
    }
}
