//! Archive naming, file lists, and portable marker content.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::licenses::DEFAULT_OUTPUT_FILE as THIRD_PARTY_LICENSES_FILE;
use super::{ReleaseError, ensure_parent_dir, io_error};

pub const FONT_MANIFEST_PATH: &str = "packaging/fonts/fonts.tsv";
pub const FONT_MANIFEST_ARCHIVE_PATH: &str = "fonts/fonts.tsv";
pub const WINDOWS_FONT_SCRIPT: (&str, &str) = ("packaging/fonts/fonts.ps1", "fonts.ps1");
pub const UNIX_FONT_SCRIPT: (&str, &str) = ("packaging/fonts/fonts.sh", "fonts.sh");
const FONT_MANIFEST: &str = include_str!("../../../packaging/fonts/fonts.tsv");
const FONT_MANIFEST_COLUMNS: usize = 5;

const PRODUCT_SLUG: &str = "oxysol";
const WINDOWS_TRIPLE_SEGMENT: &str = "-windows-";
const WINDOWS_BINARY: &str = "oxysol.exe";
const UNIX_BINARY: &str = "oxysol";
const ZIP_EXTENSION: &str = ".zip";
const TAR_GZ_EXTENSION: &str = ".tar.gz";
const PORTABLE_SUFFIX: &str = "-portable";
const SBOMS_SUFFIX: &str = "-sboms";
const RPM_RELEASE: &str = "1";
const WINDOWS_SETUP_SUFFIX: &str = "-setup.exe";
const MACOS_PKG_EXTENSION: &str = ".pkg";
const TAG_PREFIX: char = 'v';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFormat {
    Deb,
    Rpm,
    Exe,
    Pkg,
}

impl PackageFormat {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "deb" => Some(Self::Deb),
            "rpm" => Some(Self::Rpm),
            "exe" => Some(Self::Exe),
            "pkg" => Some(Self::Pkg),
            _ => None,
        }
    }
}

const PORTABLE_MARKER_LINE_1: &str = "This copy of oXySol is portable: it keeps its database and log in the \"data\" folder next to the program.";
const PORTABLE_MARKER_LINE_2: &str = "Delete this file to use the system data folder instead.";

const SHARED_FILES: [(&str, &str); 6] = [
    ("README.md", "README.md"),
    ("LICENSE", "LICENSE"),
    (THIRD_PARTY_LICENSES_FILE, THIRD_PARTY_LICENSES_FILE),
    ("assets/fonts/OFL.txt", "fonts/OFL.txt"),
    ("assets/fonts/NOTICE.md", "fonts/NOTICE.md"),
    (FONT_MANIFEST_PATH, FONT_MANIFEST_ARCHIVE_PATH),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontEntry {
    pub file: String,
    pub family: String,
    pub registry_name: String,
    pub source: String,
    pub archive_path: String,
}

pub fn font_manifest() -> Result<Vec<FontEntry>, ReleaseError> {
    parse_font_manifest(FONT_MANIFEST)
}

pub fn parse_font_manifest(text: &str) -> Result<Vec<FontEntry>, ReleaseError> {
    let mut entries = Vec::new();
    let mut files = BTreeSet::new();
    let mut registry_names = BTreeSet::new();
    let mut archive_paths = BTreeSet::new();
    for (index, raw_line) in text.lines().enumerate() {
        let Some(entry) = parse_font_line(raw_line, index + 1)? else {
            continue;
        };
        check_unique(&mut files, &entry.file, index + 1, "duplicate file name")?;
        check_unique(
            &mut registry_names,
            &entry.registry_name,
            index + 1,
            "duplicate registry name",
        )?;
        check_unique(
            &mut archive_paths,
            &entry.archive_path,
            index + 1,
            "duplicate archive path",
        )?;
        entries.push(entry);
    }
    if entries.is_empty() {
        return Err(ReleaseError::InvalidFontManifest {
            line: 0,
            reason: "font list contains no entries".to_owned(),
        });
    }
    Ok(entries)
}

fn parse_font_line(raw_line: &str, line: usize) -> Result<Option<FontEntry>, ReleaseError> {
    let trimmed = raw_line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }
    let parts: Vec<&str> = raw_line.split('\t').collect();
    if parts.len() != FONT_MANIFEST_COLUMNS {
        return Err(ReleaseError::InvalidFontManifest {
            line,
            reason: format!("expected {FONT_MANIFEST_COLUMNS} tab-separated columns"),
        });
    }
    if parts.iter().any(|part| part.trim().is_empty()) {
        return Err(ReleaseError::InvalidFontManifest {
            line,
            reason: "empty column in font list".to_owned(),
        });
    }
    let file = parts[0];
    if !is_safe_file_name(file) {
        return Err(ReleaseError::InvalidFontManifest {
            line,
            reason: format!("invalid font file name `{file}`"),
        });
    }
    Ok(Some(FontEntry {
        file: file.to_owned(),
        family: parts[1].to_owned(),
        registry_name: parts[2].to_owned(),
        source: parts[3].to_owned(),
        archive_path: parts[4].to_owned(),
    }))
}

fn check_unique(
    seen: &mut BTreeSet<String>,
    value: &str,
    line: usize,
    reason: &str,
) -> Result<(), ReleaseError> {
    if seen.insert(value.to_owned()) {
        Ok(())
    } else {
        Err(ReleaseError::InvalidFontManifest {
            line,
            reason: format!("{reason} `{value}`"),
        })
    }
}

fn is_safe_file_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':']) && !name.contains("..")
}

pub fn is_windows_target(target: &str) -> bool {
    target.contains(WINDOWS_TRIPLE_SEGMENT)
}

