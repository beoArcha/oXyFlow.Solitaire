//! Unit tests for the `release` subcommands.

use std::fs;
use std::path::PathBuf;
use std::process::Command as ProcessCommand;

use serde_json::Value;

use super::licenses::single_target_config;
use super::name::{
    PackageFormat, archive_file_name, archive_files, archive_stem, normalize_tag,
    package_file_name, portable_marker_text, sbom_bundle_file_name, sbom_bundle_stem,
    sbom_file_stem, strip_tag_prefix,
};
use super::sbom::{bundle, stamp_sbom_version};
use super::sums::{compute_sums, sha256_hex, write_sums};
use super::{Command, ReleaseError, TempPathGuard, parse_command};

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn temp_dir(label: &str) -> TempPathGuard {
    let dir = std::env::temp_dir().join(format!(
        "oxysol-release-test-{label}-{}",
        std::process::id()
    ));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("clear temp dir");
    }
    fs::create_dir_all(&dir).expect("create temp dir");
    TempPathGuard(dir)
}

#[test]
fn archive_names_match_target_conventions() {
    assert_eq!(
        archive_file_name("x86_64-pc-windows-msvc", "v0.7.269", false).ok(),
        Some("oxysol-v0.7.269-x86_64-pc-windows-msvc.zip".to_owned())
    );
    assert_eq!(
        archive_file_name("x86_64-pc-windows-msvc", "0.7.269", true).ok(),
        Some("oxysol-v0.7.269-x86_64-pc-windows-msvc-portable.zip".to_owned())
    );
    assert_eq!(
        archive_file_name("x86_64-unknown-linux-musl", "v0.7.269", false).ok(),
        Some("oxysol-v0.7.269-x86_64-unknown-linux-musl.tar.gz".to_owned())
    );
    assert_eq!(
        archive_file_name("aarch64-apple-darwin", "v0.7.269", true).ok(),
        Some("oxysol-v0.7.269-aarch64-apple-darwin-portable.tar.gz".to_owned())
    );
    assert_eq!(
        archive_stem("aarch64-unknown-linux-musl", "v0.7.269", true).ok(),
        Some("oxysol-v0.7.269-aarch64-unknown-linux-musl-portable".to_owned())
    );
    assert_eq!(
        sbom_file_stem("aarch64-apple-darwin", "0.7.269").ok(),
        Some("oxysol-v0.7.269-aarch64-apple-darwin.sbom.cdx".to_owned())
    );
    assert_eq!(
        sbom_bundle_stem("0.7.269").ok(),
        Some("oxysol-v0.7.269-sboms".to_owned())
    );
    assert_eq!(
        sbom_bundle_file_name("v0.7.269").ok(),
        Some("oxysol-v0.7.269-sboms.tar.gz".to_owned())
    );
}

#[test]
fn non_released_portable_targets_match_conventions() {
    assert_eq!(
        archive_file_name("x86_64-apple-darwin", "v0.8.13", true).ok(),
        Some("oxysol-v0.8.13-x86_64-apple-darwin-portable.tar.gz".to_owned())
    );
    assert_eq!(
        archive_file_name("i686-pc-windows-msvc", "v0.8.13", true).ok(),
        Some("oxysol-v0.8.13-i686-pc-windows-msvc-portable.zip".to_owned())
    );
    assert_eq!(
        archive_file_name("x86_64-unknown-freebsd", "v0.8.13", true).ok(),
        Some("oxysol-v0.8.13-x86_64-unknown-freebsd-portable.tar.gz".to_owned())
    );

    let win32 = archive_files("i686-pc-windows-msvc").expect("win32 files");
    assert_eq!(
        win32[0],
        (
            "target/i686-pc-windows-msvc/release/oxysol.exe".to_owned(),
            "oxysol.exe".to_owned()
        )
    );
    assert!(portable_marker_text("i686-pc-windows-msvc").ends_with("\r\n"));

    let mac_intel = archive_files("x86_64-apple-darwin").expect("mac intel files");
    assert_eq!(mac_intel[0].1, "oxysol");
    assert!(!portable_marker_text("x86_64-apple-darwin").contains('\r'));

    let freebsd = archive_files("x86_64-unknown-freebsd").expect("freebsd files");
    assert_eq!(freebsd[0].1, "oxysol");
    assert!(!portable_marker_text("x86_64-unknown-freebsd").contains('\r'));
}

