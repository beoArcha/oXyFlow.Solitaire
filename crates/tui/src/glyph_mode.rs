//! How cards and markers are drawn: with the card font, in Unicode, or in ASCII.

use serde::{Deserialize, Serialize};

/// How cards and markers are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlyphMode {
    Font,
    Unicode,
    Ascii,
}
