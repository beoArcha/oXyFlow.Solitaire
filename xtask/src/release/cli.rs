//! Flag parsing for `cargo xtask release` subcommands.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::Command;
use super::licenses::DEFAULT_OUTPUT_FILE;
use super::name::PackageFormat;
use super::sbom::DEFAULT_OUT_DIR;

const FLAG_DIR: &str = "--dir";
const FLAG_FORMAT: &str = "--format";
const FLAG_IN: &str = "--in";
const FLAG_NO_DEFAULT_FEATURES: &str = "--no-default-features";
const FLAG_OUT: &str = "--out";
const FLAG_OUT_DIR: &str = "--out-dir";
const FLAG_PORTABLE: &str = "--portable";
const FLAG_REMOVE_SOURCES: &str = "--remove-sources";
const FLAG_STEM: &str = "--stem";
const FLAG_TAG: &str = "--tag";
const FLAG_TARGET: &str = "--target";
const FLAG_VERSION: &str = "--version";

struct ParsedArgs {
    values: BTreeMap<String, String>,
    flags: Vec<String>,
}

impl ParsedArgs {
    fn parse(args: &[String], value_keys: &[&str], bool_keys: &[&str]) -> Option<Self> {
        let mut values = BTreeMap::new();
        let mut flags = Vec::new();
        let mut index = 0;
        while index < args.len() {
            let token = args.get(index)?.as_str();
            if value_keys.contains(&token) {
                let value = args.get(index + 1)?;
                values.insert(token.to_owned(), value.clone());
                index += 2;
            } else if bool_keys.contains(&token) {
                flags.push(token.to_owned());
                index += 1;
            } else {
                return None;
            }
        }
        Some(Self { values, flags })
    }

    fn value(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }

    fn path_or(&self, key: &str, default: &str) -> PathBuf {
        self.values
            .get(key)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(default))
    }

    fn has(&self, key: &str) -> bool {
        self.flags.iter().any(|flag| flag == key)
    }
}

pub fn parse_command(flags: &[String]) -> Option<Command> {
    let (sub, rest) = flags.split_first()?;
    match sub.as_str() {
        "name" => parse_name(rest),
        "package-name" => parse_package_name(rest),
        "files" => parse_files(rest),
        "portable-marker" => parse_portable_marker(rest),
        "sums" => parse_sums(rest),
        "licenses" => parse_licenses(rest),
        "sbom" => parse_sbom(rest),
        "sbom-bundle" => parse_sbom_bundle(rest),
        _ => None,
    }
}

fn parse_name(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(
        args,
        &[FLAG_TARGET, FLAG_VERSION],
        &[FLAG_PORTABLE, FLAG_STEM],
    )?;
    Some(Command::Name {
        target: parsed.value(FLAG_TARGET)?,
        version: parsed.value(FLAG_VERSION)?,
        portable: parsed.has(FLAG_PORTABLE),
        stem: parsed.has(FLAG_STEM),
    })
}

fn parse_package_name(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &[FLAG_FORMAT, FLAG_TARGET, FLAG_VERSION], &[])?;
    let format = PackageFormat::parse(&parsed.value(FLAG_FORMAT)?)?;
    Some(Command::PackageName {
        format,
        target: parsed.value(FLAG_TARGET)?,
        version: parsed.value(FLAG_VERSION)?,
    })
}

fn parse_files(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &[FLAG_TARGET], &[])?;
    Some(Command::Files {
        target: parsed.value(FLAG_TARGET)?,
    })
}

fn parse_portable_marker(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &[FLAG_TARGET, FLAG_OUT], &[])?;
    Some(Command::PortableMarker {
        target: parsed.value(FLAG_TARGET)?,
        out: PathBuf::from(parsed.value(FLAG_OUT)?),
    })
}

fn parse_sums(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &[FLAG_DIR, FLAG_OUT], &[])?;
    Some(Command::Sums {
        dir: PathBuf::from(parsed.value(FLAG_DIR)?),
        out: parsed.value(FLAG_OUT).map(PathBuf::from),
    })
}

fn parse_licenses(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &[FLAG_TARGET, FLAG_OUT], &[FLAG_NO_DEFAULT_FEATURES])?;
    Some(Command::Licenses {
        target: parsed.value(FLAG_TARGET)?,
        no_default_features: parsed.has(FLAG_NO_DEFAULT_FEATURES),
        out: parsed.path_or(FLAG_OUT, DEFAULT_OUTPUT_FILE),
    })
}

fn parse_sbom(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(
        args,
        &[FLAG_TARGET, FLAG_VERSION, FLAG_OUT_DIR],
        &[FLAG_NO_DEFAULT_FEATURES],
    )?;
    Some(Command::Sbom {
        target: parsed.value(FLAG_TARGET)?,
        version: parsed.value(FLAG_VERSION)?,
        no_default_features: parsed.has(FLAG_NO_DEFAULT_FEATURES),
        out_dir: parsed.path_or(FLAG_OUT_DIR, DEFAULT_OUT_DIR),
    })
}

fn parse_sbom_bundle(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &[FLAG_TAG, FLAG_IN, FLAG_OUT], &[FLAG_REMOVE_SOURCES])?;
    Some(Command::SbomBundle {
        tag: parsed.value(FLAG_TAG)?,
        input_dir: PathBuf::from(parsed.value(FLAG_IN)?),
        out: parsed.value(FLAG_OUT).map(PathBuf::from),
        remove_sources: parsed.has(FLAG_REMOVE_SOURCES),
    })
}
