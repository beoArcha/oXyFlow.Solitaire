//! Build and check pipelines for `.mst` sheets, `.mid` files, and `manifest.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::duplicates::duplicate_description_diagnostics;
use super::error::{Diagnostic, MstError};
use super::manifest::{self, ManifestCheckInput, SoundEntry, sha512_hex};
use super::piece_id::piece_id_problem;
use super::scan::{
    MID_EXTENSION, audio_dir, collect_audio_files, derive_sound_identity, display_rel,
    forward_slash_path, manifest_path,
};
use super::themes::{self, ThemeSheet};

#[derive(Debug, Default)]
pub(super) struct CheckOutcome {
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
}

#[derive(Debug, Default)]
pub(super) struct BuildOutcome {
    pub diagnostics: Vec<Diagnostic>,
    pub written_files: usize,
}

struct CompiledSheet {
    mid_path: PathBuf,
    mst_rel_root: String,
    mid_rel_root: String,
    bytes: Vec<u8>,
    entry: SoundEntry,
    sheet: oxysol_mst::Sheet,
}

pub(super) fn build_at(root: &Path) -> Result<BuildOutcome, MstError> {
    let audio_root = audio_dir(root);
    let files = collect_audio_files(&audio_root)?;
    let mut diagnostics = Vec::new();
    let mut compiled = Vec::new();

    for mst_path in &files.mst {
        if let Some(item) = evaluate_sheet(root, &audio_root, mst_path, false, &mut diagnostics)? {
            compiled.push(item);
        }
    }
    diagnostics.extend(duplicate_description_diagnostics(root, &files.mst)?);

    if !diagnostics.is_empty() {
        diagnostics.sort();
        return Ok(BuildOutcome {
            diagnostics,
            written_files: 0,
        });
    }

    let entries: Vec<SoundEntry> = compiled.iter().map(|c| c.entry.clone()).collect();
    let manifest_text = manifest::render(&entries);
    let mut written_files = 0;

    for item in &compiled {
        if write_if_changed(&item.mid_path, &item.bytes)? {
            written_files += 1;
        }
    }
    if write_text_if_changed(&manifest_path(root), &manifest_text)? {
        written_files += 1;
    }

    Ok(BuildOutcome {
        diagnostics,
        written_files,
    })
}

#[cfg(test)]
pub(super) fn check_at(root: &Path) -> Result<Vec<Diagnostic>, MstError> {
    Ok(check_report(root)?.errors)
}

pub(super) fn check_report(root: &Path) -> Result<CheckOutcome, MstError> {
    let audio_root = audio_dir(root);
    let files = collect_audio_files(&audio_root)?;
    let mst_by_mid_rel = index_mst_files(root, &audio_root, &files.mst);
    let disk_mids = read_disk_midis(&audio_root, &files.mid)?;

    let mut diagnostics = Vec::new();
    let mut expected_entries = BTreeMap::new();
    let mut sheets_by_id = BTreeMap::new();

    for mst_path in &files.mst {
        if let Some(item) = evaluate_sheet(root, &audio_root, mst_path, true, &mut diagnostics)? {
            check_compiled_midi(&item, &disk_mids.bytes, &mut diagnostics);
            if matches!(
                item.sheet.kind,
                oxysol_mst::SheetKind::Music | oxysol_mst::SheetKind::Win
            ) {
                sheets_by_id.insert(
                    item.entry.id.clone(),
                    ThemeSheet {
                        mst_rel: item.mst_rel_root.clone(),
                        sheet: item.sheet,
                    },
                );
            }
            expected_entries.insert(item.entry.file.clone(), item.entry);
        }
    }
    diagnostics.extend(duplicate_description_diagnostics(root, &files.mst)?);
    let theme_report = themes::check_themes(root, &sheets_by_id)?;
    diagnostics.extend(theme_report.errors);

    let entries_vec: Vec<SoundEntry> = expected_entries.values().cloned().collect();
    let fresh_text = manifest::render(&entries_vec);
    let disk_manifest = read_optional_text(&manifest_path(root))?;
    let input = ManifestCheckInput {
        disk_text: disk_manifest.as_deref(),
        fresh_text: &fresh_text,
        expected_entries: &expected_entries,
        mst_by_mid_rel: &mst_by_mid_rel,
        disk_mid_hashes: &disk_mids.hashes,
    };
    let manifest_files = manifest::check_manifest(&input, &mut diagnostics);

    check_untracked_midis(
        &disk_mids.hashes,
        &mst_by_mid_rel,
        &manifest_files,
        &mut diagnostics,
    );

    diagnostics.sort();
    let mut warnings = theme_report.warnings;
    warnings.sort();
    Ok(CheckOutcome {
        errors: diagnostics,
        warnings,
    })
}

