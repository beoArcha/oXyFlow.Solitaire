//! The oXySol font in the classic Windows console. The game never installs the font; it only asks
//! the console to use `oXySol Mono` when the player turns the option on. The check is the
//! read-back of the face: the console accepts a face that is not registered without complaint and
//! keeps another font, so the face is set, read again and compared. A font that is not in use
//! afterwards is put back and reported as not registered. The size is never changed.

use super::font::{Console, FontInfo, LF_FACESIZE};
use oxysol_tui::app::CardFontState;

/// The family name of the card font.
pub const CARD_FACE: &str = "oXySol Mono";

/// The face as the UTF-16 units of `CONSOLE_FONT_INFOEX`, ended by a zero unit.
pub fn face_units(name: &str) -> [u16; LF_FACESIZE] {
    let mut face = [0_u16; LF_FACESIZE];
    for (slot, unit) in face
        .iter_mut()
        .zip(name.encode_utf16().take(LF_FACESIZE - 1))
    {
        *slot = unit;
    }
    face
}

/// The text of a face, up to its first zero unit.
pub fn face_name(face: &[u16; LF_FACESIZE]) -> String {
    let units: Vec<u16> = face.iter().copied().take_while(|unit| *unit != 0).collect();
    String::from_utf16_lossy(&units)
}

fn shows(font: &FontInfo, face: &str) -> bool {
    face_name(&font.face) == face
}

/// Sets `font` on the console. A refusal is logged, never fatal: the console keeps what it has.
pub fn put_back(console: &mut dyn Console, font: &FontInfo) {
    if let Err(error) = console.set_font(font) {
        tracing::info!(
            face = %face_name(&font.face),
            error = &error as &dyn std::error::Error,
            "the previous console font could not be set back"
        );
    }
}

/// Switches `console` to the card face and keeps the font it had in `saved`, to restore later.
/// Already showing the card face is a success with nothing to restore.
pub fn apply(console: &mut dyn Console, saved: &mut Option<FontInfo>) -> CardFontState {
    apply_face(console, saved, CARD_FACE)
}

/// Switches `console` to the face `name`, keeping in `saved` the font the console had before the
/// game first changed it (a later change keeps that first font). The face is set, read back and
/// compared: a console takes a face it does not have without complaint and keeps its own font.
pub fn apply_face(
    console: &mut dyn Console,
    saved: &mut Option<FontInfo>,
    name: &str,
) -> CardFontState {
    let current = match console.font() {
        Ok(font) => font,
        Err(error) => {
            tracing::info!(
                face = name,
                error = &error as &dyn std::error::Error,
                "the console font cannot be read; the requested font is not used"
            );
            return CardFontState::Refused;
        }
    };
    if shows(&current, name) {
        return CardFontState::Active;
    }
    let wanted = FontInfo {
        face: face_units(name),
        ..current
    };
    if let Err(error) = console.set_font(&wanted) {
        tracing::info!(
            face = name,
            error = &error as &dyn std::error::Error,
            "the console refused the requested font"
        );
        return CardFontState::Refused;
    }
    match console.font() {
        Ok(now) if shows(&now, name) => {
            saved.get_or_insert(current);
            CardFontState::Active
        }
        Ok(now) => {
            tracing::info!(
                face = name,
                actual = %face_name(&now.face),
                "the requested font is not registered in this console"
            );
            put_back(console, &current);
            CardFontState::NotRegistered
        }
        Err(error) => {
            tracing::info!(
                face = name,
                error = &error as &dyn std::error::Error,
                "the console font cannot be read back"
            );
            put_back(console, &current);
            CardFontState::Refused
        }
    }
}

/// Sets back the face `apply_face` replaced and keeps the size the console shows now, so a size the
/// player chose meanwhile stays. Nothing to do when the game replaced no face.
pub fn restore_face(console: &mut dyn Console, saved: &mut Option<FontInfo>) {
    let Some(before) = saved.take() else {
        return;
    };
    let font = match console.font() {
        Ok(now) => FontInfo {
            width: now.width,
            height: now.height,
            ..before
        },
        Err(error) => {
            tracing::debug!(
                error = &error as &dyn std::error::Error,
                "the console font cannot be read while restoring face; keeping previous size"
            );
            before
        }
    };
    put_back(console, &font);
}

/// Sets back the font `apply` replaced, size included; nothing to do when it replaced none.
pub fn restore(console: &mut dyn Console, saved: &mut Option<FontInfo>) {
    if let Some(font) = saved.take() {
        put_back(console, &font);
    }
}

#[cfg(test)]
mod tests;
