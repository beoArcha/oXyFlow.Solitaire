//! Shared release helpers: archive naming, file manifests, checksums,
//! target-filtered license reports, and CycloneDX SBOM generation and bundling.

mod cli;
#[cfg(test)]
mod font_tests;
#[cfg(test)]
mod install_script_tests;
#[cfg(test)]
mod installer_tests;
mod licenses;
mod name;
mod sbom;
mod sums;
#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

pub use cli::parse_command;
use name::{PackageFormat, archive_file_name, archive_files, archive_stem, package_file_name};

#[derive(Debug, thiserror::Error)]
pub enum ReleaseError {
    #[error("invalid target triple `{value}`")]
    InvalidTarget { value: String },
    #[error("invalid version or tag `{value}`")]
    InvalidVersion { value: String },
    #[error("cannot access `{path}`")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot start `{program}`")]
    Spawn {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("cannot wait for `{program}`")]
    Wait {
        program: String,
        #[source]
        source: io::Error,
    },
    #[error("`{program}` exited with code {code:?}")]
    CommandFailed { program: String, code: Option<i32> },
    #[error("`{path}` is not valid TOML")]
    TomlParse {
        path: PathBuf,
        #[source]
        source: toml_edit::TomlError,
    },
    #[error("`{path}` is not valid JSON")]
    JsonParse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("cannot serialize SBOM JSON")]
    JsonSerialize {
        #[source]
        source: serde_json::Error,
    },
    #[error("SBOM is missing expected field `{field}`")]
    MissingSbomField { field: &'static str },
    #[error("no files found to checksum in `{dir}`")]
    NoFilesToSum { dir: PathBuf },
    #[error("no `*.sbom.cdx.json` files found in `{dir}`")]
    NoSbomFiles { dir: PathBuf },
    #[error("invalid font manifest entry on line {line}: {reason}")]
    InvalidFontManifest { line: usize, reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Name {
        target: String,
        version: String,
        portable: bool,
        stem: bool,
    },
    PackageName {
        format: PackageFormat,
        target: String,
        version: String,
    },
    Files {
        target: String,
    },
    PortableMarker {
        target: String,
        out: PathBuf,
    },
    Sums {
        dir: PathBuf,
        out: Option<PathBuf>,
    },
    Licenses {
        target: String,
        no_default_features: bool,
        out: PathBuf,
    },
    Sbom {
        target: String,
        version: String,
        no_default_features: bool,
        out_dir: PathBuf,
    },
    SbomBundle {
        tag: String,
        input_dir: PathBuf,
        out: Option<PathBuf>,
        remove_sources: bool,
    },
}

pub fn run(root: &Path, command: Command) -> Result<(), ReleaseError> {
    match command {
        Command::Name {
            target,
            version,
            portable,
            stem,
        } => run_name(&target, &version, portable, stem),
        Command::PackageName {
            format,
            target,
            version,
        } => {
            println!("{}", package_file_name(format, &target, &version)?);
            Ok(())
        }
        Command::Files { target } => run_files(&target),
        Command::PortableMarker { target, out } => name::write_portable_marker(&target, &out),
        Command::Sums { dir, out } => print_path(sums::write_sums(&dir, out.as_deref())?),
        Command::Licenses {
            target,
            no_default_features,
            out,
        } => licenses::generate(root, &target, no_default_features, &out),
        Command::Sbom {
            target,
            version,
            no_default_features,
            out_dir,
        } => print_path(sbom::generate(
            root,
            &target,
            &version,
            no_default_features,
            &out_dir,
        )?),
        Command::SbomBundle {
            tag,
            input_dir,
            out,
            remove_sources,
        } => print_path(sbom::bundle(
            &tag,
            &input_dir,
            out.as_deref(),
            remove_sources,
        )?),
    }
}

fn print_path(path: PathBuf) -> Result<(), ReleaseError> {
    println!("{}", path.display());
    Ok(())
}

fn run_name(target: &str, version: &str, portable: bool, stem: bool) -> Result<(), ReleaseError> {
    let text = if stem {
        archive_stem(target, version, portable)?
    } else {
        archive_file_name(target, version, portable)?
    };
    println!("{text}");
    Ok(())
}

fn run_files(target: &str) -> Result<(), ReleaseError> {
    for (src, dst) in archive_files(target)? {
        println!("{src}\t{dst}");
    }
    Ok(())
}

pub(crate) fn run_process(cmd: &mut ProcessCommand, program: &str) -> Result<(), ReleaseError> {
    let mut child = cmd.spawn().map_err(|source| ReleaseError::Spawn {
        program: program.to_owned(),
        source,
    })?;
    let status = child.wait().map_err(|source| ReleaseError::Wait {
        program: program.to_owned(),
        source,
    })?;
    if !status.success() {
        return Err(ReleaseError::CommandFailed {
            program: program.to_owned(),
            code: status.code(),
        });
    }
    Ok(())
}

pub(crate) fn ensure_parent_dir(path: &Path) -> Result<(), ReleaseError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }
    fs::create_dir_all(parent).map_err(|source| ReleaseError::Io {
        path: parent.to_path_buf(),
        source,
    })
}

pub(crate) fn io_error(path: &Path, source: io::Error) -> ReleaseError {
    ReleaseError::Io {
        path: path.to_path_buf(),
        source,
    }
}

pub(super) fn collect_dir_files(
    dir: &Path,
    mut keep: impl FnMut(&str, &Path) -> bool,
) -> Result<Vec<(String, PathBuf)>, ReleaseError> {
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
        if keep(&name, &path) {
            files.push((name, path));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

pub(crate) struct TempPathGuard(pub(crate) PathBuf);

impl Drop for TempPathGuard {
    fn drop(&mut self) {
        let result = if self.0.is_dir() {
            fs::remove_dir_all(&self.0)
        } else {
            fs::remove_file(&self.0)
        };
        if let Err(err) = result
            && err.kind() != io::ErrorKind::NotFound
        {
            eprintln!(
                "warning: cannot remove temporary path `{}`: {err}",
                self.0.display()
            );
        }
    }
}
