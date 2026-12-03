//! Build script. Embeds `assets/audio/manifest.toml`, the `.mid` files it lists, and every
//! sound style's `style.toml` under `assets/audio/` into `OUT_DIR/audio_assets.rs`, and embeds the
//! application icon and version information on Windows. Also exports `OXYSOL_VERSION`.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use toml::Value;

#[path = "xtask/src/version_scheme.rs"]
#[allow(
    dead_code,
    reason = "the file is shared with xtask; the build script uses a part"
)]
mod version_scheme;

#[path = "src/audio/genre_pieces.rs"]
mod genre_pieces;

const ICON_PATH: &str = "assets/icon/generated/oxysol.ico";
const AUDIO_DIR: &str = "assets/audio";
const AUDIO_TABLE: &str = "audio_assets.rs";
const AUDIO_MANIFEST: &str = "manifest.toml";
const STYLE_MANIFEST: &str = "style.toml";
const SHARED_DIRS: [&str; 2] = ["music", "win"];

fn main() -> ExitCode {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={ICON_PATH}");
    if let Err(error) = embed_audio_assets() {
        println!("cargo:warning=cannot embed audio assets: {error}");
        return ExitCode::FAILURE;
    }
    let version = export_version();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return ExitCode::SUCCESS;
    }
    match embed_windows_resources(&version) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            println!("cargo:warning=cannot embed the Windows icon: {message}");
            ExitCode::FAILURE
        }
    }
}

fn export_version() -> String {
    let base = env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let version = match env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => {
            let root = PathBuf::from(dir);
            for file in version_scheme::watched_files(&root) {
                println!("cargo:rerun-if-changed={}", file.display());
            }
            version_scheme::build_version(&root, &base)
        }
        Err(_) => version_scheme::source_fallback(&base),
    };
    println!("cargo:rustc-env=OXYSOL_VERSION={version}");
    version
}

fn embed_audio_assets() -> io::Result<()> {
    println!("cargo:rerun-if-changed={AUDIO_DIR}");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").map_err(io::Error::other)?);
    let audio_dir = manifest_dir.join(AUDIO_DIR);
    let manifest_path = audio_dir.join(AUDIO_MANIFEST);
    println!("cargo:rerun-if-changed={}", manifest_path.display());

    let manifest_text = fs::read_to_string(&manifest_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("cannot read {}: {error}", manifest_path.display()),
        )
    })?;
    let files = listed_manifest_files(&audio_dir, &manifest_text).map_err(io::Error::other)?;
    let styles = collect_styles(&audio_dir)?;

    let mut out = String::from("use oxysol_audio::{Assets, FileAsset, StyleAsset};\n\n");
    let manifest_location = manifest_path.to_string_lossy().into_owned();
    out.push_str(&format!(
        "pub static EMBEDDED_MANIFEST: &str = include_str!({manifest_location:?});\n\n"
    ));

    out.push_str("pub static EMBEDDED_STYLES: &[StyleAsset<'static>] = &[\n");
    for (id, style_path) in styles {
        println!("cargo:rerun-if-changed={}", style_path.display());
        let location = style_path.to_string_lossy().into_owned();
        out.push_str(&format!(
            "    StyleAsset {{ id: {id:?}, toml: include_str!({location:?}) }},\n"
        ));
    }
    out.push_str("];\n\n");

    out.push_str("pub static EMBEDDED_FILES: &[FileAsset<'static>] = &[\n");
    for (rel_path, full_path) in files {
        println!("cargo:rerun-if-changed={}", full_path.display());
        let location = full_path.to_string_lossy().into_owned();
        out.push_str(&format!(
            "    FileAsset {{ path: {rel_path:?}, bytes: include_bytes!({location:?}) }},\n"
        ));
    }
    out.push_str("];\n\n");

    out.push_str(
        "pub const EMBEDDED_ASSETS: Assets<'static> = Assets {\n    manifest: EMBEDDED_MANIFEST,\n    styles: EMBEDDED_STYLES,\n    files: EMBEDDED_FILES,\n};\n",
    );

    let out_dir = PathBuf::from(env::var("OUT_DIR").map_err(io::Error::other)?);
    fs::write(out_dir.join(AUDIO_TABLE), out)
}

