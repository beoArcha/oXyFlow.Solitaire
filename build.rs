//! Build script. Embeds every sound style folder under `assets/audio/` (T-07) and the shared
//! music catalog (`assets/audio/music.toml` and `assets/audio/music/*.mid`) into a generated table
//! in `OUT_DIR`, and the application icon and version information into the Windows executable with
//! `winresource`, only when the target OS is Windows. It also computes the effective version
//! (T-21, O-36: the metadata version with the patch derived from git, or `<version>+src` without
//! git history), exports it as `OXYSOL_VERSION` and gives it to the Windows `FileVersion` and
//! `ProductVersion`; the legal copyright is built from `CARGO_PKG_AUTHORS` and
//! `CARGO_PKG_LICENSE`.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use midly::{Format, Smf, Timing};
use toml::Value;

#[path = "xtask/src/version_scheme.rs"]
#[allow(
    dead_code,
    reason = "the file is shared with xtask; the build script uses a part"
)]
mod version_scheme;

const ICON_PATH: &str = "assets/icon/generated/oxysol.ico";
const AUDIO_DIR: &str = "assets/audio";
const AUDIO_TABLE: &str = "audio_styles.rs";
const MANIFEST: &str = "style.toml";
const MUSIC_MANIFEST: &str = "music.toml";
const MUSIC_DIR: &str = "music";
const WIN_DIR: &str = "win";
const WIN_PLACEHOLDER: &str = "fireworks_1.mid";
const SHARED_DIRS: [&str; 2] = [MUSIC_DIR, WIN_DIR];
const GENRES: [&str; 5] = ["jazz", "pop", "electro", "calm", "retro"];

struct CatalogPiece<'a> {
    id: &'a str,
    file: &'a str,
    genre: &'a str,
}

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
    let mut table = String::from("pub static EMBEDDED_STYLES: &[EmbeddedStyle] = &[\n");
    for dir in style_dirs(&audio_dir)? {
        if let Some(entry) = style_entry(&dir)? {
            table.push_str(&entry);
        }
    }
    table.push_str("];\n\n");
    table.push_str(&embed_music_catalog(&audio_dir)?);
    table.push('\n');
    table.push_str(&embed_win_sounds(&audio_dir)?);
    let out_dir = PathBuf::from(env::var("OUT_DIR").map_err(io::Error::other)?);
    fs::write(out_dir.join(AUDIO_TABLE), table)
}