#[test]
fn invalid_targets_and_versions_are_rejected() {
    assert!(matches!(
        archive_file_name("", "v0.7.269", false),
        Err(ReleaseError::InvalidTarget { .. })
    ));
    assert!(matches!(
        archive_file_name("bad/target", "v0.7.269", false),
        Err(ReleaseError::InvalidTarget { .. })
    ));
    assert!(matches!(
        normalize_tag(""),
        Err(ReleaseError::InvalidVersion { .. })
    ));
    assert!(matches!(
        strip_tag_prefix("v"),
        Err(ReleaseError::InvalidVersion { .. })
    ));
    assert!(matches!(
        normalize_tag("v0.7 1"),
        Err(ReleaseError::InvalidVersion { .. })
    ));
}

#[test]
fn archive_files_list_binary_docs_and_fonts() {
    let fonts = super::name::font_manifest().expect("embedded manifest");
    assert!(fonts.len() >= 2);
    let expected_len = 1 + 6 + fonts.len() + 1;

    let win = archive_files("x86_64-pc-windows-msvc").expect("windows files");
    assert_eq!(win.len(), expected_len);
    assert_eq!(
        win[0],
        (
            "target/x86_64-pc-windows-msvc/release/oxysol.exe".to_owned(),
            "oxysol.exe".to_owned()
        )
    );
    for expected in [
        ("LICENSE", "LICENSE"),
        ("assets/fonts/OFL.txt", "fonts/OFL.txt"),
        ("assets/fonts/NOTICE.md", "fonts/NOTICE.md"),
        ("packaging/fonts/fonts.tsv", "fonts/fonts.tsv"),
        ("packaging/fonts/fonts.ps1", "fonts.ps1"),
    ] {
        assert!(
            win.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "missing windows archive entry {expected:?}"
        );
    }
    for font in &fonts {
        assert!(
            win.contains(&(font.source.clone(), font.archive_path.clone())),
            "missing windows archive font {}",
            font.file
        );
    }

    let unix = archive_files("aarch64-apple-darwin").expect("unix files");
    assert_eq!(unix.len(), expected_len);
    assert_eq!(
        unix[0],
        (
            "target/aarch64-apple-darwin/release/oxysol".to_owned(),
            "oxysol".to_owned()
        )
    );
    for expected in [
        ("LICENSE", "LICENSE"),
        ("assets/fonts/OFL.txt", "fonts/OFL.txt"),
        ("assets/fonts/NOTICE.md", "fonts/NOTICE.md"),
        ("packaging/fonts/fonts.tsv", "fonts/fonts.tsv"),
        ("packaging/fonts/fonts.sh", "fonts.sh"),
    ] {
        assert!(
            unix.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "missing unix archive entry {expected:?}"
        );
    }
    for font in &fonts {
        assert!(
            unix.contains(&(font.source.clone(), font.archive_path.clone())),
            "missing unix archive font {}",
            font.file
        );
    }
}

#[test]
fn portable_marker_uses_crlf_on_windows_and_lf_on_unix() {
    let win = portable_marker_text("x86_64-pc-windows-msvc");
    assert!(win.ends_with("\r\n"));
    assert_eq!(win.matches("\r\n").count(), 2);

    let unix = portable_marker_text("x86_64-unknown-linux-musl");
    assert!(!unix.contains('\r'));
    assert_eq!(unix.matches('\n').count(), 2);
}

#[test]
fn sums_are_sorted_exclude_checksum_file_and_match_known_digest() {
    let guard = temp_dir("sums");
    let dir = &guard.0;
    fs::write(dir.join("b.txt"), b"abc").expect("write b");
    fs::write(dir.join("a.txt"), b"").expect("write a");
    fs::write(dir.join("SHA256SUMS"), b"old").expect("write sums");
    fs::create_dir_all(dir.join("nested")).expect("create nested");
    fs::write(dir.join("nested").join("ignored.txt"), b"x").expect("write nested");

    let expected_empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let expected_abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(sha256_hex(b""), expected_empty);
    assert_eq!(sha256_hex(b"abc"), expected_abc);

    let written = write_sums(dir, None).expect("write sums");
    let content = fs::read_to_string(&written).expect("read sums");
    assert_eq!(
        content,
        format!("{expected_empty}  a.txt\n{expected_abc}  b.txt\n")
    );
}