pub fn normalize_tag(version: &str) -> Result<String, ReleaseError> {
    let clean = strip_tag_prefix(version)?;
    Ok(format!("{TAG_PREFIX}{clean}"))
}

pub fn strip_tag_prefix(tag: &str) -> Result<String, ReleaseError> {
    let trimmed = tag.trim();
    let without_prefix = trimmed.strip_prefix(TAG_PREFIX).unwrap_or(trimmed);
    if !is_valid_token(without_prefix) {
        return Err(ReleaseError::InvalidVersion {
            value: tag.to_owned(),
        });
    }
    Ok(without_prefix.to_owned())
}

pub fn archive_stem(target: &str, version: &str, portable: bool) -> Result<String, ReleaseError> {
    validate_target(target)?;
    let tag = normalize_tag(version)?;
    let suffix = if portable { PORTABLE_SUFFIX } else { "" };
    Ok(format!("{PRODUCT_SLUG}-{tag}-{target}{suffix}"))
}

pub fn archive_file_name(
    target: &str,
    version: &str,
    portable: bool,
) -> Result<String, ReleaseError> {
    let stem = archive_stem(target, version, portable)?;
    let ext = if is_windows_target(target) {
        ZIP_EXTENSION
    } else {
        TAR_GZ_EXTENSION
    };
    Ok(format!("{stem}{ext}"))
}

pub fn sbom_file_stem(target: &str, version: &str) -> Result<String, ReleaseError> {
    validate_target(target)?;
    let tag = normalize_tag(version)?;
    Ok(format!("{PRODUCT_SLUG}-{tag}-{target}.sbom.cdx"))
}

pub fn sbom_bundle_stem(tag: &str) -> Result<String, ReleaseError> {
    let normalized = normalize_tag(tag)?;
    Ok(format!("{PRODUCT_SLUG}-{normalized}{SBOMS_SUFFIX}"))
}

pub fn sbom_bundle_file_name(tag: &str) -> Result<String, ReleaseError> {
    let stem = sbom_bundle_stem(tag)?;
    Ok(format!("{stem}{TAR_GZ_EXTENSION}"))
}

pub fn package_arch(format: PackageFormat, target: &str) -> Result<&'static str, ReleaseError> {
    match (format, target) {
        (PackageFormat::Deb, "x86_64-unknown-linux-gnu") => Ok("amd64"),
        (PackageFormat::Deb, "aarch64-unknown-linux-gnu") => Ok("arm64"),
        (PackageFormat::Rpm, "x86_64-unknown-linux-gnu") => Ok("x86_64"),
        (PackageFormat::Rpm, "aarch64-unknown-linux-gnu") => Ok("aarch64"),
        (PackageFormat::Exe, "x86_64-pc-windows-msvc") => Ok("windows-x64"),
        (PackageFormat::Exe, "aarch64-pc-windows-msvc") => Ok("windows-arm64"),
        (PackageFormat::Pkg, "aarch64-apple-darwin") => Ok("macos-arm64"),
        _ => Err(ReleaseError::InvalidTarget {
            value: target.to_owned(),
        }),
    }
}

pub fn package_file_name(
    format: PackageFormat,
    target: &str,
    version: &str,
) -> Result<String, ReleaseError> {
    let arch = package_arch(format, target)?;
    Ok(match format {
        PackageFormat::Deb => {
            let clean = strip_tag_prefix(version)?;
            format!("{PRODUCT_SLUG}_{clean}_{arch}.deb")
        }
        PackageFormat::Rpm => {
            let clean = strip_tag_prefix(version)?;
            format!("{PRODUCT_SLUG}-{clean}-{RPM_RELEASE}.{arch}.rpm")
        }
        PackageFormat::Exe => {
            let tag = normalize_tag(version)?;
            format!("{PRODUCT_SLUG}-{tag}-{arch}{WINDOWS_SETUP_SUFFIX}")
        }
        PackageFormat::Pkg => {
            let tag = normalize_tag(version)?;
            format!("{PRODUCT_SLUG}-{tag}-{arch}{MACOS_PKG_EXTENSION}")
        }
    })
}

pub fn archive_files(target: &str) -> Result<Vec<(String, String)>, ReleaseError> {
    validate_target(target)?;
    let binary = if is_windows_target(target) {
        WINDOWS_BINARY
    } else {
        UNIX_BINARY
    };
    let mut files = vec![(
        format!("target/{target}/release/{binary}"),
        binary.to_owned(),
    )];
    for (src, dst) in SHARED_FILES {
        files.push((src.to_owned(), dst.to_owned()));
    }
    for font in font_manifest()? {
        files.push((font.source, font.archive_path));
    }
    let (script_src, script_dst) = if is_windows_target(target) {
        WINDOWS_FONT_SCRIPT
    } else {
        UNIX_FONT_SCRIPT
    };
    files.push((script_src.to_owned(), script_dst.to_owned()));
    Ok(files)
}

pub fn portable_marker_text(target: &str) -> String {
    let ending = if is_windows_target(target) {
        "\r\n"
    } else {
        "\n"
    };
    format!("{PORTABLE_MARKER_LINE_1}{ending}{PORTABLE_MARKER_LINE_2}{ending}")
}

pub fn write_portable_marker(target: &str, out: &Path) -> Result<(), ReleaseError> {
    validate_target(target)?;
    ensure_parent_dir(out)?;
    fs::write(out, portable_marker_text(target)).map_err(|source| io_error(out, source))
}

pub(crate) fn validate_target(target: &str) -> Result<(), ReleaseError> {
    if !is_valid_token(target) {
        return Err(ReleaseError::InvalidTarget {
            value: target.to_owned(),
        });
    }
    Ok(())
}

fn is_valid_token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'+'))
}
