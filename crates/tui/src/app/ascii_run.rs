//! `--ascii`: this run draws ASCII whatever symbols are stored.

use crate::glyph_mode::GlyphMode;

/// What a run with `--ascii` covers, kept until the player chooses other symbols.
pub(super) struct AsciiRun {
    /// The stored symbols, written back with every save.
    pub(super) stored: GlyphMode,
    /// Whether the terminal shows Unicode.
    unicode: bool,
}

impl AsciiRun {
    pub(super) fn new(stored: GlyphMode, unicode: bool) -> Self {
        Self { stored, unicode }
    }

    pub(super) fn unicode(&self) -> bool {
        self.unicode
    }
}
