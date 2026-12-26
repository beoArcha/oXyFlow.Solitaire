//! `--ascii`: this run draws ASCII whatever symbols are stored.

use super::App;
use crate::glyph_mode::GlyphMode;

/// What a run with `--ascii` covers, kept until the player chooses other symbols.
pub(super) struct AsciiRun {
    /// The stored symbols, written back with every save.
    pub(super) stored: GlyphMode,
    /// Whether the terminal shows Unicode.
    unicode: bool,
}

impl App {
    /// Draws ASCII from now on. The terminal counts as one without Unicode meanwhile, so ASCII is
    /// also the default of the Symbols row: no changed mark, and a reset stays with ASCII.
    pub(super) fn start_ascii_run(&mut self) {
        self.ascii_run = Some(AsciiRun {
            stored: self.settings.glyph_mode,
            unicode: self.caps.unicode,
        });
        self.caps.unicode = false;
        self.settings.glyph_mode = GlyphMode::Ascii;
    }

    /// The player chose the symbols: the choice is stored like any other setting.
    pub(super) fn end_ascii_run(&mut self) {
        if let Some(run) = self.ascii_run.take() {
            self.caps.unicode = run.unicode;
        }
    }
}
