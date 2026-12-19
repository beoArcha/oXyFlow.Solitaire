//! Archive naming, file lists, and portable marker content.

use std::fs;
use std::path::Path;

use super::{ReleaseError, ensure_parent_dir, io_error};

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
    ("THIRD-PARTY-LICENSES.md", "THIRD-PARTY-LICENSES.md"),
    (
        "assets/fonts/oXySolMono-Regular.ttf",
        "fonts/oXySolMono-Regular.ttf",
    ),
    ("assets/fonts/OFL.txt", "fonts/OFL.txt"),
    ("assets/fonts/NOTICE.md", "fonts/NOTICE.md"),
];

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