#[test]
fn sums_fails_for_empty_directory() {
    let guard = temp_dir("sums-empty");
    assert!(matches!(
        compute_sums(&guard.0, None),
        Err(ReleaseError::NoFilesToSum { .. })
    ));
}

#[test]
fn single_target_config_replaces_targets_and_preserves_other_keys() {
    let input = r#"accepted = ["MIT", "Apache-2.0"]
targets = [
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-musl",
]
ignore-build-dependencies = true
private = { ignore = true }
"#;
    let out = single_target_config(input, "aarch64-apple-darwin").expect("filter config");
    let parsed: toml::Table = out.parse().expect("parse filtered config");
    assert_eq!(
        parsed
            .get("targets")
            .and_then(toml::Value::as_array)
            .map(Vec::as_slice),
        Some([toml::Value::String("aarch64-apple-darwin".to_owned())].as_slice())
    );
    assert_eq!(
        parsed
            .get("ignore-build-dependencies")
            .and_then(toml::Value::as_bool),
        Some(true)
    );
    assert!(parsed.contains_key("accepted"));
    assert!(parsed.contains_key("private"));
}

#[test]
fn single_target_config_rejects_invalid_toml() {
    assert!(matches!(
        single_target_config("targets = [", "x86_64-pc-windows-msvc"),
        Err(ReleaseError::TomlParse { .. })
    ));
}

#[test]
fn stamp_sbom_updates_workspace_components_and_leaves_third_party_intact() {
    let fixture = r#"{
  "bomFormat": "CycloneDX",
  "specVersion": "1.5",
  "metadata": {
    "component": {
      "type": "application",
      "bom-ref": "path+file:///repo#oxysol@0.7.0",
      "name": "oxysol",
      "version": "0.7.0",
      "purl": "pkg:cargo/oxysol@0.7.0?download_url=file://.",
      "components": [
        {
          "type": "application",
          "bom-ref": "path+file:///repo#oxysol@0.7.0 bin-target-0",
          "name": "oxysol",
          "version": "0.7.0",
          "purl": "pkg:cargo/oxysol@0.7.0?download_url=file://.#src/main.rs"
        }
      ]
    }
  },
  "components": [
    {
      "type": "library",
      "bom-ref": "path+file:///repo/crates/core#oxysol-core@0.7.0",
      "name": "oxysol-core",
      "version": "0.7.0",
      "purl": "pkg:cargo/oxysol-core@0.7.0?download_url=file://crates/core"
    },
    {
      "type": "library",
      "bom-ref": "registry+https://github.com/rust-lang/crates.io-index#some-dep@0.7.0",
      "name": "some-dep",
      "version": "0.7.0",
      "purl": "pkg:cargo/some-dep@0.7.0"
    }
  ],
  "dependencies": [
    {
      "ref": "path+file:///repo#oxysol@0.7.0",
      "dependsOn": [
        "path+file:///repo/crates/core#oxysol-core@0.7.0",
        "registry+https://github.com/rust-lang/crates.io-index#some-dep@0.7.0"
      ]
    },
    {
      "ref": "path+file:///repo#oxysol@0.7.0 bin-target-0",
      "dependsOn": []
    }
  ]
}"#;
    let stamped = stamp_sbom_version(fixture, "v0.7.270").expect("stamp sbom");
    let parsed: Value = serde_json::from_str(&stamped).expect("parse stamped");

    let root = &parsed["metadata"]["component"];
    assert_eq!(root["version"], "0.7.270");
    assert_eq!(root["bom-ref"], "path+file:///repo#oxysol@0.7.270");
    assert_eq!(
        root["purl"],
        "pkg:cargo/oxysol@0.7.270?download_url=file://."
    );
    assert_eq!(root["components"][0]["version"], "0.7.270");
    assert_eq!(
        root["components"][0]["bom-ref"],
        "path+file:///repo#oxysol@0.7.270 bin-target-0"
    );
    assert_eq!(parsed["components"][0]["version"], "0.7.270");
    assert_eq!(parsed["components"][1]["version"], "0.7.0");
    assert_eq!(parsed["components"][1]["purl"], "pkg:cargo/some-dep@0.7.0");
    assert_eq!(
        parsed["dependencies"][0]["ref"],
        "path+file:///repo#oxysol@0.7.270"
    );
    assert_eq!(
        parsed["dependencies"][0]["dependsOn"][0],
        "path+file:///repo/crates/core#oxysol-core@0.7.270"
    );
    assert_eq!(
        parsed["dependencies"][0]["dependsOn"][1],
        "registry+https://github.com/rust-lang/crates.io-index#some-dep@0.7.0"
    );
    assert_eq!(
        parsed["dependencies"][1]["ref"],
        "path+file:///repo#oxysol@0.7.270 bin-target-0"
    );
}

