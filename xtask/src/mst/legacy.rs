//! Temporary transition tolerance until P7-41 converts existing scores to `.mst`.
//!
//! Delete this module when P7-41 lands.

/// Accepts `.mid` files under `assets/audio/` that have no sibling `.mst` and are absent from
/// `manifest.toml`, because P7-40 precedes the score conversion in P7-41.
pub(super) const TOLERATE_UNCONVERTED_MIDI: bool = true;