fn embed_win_sounds(audio_dir: &Path) -> io::Result<String> {
    let win_dir = audio_dir.join(WIN_DIR);
    println!("cargo:rerun-if-changed={}", win_dir.display());
    let files = midi_files(&win_dir)?;
    validate_win_sounds(&files).map_err(io::Error::other)?;
    let mut out = String::from("pub static EMBEDDED_WIN_FILES: &[EmbeddedFile] = &[\n");
    for (name, path) in files {
        println!("cargo:rerun-if-changed={}", path.display());
        let location = path.to_string_lossy().into_owned();
        out.push_str(&format!(
            "    EmbeddedFile {{ name: {name:?}, bytes: include_bytes!({location:?}) }},\n"
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

fn validate_win_sounds(files: &[(String, PathBuf)]) -> Result<(), String> {
    if !files.iter().any(|(name, _)| name == WIN_PLACEHOLDER) {
        return Err(format!(
            "assets/audio/win/ is missing placeholder `{WIN_PLACEHOLDER}`"
        ));
    }
    for (name, path) in files {
        validate_midi_file(&format!("win `{name}`"), name, path)?;
    }
    Ok(())
}

fn embed_music_catalog(audio_dir: &Path) -> io::Result<String> {
    let manifest_path = audio_dir.join(MUSIC_MANIFEST);
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    let manifest_text = fs::read_to_string(&manifest_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("cannot read {}: {error}", manifest_path.display()),
        )
    })?;
    let music_dir = audio_dir.join(MUSIC_DIR);
    println!("cargo:rerun-if-changed={}", music_dir.display());
    let files = midi_files(&music_dir)?;
    validate_music_catalog(&manifest_text, &files).map_err(io::Error::other)?;
    let manifest_location = manifest_path.to_string_lossy().into_owned();
    let mut out = format!(
        "pub static EMBEDDED_MUSIC_MANIFEST: &str = include_str!({manifest_location:?});\n\n"
    );
    out.push_str("pub static EMBEDDED_MUSIC_FILES: &[EmbeddedFile] = &[\n");
    for (name, path) in files {
        println!("cargo:rerun-if-changed={}", path.display());
        let location = path.to_string_lossy().into_owned();
        out.push_str(&format!(
            "    EmbeddedFile {{ name: {name:?}, bytes: include_bytes!({location:?}) }},\n"
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

fn validate_music_catalog(manifest_text: &str, files: &[(String, PathBuf)]) -> Result<(), String> {
    let table: toml::Table = toml::from_str(manifest_text)
        .map_err(|error| format!("assets/audio/music.toml is invalid: {error}"))?;
    for key in table.keys() {
        if key != "piece" {
            return Err(format!("music.toml has unknown field `{key}`"));
        }
    }
    let Some(value) = table.get("piece") else {
        return Ok(());
    };
    let Some(items) = value.as_array() else {
        return Err("music.toml `piece` must be an array of tables".to_owned());
    };
    let mut seen_ids = HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let entry = parse_piece(index, item)?;
        validate_piece(&entry, &mut seen_ids, files)?;
    }
    Ok(())
}

fn parse_piece(index: usize, value: &Value) -> Result<CatalogPiece<'_>, String> {
    let Some(table) = value.as_table() else {
        return Err(format!("music.toml piece #{index} must be a table"));
    };
    for key in table.keys() {
        if !matches!(key.as_str(), "id" | "file" | "genre") {
            return Err(format!(
                "music.toml piece #{index} has unknown field `{key}`"
            ));
        }
    }
    let id = required_str(table, index, "id")?;
    let file = required_str(table, index, "file")?;
    let genre = required_str(table, index, "genre")?;
    Ok(CatalogPiece { id, file, genre })
}

fn required_str<'a>(table: &'a toml::Table, index: usize, key: &str) -> Result<&'a str, String> {
    let Some(value) = table.get(key) else {
        return Err(format!("music.toml piece #{index} is missing `{key}`"));
    };
    value
        .as_str()
        .ok_or_else(|| format!("music.toml piece #{index} `{key}` must be a string"))
}

fn validate_piece(
    entry: &CatalogPiece<'_>,
    seen_ids: &mut HashSet<String>,
    files: &[(String, PathBuf)],
) -> Result<(), String> {
    let id = entry.id.trim();
    if id.is_empty() {
        return Err("music.toml has a piece with an empty id".to_owned());
    }
    if !seen_ids.insert(id.to_owned()) {
        return Err(format!("music.toml has duplicate piece id `{id}`"));
    }
    if !GENRES.contains(&entry.genre) {
        return Err(format!(
            "music.toml piece `{id}` has unknown genre `{}`",
            entry.genre
        ));
    }
    validate_midi_entry(id, entry.file, files)
}

fn validate_midi_entry(id: &str, file: &str, files: &[(String, PathBuf)]) -> Result<(), String> {
    if file.trim().is_empty() || !is_plain_file_name(file) || !is_midi_file(file) {
        return Err(format!(
            "music.toml piece `{id}` has invalid MIDI file `{file}`"
        ));
    }
    let Some((_, path)) = files.iter().find(|(name, _)| name == file) else {
        return Err(format!(
            "music.toml piece `{id}` references missing MIDI file `{file}`"
        ));
    };
    validate_midi_file(&format!("music.toml piece `{id}`"), file, path)
}

fn validate_midi_file(context: &str, file: &str, path: &Path) -> Result<(), String> {
    let bytes =
        fs::read(path).map_err(|error| format!("{context} cannot read file `{file}`: {error}"))?;
    let smf = Smf::parse(&bytes)
        .map_err(|error| format!("{context} file `{file}` is not a valid MIDI file: {error}"))?;
    if smf.header.format == Format::Sequential {
        return Err(format!(
            "{context} file `{file}` uses unsupported format 2 MIDI"
        ));
    }
    match smf.header.timing {
        Timing::Metrical(ticks) if ticks.as_int() > 0 => Ok(()),
        Timing::Metrical(_) => Err(format!(
            "{context} file `{file}` declares zero ticks per beat"
        )),
        Timing::Timecode(..) => Err(format!(
            "{context} file `{file}` uses unsupported SMPTE timing"
        )),
    }
}

fn is_plain_file_name(file: &str) -> bool {
    let mut components = Path::new(file).components();
    matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    )
}

fn style_dirs(audio_dir: &Path) -> io::Result<Vec<PathBuf>> {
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
    Ok(dirs)
}

fn style_entry(dir: &Path) -> io::Result<Option<String>> {
    let Some(folder) = dir.file_name() else {
        return Ok(None);
    };
    let id = folder.to_string_lossy().into_owned();
    let files = sound_files(dir)?;
    if !files.iter().any(|(name, _)| name == MANIFEST) {
        println!("cargo:warning=assets/audio/{id} has no {MANIFEST} and is not a sound style");
        return Ok(None);
    }
    let mut entry = format!("    EmbeddedStyle {{\n        id: {id:?},\n        files: &[\n");
    for (name, path) in files {
        let location = path.to_string_lossy().into_owned();
        entry.push_str(&format!(
            "            EmbeddedFile {{ name: {name:?}, bytes: include_bytes!({location:?}) }},\n"
        ));
    }
    entry.push_str("        ],\n    },\n");
    Ok(Some(entry))
}

fn sound_files(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if is_sound_file(&name) && path.is_file() {
            files.push((name, path));
        }
    }
    files.sort();
    Ok(files)
}

fn midi_files(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if is_midi_file(&name) && path.is_file() {
            files.push((name, path));
        }
    }
    files.sort();
    Ok(files)
}

fn is_sound_file(name: &str) -> bool {
    name == MANIFEST || is_midi_file(name)
}

fn is_midi_file(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mid"))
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