#[test]
fn stamp_sbom_rejects_invalid_json_and_missing_metadata() {
    assert!(matches!(
        stamp_sbom_version("{", "v0.7.270"),
        Err(ReleaseError::JsonParse { .. })
    ));
    assert!(matches!(
        stamp_sbom_version("{}", "v0.7.270"),
        Err(ReleaseError::MissingSbomField { .. })
    ));
}

#[test]
fn bundle_packs_sboms_under_single_top_level_folder_and_removes_sources() {
    let guard = temp_dir("bundle");
    let dir = &guard.0;
    let first = "oxysol-v0.7.270-aarch64-apple-darwin.sbom.cdx.json";
    let second = "oxysol-v0.7.270-x86_64-pc-windows-msvc.sbom.cdx.json";
    fs::write(dir.join(second), b"{}").expect("write second");
    fs::write(dir.join(first), b"{}").expect("write first");
    fs::write(dir.join("unrelated.txt"), b"keep").expect("write unrelated");

    let archive = bundle("v0.7.270", dir, None, true).expect("bundle sboms");
    assert_eq!(
        archive.file_name().and_then(|name| name.to_str()),
        Some("oxysol-v0.7.270-sboms.tar.gz")
    );
    assert!(!dir.join(first).exists());
    assert!(!dir.join(second).exists());
    assert!(dir.join("unrelated.txt").exists());

    let output = ProcessCommand::new("tar")
        .arg("-tzf")
        .arg(&archive)
        .output()
        .expect("list archive");
    assert!(output.status.success());
    let listing = String::from_utf8_lossy(&output.stdout);
    let mut entries: Vec<&str> = listing.lines().filter(|line| !line.is_empty()).collect();
    entries.sort();
    assert!(entries.contains(&format!("oxysol-v0.7.270-sboms/{first}").as_str()));
    assert!(entries.contains(&format!("oxysol-v0.7.270-sboms/{second}").as_str()));
}

#[test]
fn bundle_fails_when_no_sboms_exist() {
    let guard = temp_dir("bundle-empty");
    assert!(matches!(
        bundle("v0.7.270", &guard.0, None, false),
        Err(ReleaseError::NoSbomFiles { .. })
    ));
}

