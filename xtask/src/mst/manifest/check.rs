//! Manifest TOML parsing and verification against `.mst` sheets and `.mid` files.

use std::collections::{BTreeMap, BTreeSet};

use super::super::error::Diagnostic;
use super::{AUDIO_PREFIX, MANIFEST_REL_PATH, MANIFEST_VERSION, SoundEntry};

pub(in crate::mst) struct ManifestCheckInput<'a> {
    pub disk_text: Option<&'a str>,
    pub fresh_text: &'a str,
    pub expected_entries: &'a BTreeMap<String, SoundEntry>,
    pub mst_by_mid_rel: &'a BTreeMap<String, String>,
    pub disk_mid_hashes: &'a BTreeMap<String, String>,
}

struct ParsedManifest {
    valid_header: bool,
    entries: Vec<SoundEntry>,
}

pub(in crate::mst) fn check_manifest(
    input: &ManifestCheckInput<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeSet<String> {
    let Some(disk_text) = input.disk_text else {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!("missing `{MANIFEST_REL_PATH}`; run `cargo xtask mst build`"),
        ));
        return BTreeSet::new();
    };
    let Some(parsed) = parse_manifest(disk_text, diagnostics) else {
        return BTreeSet::new();
    };
    let mut seen_files = BTreeSet::new();
    let mut has_issue = !parsed.valid_header;

    for entry in &parsed.entries {
        if validate_entry(entry, input, &mut seen_files, diagnostics) {
            has_issue = true;
        }
    }
    for file in input.expected_entries.keys() {
        if !seen_files.contains(file) {
            diagnostics.push(Diagnostic::new(
                MANIFEST_REL_PATH,
                1,
                1,
                format!("missing manifest entry for `{file}`; run `cargo xtask mst build`"),
            ));
            has_issue = true;
        }
    }
    if !has_issue
        && input.expected_entries.len() == input.mst_by_mid_rel.len()
        && disk_text.replace("\r\n", "\n") != input.fresh_text
    {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!("manifest does not match freshly generated `{MANIFEST_REL_PATH}`; run `cargo xtask mst build`"),
        ));
    }
    seen_files
}

fn validate_entry(
    entry: &SoundEntry,
    input: &ManifestCheckInput<'_>,
    seen_files: &mut BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let mut has_issue = false;
    if !seen_files.insert(entry.file.clone()) {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!("duplicate manifest entry for `{}`", entry.file),
        ));
        has_issue = true;
    }
    if check_entry_midi_hash(entry, input.disk_mid_hashes, diagnostics) {
        has_issue = true;
    }
    if !input.mst_by_mid_rel.contains_key(&entry.file)
        && input.disk_mid_hashes.contains_key(&entry.file)
    {
        diagnostics.push(Diagnostic::new(
            format!("{AUDIO_PREFIX}{}", entry.file),
            1,
            1,
            format!("MIDI file is in `{MANIFEST_REL_PATH}` without a `.mst` sheet"),
        ));
        has_issue = true;
    }
    if let Some(expected) = input.expected_entries.get(&entry.file) {
        let mst_ref = input
            .mst_by_mid_rel
            .get(&entry.file)
            .map_or(entry.file.as_str(), String::as_str);
        if compare_entry_fields(entry, expected, mst_ref, diagnostics) {
            has_issue = true;
        }
    }
    has_issue
}

fn check_entry_midi_hash(
    entry: &SoundEntry,
    disk_mid_hashes: &BTreeMap<String, String>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    match disk_mid_hashes.get(&entry.file) {
        None => {
            diagnostics.push(Diagnostic::new(
                MANIFEST_REL_PATH,
                1,
                1,
                format!(
                    "manifest entry `{}` has no MIDI file `{AUDIO_PREFIX}{}`",
                    entry.file, entry.file
                ),
            ));
            true
        }
        Some(actual_hash) if entry.sha512 != *actual_hash => {
            diagnostics.push(Diagnostic::new(
                MANIFEST_REL_PATH,
                1,
                1,
                format!(
                    "manifest sha512 for `{}` does not match `{AUDIO_PREFIX}{}`",
                    entry.file, entry.file
                ),
            ));
            true
        }
        Some(_) => false,
    }
}

