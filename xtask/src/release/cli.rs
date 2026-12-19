//! Flag parsing for `cargo xtask release` subcommands.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::Command;
use super::licenses::DEFAULT_OUTPUT_FILE;
use super::name::PackageFormat;
use super::sbom::DEFAULT_OUT_DIR;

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
    let parsed = ParsedArgs::parse(args, &["--target", "--version"], &["--portable", "--stem"])?;
    Some(Command::Name {
        target: parsed.value("--target")?,
        version: parsed.value("--version")?,
        portable: parsed.has("--portable"),
        stem: parsed.has("--stem"),
    })
}

fn parse_package_name(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &["--format", "--target", "--version"], &[])?;
    let format = PackageFormat::parse(&parsed.value("--format")?)?;
    Some(Command::PackageName {
        format,
        target: parsed.value("--target")?,
        version: parsed.value("--version")?,
    })
}

fn parse_files(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &["--target"], &[])?;
    Some(Command::Files {
        target: parsed.value("--target")?,
    })
}

fn parse_portable_marker(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &["--target", "--out"], &[])?;
    Some(Command::PortableMarker {
        target: parsed.value("--target")?,
        out: PathBuf::from(parsed.value("--out")?),
    })
}

fn parse_sums(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &["--dir", "--out"], &[])?;
    Some(Command::Sums {
        dir: PathBuf::from(parsed.value("--dir")?),
        out: parsed.value("--out").map(PathBuf::from),
    })
}

fn parse_licenses(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &["--target", "--out"], &["--no-default-features"])?;
    Some(Command::Licenses {
        target: parsed.value("--target")?,
        no_default_features: parsed.has("--no-default-features"),
        out: parsed.path_or("--out", DEFAULT_OUTPUT_FILE),
    })
}

fn parse_sbom(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(
        args,
        &["--target", "--version", "--out-dir"],
        &["--no-default-features"],
    )?;
    Some(Command::Sbom {
        target: parsed.value("--target")?,
        version: parsed.value("--version")?,
        no_default_features: parsed.has("--no-default-features"),
        out_dir: parsed.path_or("--out-dir", DEFAULT_OUT_DIR),
    })
}

fn parse_sbom_bundle(args: &[String]) -> Option<Command> {
    let parsed = ParsedArgs::parse(args, &["--tag", "--in", "--out"], &["--remove-sources"])?;
    Some(Command::SbomBundle {
        tag: parsed.value("--tag")?,
        input_dir: PathBuf::from(parsed.value("--in")?),
        out: parsed.value("--out").map(PathBuf::from),
        remove_sources: parsed.has("--remove-sources"),
    })
}