#[test]
fn parse_command_recognizes_all_release_subcommands() {
    assert_eq!(
        parse_command(&words(&[
            "name",
            "--target",
            "x86_64-pc-windows-msvc",
            "--version",
            "v0.7.270",
            "--portable",
            "--stem"
        ])),
        Some(Command::Name {
            target: "x86_64-pc-windows-msvc".to_owned(),
            version: "v0.7.270".to_owned(),
            portable: true,
            stem: true,
        })
    );
    assert_eq!(
        parse_command(&words(&["files", "--target", "aarch64-apple-darwin"])),
        Some(Command::Files {
            target: "aarch64-apple-darwin".to_owned(),
        })
    );
    assert_eq!(
        parse_command(&words(&[
            "portable-marker",
            "--target",
            "x86_64-unknown-linux-musl",
            "--out",
            "dist/oxysol.portable"
        ])),
        Some(Command::PortableMarker {
            target: "x86_64-unknown-linux-musl".to_owned(),
            out: PathBuf::from("dist/oxysol.portable"),
        })
    );
    assert_eq!(
        parse_command(&words(&["sums", "--dir", "release"])),
        Some(Command::Sums {
            dir: PathBuf::from("release"),
            out: None,
        })
    );
    assert_eq!(
        parse_command(&words(&[
            "licenses",
            "--target",
            "x86_64-unknown-linux-musl",
            "--no-default-features",
            "--out",
            "dist/THIRD-PARTY-LICENSES.md"
        ])),
        Some(Command::Licenses {
            target: "x86_64-unknown-linux-musl".to_owned(),
            no_default_features: true,
            out: PathBuf::from("dist/THIRD-PARTY-LICENSES.md"),
        })
    );
    assert_eq!(
        parse_command(&words(&[
            "sbom",
            "--target",
            "x86_64-pc-windows-msvc",
            "--version",
            "v0.7.270"
        ])),
        Some(Command::Sbom {
            target: "x86_64-pc-windows-msvc".to_owned(),
            version: "v0.7.270".to_owned(),
            no_default_features: false,
            out_dir: PathBuf::from("dist"),
        })
    );
    assert_eq!(
        parse_command(&words(&[
            "sbom-bundle",
            "--tag",
            "v0.7.270",
            "--in",
            "release",
            "--remove-sources"
        ])),
        Some(Command::SbomBundle {
            tag: "v0.7.270".to_owned(),
            input_dir: PathBuf::from("release"),
            out: None,
            remove_sources: true,
        })
    );
    assert_eq!(parse_command(&words(&["unknown"])), None);
    assert_eq!(parse_command(&words(&["name", "--target", "x"])), None);
    assert_eq!(parse_command(&words(&[])), None);
    assert_eq!(
        parse_command(&words(&[
            "package-name",
            "--format",
            "deb",
            "--target",
            "x86_64-unknown-linux-gnu",
            "--version",
            "v0.8.12"
        ])),
        Some(Command::PackageName {
            format: PackageFormat::Deb,
            target: "x86_64-unknown-linux-gnu".to_owned(),
            version: "v0.8.12".to_owned(),
        })
    );
    assert_eq!(
        parse_command(&words(&[
            "package-name",
            "--format",
            "apk",
            "--target",
            "x86_64-unknown-linux-gnu",
            "--version",
            "v0.8.12"
        ])),
        None
    );
}

#[test]
fn package_names_strip_v_and_map_linux_arches() {
    assert_eq!(
        package_file_name(PackageFormat::Deb, "x86_64-unknown-linux-gnu", "v0.8.12").ok(),
        Some("oxysol_0.8.12_amd64.deb".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Deb, "aarch64-unknown-linux-gnu", "0.8.12").ok(),
        Some("oxysol_0.8.12_arm64.deb".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Rpm, "x86_64-unknown-linux-gnu", "v0.8.12").ok(),
        Some("oxysol-0.8.12-1.x86_64.rpm".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Rpm, "aarch64-unknown-linux-gnu", "0.8.12").ok(),
        Some("oxysol-0.8.12-1.aarch64.rpm".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Exe, "x86_64-pc-windows-msvc", "v0.8.20").ok(),
        Some("oxysol-v0.8.20-windows-x64-setup.exe".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Exe, "aarch64-pc-windows-msvc", "0.8.20").ok(),
        Some("oxysol-v0.8.20-windows-arm64-setup.exe".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Pkg, "aarch64-apple-darwin", "v0.8.25").ok(),
        Some("oxysol-v0.8.25-macos-arm64.pkg".to_owned())
    );
    assert_eq!(
        package_file_name(PackageFormat::Pkg, "aarch64-apple-darwin", "0.8.25").ok(),
        Some("oxysol-v0.8.25-macos-arm64.pkg".to_owned())
    );
    assert!(matches!(
        package_file_name(PackageFormat::Pkg, "x86_64-apple-darwin", "v0.8.25"),
        Err(ReleaseError::InvalidTarget { .. })
    ));
    assert!(matches!(
        package_file_name(PackageFormat::Exe, "x86_64-unknown-linux-gnu", "v0.8.20"),
        Err(ReleaseError::InvalidTarget { .. })
    ));
    assert!(matches!(
        package_file_name(PackageFormat::Deb, "x86_64-unknown-linux-musl", "v0.8.12"),
        Err(ReleaseError::InvalidTarget { .. })
    ));
    assert!(matches!(
        package_file_name(PackageFormat::Rpm, "x86_64-pc-windows-msvc", "v0.8.12"),
        Err(ReleaseError::InvalidTarget { .. })
    ));
}