fn compare_entry_fields(
    entry: &SoundEntry,
    expected: &SoundEntry,
    mst_ref: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    let mut has_issue = false;
    if entry.title != expected.title {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!(
                "manifest title for `{}` does not match `{mst_ref}`",
                entry.file
            ),
        ));
        has_issue = true;
    }
    if (entry.id.as_str(), &entry.style, &entry.kind, &entry.tags)
        != (
            expected.id.as_str(),
            &expected.style,
            &expected.kind,
            &expected.tags,
        )
    {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!(
                "manifest metadata for `{}` does not match `{mst_ref}`",
                entry.file
            ),
        ));
        has_issue = true;
    }
    has_issue
}

fn parse_manifest(text: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<ParsedManifest> {
    let table: toml::Table = match text.parse() {
        Ok(table) => table,
        Err(err) => {
            let (line, col) = err
                .span()
                .map_or((1, 1), |span| line_col_at(text, span.start));
            diagnostics.push(Diagnostic::new(
                MANIFEST_REL_PATH,
                line,
                col,
                format!("invalid TOML: {err}"),
            ));
            return None;
        }
    };
    let mut valid_header = true;
    if table.get("version").and_then(toml::Value::as_integer) != Some(MANIFEST_VERSION) {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!("expected `version = {MANIFEST_VERSION}` in `{MANIFEST_REL_PATH}`"),
        ));
        valid_header = false;
    }
    let Some(sound_val) = table.get("sound") else {
        return Some(ParsedManifest {
            valid_header,
            entries: Vec::new(),
        });
    };
    let Some(items) = sound_val.as_array() else {
        diagnostics.push(Diagnostic::new(
            MANIFEST_REL_PATH,
            1,
            1,
            format!("`sound` in `{MANIFEST_REL_PATH}` must be an array of tables"),
        ));
        return Some(ParsedManifest {
            valid_header: false,
            entries: Vec::new(),
        });
    };
    let mut entries = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        match parse_entry(item) {
            Some(entry) => entries.push(entry),
            None => {
                valid_header = false;
                diagnostics.push(Diagnostic::new(
                    MANIFEST_REL_PATH,
                    1,
                    1,
                    format!("malformed `[[sound]]` entry #{}", idx + 1),
                ));
            }
        }
    }
    Some(ParsedManifest {
        valid_header,
        entries,
    })
}

fn parse_entry(value: &toml::Value) -> Option<SoundEntry> {
    let table = value.as_table()?;
    let id = table.get("id")?.as_str()?.to_owned();
    let style = match table.get("style") {
        None => None,
        Some(val) => Some(val.as_str()?.to_owned()),
    };
    let kind = table.get("kind")?.as_str()?.to_owned();
    let title = table.get("title")?.as_str()?.to_owned();
    let file = table.get("file")?.as_str()?.to_owned();
    let sha512 = table.get("sha512")?.as_str()?.to_owned();
    let tags_arr = table.get("tags")?.as_array()?;
    let mut tags = Vec::with_capacity(tags_arr.len());
    for item in tags_arr {
        tags.push(item.as_str()?.to_owned());
    }
    Some(SoundEntry {
        id,
        style,
        kind,
        title,
        tags,
        file,
        sha512,
    })
}

fn line_col_at(text: &str, offset: usize) -> (usize, usize) {
    let prefix = text.get(..offset).unwrap_or("");
    let line = prefix.matches('\n').count() + 1;
    let last_nl = prefix.rfind('\n').map_or(0, |pos| pos + 1);
    let col = prefix[last_nl..].chars().count() + 1;
    (line, col)
}