fn listed_manifest_files(
    audio_dir: &Path,
    manifest_text: &str,
) -> Result<Vec<(String, PathBuf)>, String> {
    let table: toml::Table = toml::from_str(manifest_text)
        .map_err(|error| format!("assets/audio/{AUDIO_MANIFEST} is invalid: {error}"))?;
    let items = match table.get("sound") {
        None => &[],
        Some(Value::Array(items)) => items.as_slice(),
        Some(_) => {
            return Err(format!(
                "assets/audio/{AUDIO_MANIFEST} `sound` must be an array of tables"
            ));
        }
    };
    let missing = genre_pieces::genres_without_piece(items);
    if !missing.is_empty() {
        return Err(format!(
            "assets/audio/{AUDIO_MANIFEST} has no in-game music piece for genre: {}",
            missing.join(", ")
        ));
    }
    let mut seen = BTreeSet::new();
    let mut files = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let (id, rel_path) = parse_sound_file(index, item)?;
        if !is_safe_relative_path(&rel_path) {
            return Err(format!(
                "manifest sound `{id}` has invalid file path `{rel_path}`"
            ));
        }
        let full_path = audio_dir.join(&rel_path);
        if !full_path.is_file() {
            return Err(format!(
                "manifest sound `{id}` references missing file `assets/audio/{rel_path}`"
            ));
        }
        if seen.insert(rel_path.clone()) {
            files.push((rel_path, full_path));
        }
    }
    Ok(files)
}

fn parse_sound_file(index: usize, value: &Value) -> Result<(String, String), String> {
    let Some(table) = value.as_table() else {
        return Err(format!(
            "assets/audio/{AUDIO_MANIFEST} sound #{index} must be a table"
        ));
    };
    let id = table
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("<unknown>")
        .to_owned();
    let Some(file_value) = table.get("file") else {
        return Err(format!(
            "assets/audio/{AUDIO_MANIFEST} sound `{id}` is missing `file`"
        ));
    };
    let Some(file) = file_value.as_str() else {
        return Err(format!(
            "assets/audio/{AUDIO_MANIFEST} sound `{id}` `file` must be a string"
        ));
    };
    if file.trim().is_empty() {
        return Err(format!(
            "assets/audio/{AUDIO_MANIFEST} sound `{id}` has an empty `file`"
        ));
    }
    Ok((id, file.to_owned()))
}

fn is_safe_relative_path(path: &str) -> bool {
    let mut has_component = false;
    for component in Path::new(path).components() {
        match component {
            Component::Normal(_) => has_component = true,
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => return false,
        }
    }
    has_component
}

fn collect_styles(audio_dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    if !audio_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut dirs = Vec::new();
    for entry in fs::read_dir(audio_dir)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|value| value.to_str());
        if path.is_dir() && !name.is_some_and(|dir| SHARED_DIRS.contains(&dir)) {
            dirs.push(path);
        }
    }
    dirs.sort();
    let mut styles = Vec::new();
    for dir in dirs {
        let Some(folder) = dir.file_name() else {
            continue;
        };
        let id = folder.to_string_lossy().into_owned();
        let manifest = dir.join(STYLE_MANIFEST);
        if manifest.is_file() {
            styles.push((id, manifest));
        } else {
            println!(
                "cargo:warning=assets/audio/{id} has no {STYLE_MANIFEST} and is not a sound style"
            );
        }
    }
    Ok(styles)
}

#[cfg(windows)]
fn embed_windows_resources(version: &str) -> Result<(), std::io::Error> {
    const PRODUCT_NAME: &str = "oXySol";
    const FILE_DESCRIPTION: &str = "oXySol - terminal solitaire";
    const COMPANY_NAME: &str = "oXyFlow";
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon(ICON_PATH)
        .set("ProductName", PRODUCT_NAME)
        .set("FileDescription", FILE_DESCRIPTION)
        .set("CompanyName", COMPANY_NAME)
        .set("LegalCopyright", &legal_copyright())
        .set("OriginalFilename", "oxysol.exe")
        .set("InternalName", "oxysol")
        .set("FileVersion", version)
        .set("ProductVersion", version);
    if let Some(numeric) = version_scheme::windows_file_version(version) {
        resource
            .set_version_info(winresource::VersionInfo::FILEVERSION, numeric)
            .set_version_info(winresource::VersionInfo::PRODUCTVERSION, numeric);
    }
    resource.compile()
}

#[cfg(windows)]
fn legal_copyright() -> String {
    const COPYRIGHT_YEAR: &str = "2026";
    let authors = env::var("CARGO_PKG_AUTHORS")
        .unwrap_or_default()
        .replace(':', ", ");
    let license = env::var("CARGO_PKG_LICENSE").unwrap_or_default();
    format!("Copyright (c) {COPYRIGHT_YEAR} {authors}. {license} License.")
}

#[cfg(not(windows))]
fn embed_windows_resources(_version: &str) -> Result<(), std::io::Error> {
    Ok(())
}
