//! Sound manifest generation and SHA-512 hashing.

mod check;

use sha2::{Digest, Sha512};

pub(super) use check::{ManifestCheckInput, check_manifest};

pub(super) const MANIFEST_VERSION: i64 = 1;
pub(super) const MANIFEST_REL_PATH: &str = "assets/audio/manifest.toml";
pub(super) const AUDIO_PREFIX: &str = "assets/audio/";
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";
const NIBBLE_BITS: u8 = 4;
const LOW_NIBBLE_MASK: u8 = 0x0f;
const KIND_ORDER: [&str; 3] = ["music", "win", "effect"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SoundEntry {
    pub id: String,
    pub style: Option<String>,
    pub kind: String,
    pub title: String,
    pub tags: Vec<String>,
    pub file: String,
    pub sha512: String,
}

pub(super) fn sha512_hex(bytes: &[u8]) -> String {
    let digest = Sha512::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push(HEX_DIGITS[usize::from(byte >> NIBBLE_BITS)] as char);
        hex.push(HEX_DIGITS[usize::from(byte & LOW_NIBBLE_MASK)] as char);
    }
    hex
}

pub(super) fn render(entries: &[SoundEntry]) -> String {
    let mut sorted: Vec<&SoundEntry> = entries.iter().collect();
    sorted.sort_by_key(|entry| sort_key(entry));

    let mut out = format!("version = {MANIFEST_VERSION}\n");
    for entry in sorted {
        out.push_str("\n[[sound]]\n");
        push_kv(&mut out, "id", &entry.id);
        if let Some(style) = &entry.style {
            push_kv(&mut out, "style", style);
        }
        push_kv(&mut out, "kind", &entry.kind);
        push_kv(&mut out, "title", &entry.title);
        push_tags(&mut out, &entry.tags);
        push_kv(&mut out, "file", &entry.file);
        push_kv(&mut out, "sha512", &entry.sha512);
    }
    out
}

fn sort_key(entry: &SoundEntry) -> (usize, &str, &str, &str) {
    let rank = KIND_ORDER
        .iter()
        .position(|&k| k == entry.kind)
        .unwrap_or(KIND_ORDER.len());
    let style = entry.style.as_deref().unwrap_or("");
    (rank, style, entry.id.as_str(), entry.file.as_str())
}

fn push_kv(out: &mut String, key: &str, value: &str) {
    out.push_str(key);
    out.push_str(" = ");
    out.push_str(&toml::Value::String(value.to_owned()).to_string());
    out.push('\n');
}

fn push_tags(out: &mut String, tags: &[String]) {
    out.push_str("tags = [");
    for (idx, tag) in tags.iter().enumerate() {
        if idx > 0 {
            out.push_str(", ");
        }
        out.push_str(&toml::Value::String(tag.to_owned()).to_string());
    }
    out.push_str("]\n");
}
