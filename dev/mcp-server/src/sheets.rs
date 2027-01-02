//! The music sheets and the format explanation, read as text from the repository files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Manifest listing every piece, win cue and effect of the audio library.
pub(crate) const MANIFEST_REL: &str = "assets/audio/manifest.toml";

/// Folder that holds the manifest, the MIDI files and their sheets.
pub(crate) const AUDIO_DIR_REL: &str = "assets/audio";

/// The single source of the `.mst` format explanation.
pub(crate) const FORMAT_DOC_REL: &str = "docs/tech/architecture/mst.md";

/// URI of the MCP resource that serves the format explanation.
pub(crate) const FORMAT_RESOURCE_URI: &str = "oxysol://docs/mst-format";

pub(crate) const SHEET_EXTENSION: &str = "mst";

/// One piece from the audio manifest, as offered by `list_pieces` and `get_sheet`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct PieceInfo {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}

/// The source text of one sheet together with its manifest metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SheetSource {
    pub piece: PieceInfo,
    pub text: String,
}

/// Errors from reading the manifest, a sheet or the format explanation.
#[derive(Debug, Error)]
pub(crate) enum SheetError {
    #[error("cannot read {}", path.display())]
    ReadFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid audio manifest in {}", path.display())]
    Manifest {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("`{id}` is a path, not a piece id; pass an id from list_pieces, never a path")]
    PathId { id: String },
    #[error("unknown piece `{id}`; valid ids are: {valid}")]
    UnknownId { id: String, valid: String },
    #[error("unknown style `{style}` for piece `{id}`; valid styles are: {valid}")]
    UnknownStyle {
        id: String,
        style: String,
        valid: String,
    },
    #[error("piece `{id}` has no style; omit style for it")]
    StyleNotUsed { id: String },
    #[error("piece `{id}` has no music sheet at {path}")]
    MissingSheet { id: String, path: String },
    #[error("cannot read the format explanation from {}", path.display())]
    FormatDoc {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

#[derive(Debug, Deserialize)]
struct RawManifest {
    sound: Vec<RawSound>,
}

#[derive(Debug, Deserialize)]
struct RawSound {
    id: String,
    #[serde(default)]
    style: Option<String>,
    kind: String,
    title: String,
    tags: Vec<String>,
    file: String,
}

/// Lists every entry of the audio manifest, in manifest order.
pub(crate) fn read_pieces(repo_root: &Path) -> Result<Vec<PieceInfo>, SheetError> {
    let sounds = load_manifest(repo_root)?;
    Ok(sounds.iter().map(piece_from_raw).collect())
}

/// Reads the `.mst` source beside the `.mid` named by the manifest entry for `id`.
pub(crate) fn read_sheet(
    repo_root: &Path,
    id: &str,
    style: Option<&str>,
) -> Result<SheetSource, SheetError> {
    if looks_like_path(id) {
        return Err(SheetError::PathId { id: id.to_owned() });
    }
    let sounds = load_manifest(repo_root)?;
    let chosen = select_sound(&sounds, id, style)?;
    let sheet_path = sheet_path_for(repo_root, chosen);
    let text = read_sheet_text(repo_root, id, &sheet_path)?;
    Ok(SheetSource {
        piece: piece_from_raw(chosen),
        text,
    })
}

fn select_sound<'a>(
    sounds: &'a [RawSound],
    id: &str,
    style: Option<&str>,
) -> Result<&'a RawSound, SheetError> {
    let matches: Vec<&RawSound> = sounds.iter().filter(|sound| sound.id == id).collect();
    let Some(first) = matches.first().copied() else {
        return Err(SheetError::UnknownId {
            id: id.to_owned(),
            valid: valid_ids(sounds),
        });
    };
    match style {
        None => Ok(first),
        Some(wanted) => choose_styled(&matches, id, wanted),
    }
}

fn read_sheet_text(repo_root: &Path, id: &str, sheet_path: &Path) -> Result<String, SheetError> {
    match fs::read_to_string(sheet_path) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Err(SheetError::MissingSheet {
            id: id.to_owned(),
            path: relative_display(repo_root, sheet_path),
        }),
        Err(source) => Err(SheetError::ReadFile {
            path: sheet_path.to_path_buf(),
            source,
        }),
    }
}

/// Reads the one file that explains the `.mst` format.
pub(crate) fn read_format_doc(repo_root: &Path) -> Result<String, SheetError> {
    let path = repo_root.join(FORMAT_DOC_REL);
    fs::read_to_string(&path).map_err(|source| SheetError::FormatDoc { path, source })
}

fn load_manifest(repo_root: &Path) -> Result<Vec<RawSound>, SheetError> {
    let path = repo_root.join(MANIFEST_REL);
    let text = fs::read_to_string(&path).map_err(|source| SheetError::ReadFile {
        path: path.clone(),
        source,
    })?;
    let manifest: RawManifest =
        toml::from_str(&text).map_err(|source| SheetError::Manifest { path, source })?;
    Ok(manifest.sound)
}

fn piece_from_raw(raw: &RawSound) -> PieceInfo {
    PieceInfo {
        id: raw.id.clone(),
        kind: raw.kind.clone(),
        title: raw.title.clone(),
        tags: raw.tags.clone(),
        style: raw.style.clone(),
    }
}

fn looks_like_path(id: &str) -> bool {
    id.contains(['/', '\\'])
        || id.contains(':')
        || id.starts_with('.')
        || id.ends_with(&format!(".{SHEET_EXTENSION}"))
        || Path::new(id).is_absolute()
        || Path::new(id).components().count() != 1
}

fn choose_styled<'a>(
    matches: &[&'a RawSound],
    id: &str,
    wanted: &str,
) -> Result<&'a RawSound, SheetError> {
    let styles = valid_styles(matches);
    if styles.is_empty() {
        return Err(SheetError::StyleNotUsed { id: id.to_owned() });
    }
    matches
        .iter()
        .copied()
        .find(|sound| sound.style.as_deref() == Some(wanted))
        .ok_or_else(|| SheetError::UnknownStyle {
            id: id.to_owned(),
            style: wanted.to_owned(),
            valid: styles,
        })
}

fn valid_ids(sounds: &[RawSound]) -> String {
    let mut ids: Vec<&str> = Vec::new();
    for sound in sounds {
        if !ids.contains(&sound.id.as_str()) {
            ids.push(&sound.id);
        }
    }
    ids.join(", ")
}

fn valid_styles(matches: &[&RawSound]) -> String {
    let mut styles: Vec<&str> = Vec::new();
    for sound in matches {
        if let Some(style) = sound.style.as_deref()
            && !styles.contains(&style)
        {
            styles.push(style);
        }
    }
    styles.join(", ")
}

fn sheet_path_for(repo_root: &Path, sound: &RawSound) -> PathBuf {
    let sheet_rel = Path::new(&sound.file).with_extension(SHEET_EXTENSION);
    repo_root.join(AUDIO_DIR_REL).join(sheet_rel)
}

fn relative_display(repo_root: &Path, path: &Path) -> String {
    path.strip_prefix(repo_root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