fn evaluate_sheet(
    root: &Path,
    audio_root: &Path,
    mst_path: &Path,
    check_format: bool,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<Option<CompiledSheet>, MstError> {
    let mst_rel_root = display_rel(root, mst_path);
    let raw = fs::read_to_string(mst_path).map_err(|source| MstError::Io {
        path: mst_path.to_path_buf(),
        source,
    })?;
    let sheet = match oxysol_mst::parse(&raw) {
        Ok(sheet) => sheet,
        Err(problems) => {
            push_mst_problems(&mst_rel_root, &problems, diagnostics);
            return Ok(None);
        }
    };

    if check_format
        && let Ok(formatted) = oxysol_mst::format(&raw)
        && formatted != raw
    {
        diagnostics.push(Diagnostic::new(
            mst_rel_root.clone(),
            1,
            1,
            "sheet is not formatted; run `cargo xtask mst fmt`",
        ));
    }
    push_mst_problems(&mst_rel_root, &oxysol_mst::check(&sheet), diagnostics);

    let identity = match derive_sound_identity(audio_root, mst_path, sheet.kind) {
        Ok(id) => id,
        Err(message) => {
            diagnostics.push(Diagnostic::new(mst_rel_root, 1, 1, message));
            return Ok(None);
        }
    };
    if let Some(message) = piece_id_problem(&identity.id, sheet.kind) {
        diagnostics.push(Diagnostic::new(mst_rel_root, 1, 1, message));
        return Ok(None);
    }

    let bytes = oxysol_mst::compile(&sheet);
    let mid_path = mst_path.with_extension(MID_EXTENSION);
    let mid_rel_root = display_rel(root, &mid_path);
    let entry = SoundEntry {
        id: identity.id,
        style: identity.style,
        kind: sheet.kind.as_str().to_owned(),
        title: sheet.title.clone(),
        tags: sheet.tags.clone(),
        file: identity.mid_rel,
        sha512: sha512_hex(&bytes),
    };
    Ok(Some(CompiledSheet {
        mid_path,
        mst_rel_root,
        mid_rel_root,
        bytes,
        entry,
        sheet,
    }))
}

fn push_mst_problems(
    path: &str,
    problems: &[oxysol_mst::Problem],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for problem in problems {
        diagnostics.push(Diagnostic::new(
            path.to_owned(),
            problem.line,
            problem.column,
            problem.kind.to_string(),
        ));
    }
}

fn check_compiled_midi(
    item: &CompiledSheet,
    disk_mid_bytes: &BTreeMap<String, Vec<u8>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match disk_mid_bytes.get(&item.entry.file) {
        None => diagnostics.push(Diagnostic::new(
            item.mst_rel_root.clone(),
            1,
            1,
            format!("missing compiled MIDI file `{}`", item.mid_rel_root),
        )),
        Some(actual) if *actual != item.bytes => diagnostics.push(Diagnostic::new(
            item.mid_rel_root.clone(),
            1,
            1,
            format!("compiled MIDI bytes do not match `{}`", item.mst_rel_root),
        )),
        Some(_) => {}
    }
}

fn check_untracked_midis(
    disk_mid_hashes: &BTreeMap<String, String>,
    mst_by_mid_rel: &BTreeMap<String, String>,
    manifest_files: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for mid_rel in disk_mid_hashes.keys() {
        if !mst_by_mid_rel.contains_key(mid_rel) && !manifest_files.contains(mid_rel) {
            diagnostics.push(Diagnostic::new(
                format!("{}{mid_rel}", manifest::AUDIO_PREFIX),
                1,
                1,
                "MIDI file has no `.mst` sheet",
            ));
        }
    }
}

fn index_mst_files(
    root: &Path,
    audio_root: &Path,
    mst_paths: &[PathBuf],
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for path in mst_paths {
        if let Ok(rel) = path.strip_prefix(audio_root) {
            let mid_rel = forward_slash_path(&rel.with_extension(MID_EXTENSION));
            map.insert(mid_rel, display_rel(root, path));
        }
    }
    map
}

struct DiskMidis {
    bytes: BTreeMap<String, Vec<u8>>,
    hashes: BTreeMap<String, String>,
}

fn read_disk_midis(audio_root: &Path, mid_paths: &[PathBuf]) -> Result<DiskMidis, MstError> {
    let mut bytes = BTreeMap::new();
    let mut hashes = BTreeMap::new();
    for path in mid_paths {
        let data = fs::read(path).map_err(|source| MstError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let mid_rel = display_rel(audio_root, path);
        hashes.insert(mid_rel.clone(), sha512_hex(&data));
        bytes.insert(mid_rel, data);
    }
    Ok(DiskMidis { bytes, hashes })
}

fn read_optional_text(path: &Path) -> Result<Option<String>, MstError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(MstError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn write_if_changed(path: &Path, expected: &[u8]) -> Result<bool, MstError> {
    match fs::read(path) {
        Ok(existing) if existing == expected => return Ok(false),
        Ok(_) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(source) => {
            return Err(MstError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    }
    fs::write(path, expected).map_err(|source| MstError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(true)
}

fn write_text_if_changed(path: &Path, expected: &str) -> Result<bool, MstError> {
    let Some(bytes) =
        crate::text_file::text_bytes_to_write(path, expected).map_err(|source| MstError::Io {
            path: path.to_path_buf(),
            source,
        })?
    else {
        return Ok(false);
    };
    fs::write(path, bytes).map_err(|source| MstError::Write {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(true)
}
