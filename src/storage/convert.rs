//! Conversions between the engine's types and the SQLite column types.

use std::time::{SystemTime, UNIX_EPOCH};

use oxysol_core::{FreeCellRules, GameOptions, Variant};
use oxysol_tui::{Outcome, Proof};

use super::error::Fault;

/// Legacy JSON text used for classic FreeCell before it gained rule variants.
const LEGACY_FREECELL_VARIANT: &str = "\"free_cell\"";
const OUTCOME_WON: &str = "won";
const OUTCOME_ABANDONED: &str = "abandoned";
const PROOF_WINNABLE: &str = "winnable";
const PROOF_UNWINNABLE: &str = "unwinnable";
const PROOF_UNKNOWN: &str = "unknown";

/// A seed is a `u64` and SQLite integers are `i64`: the seed is stored as the same 64 bits
/// reinterpreted as `i64`, so every value round-trips and none is rejected.
pub(super) fn seed_to_column(seed: u64) -> i64 {
    i64::from_ne_bytes(seed.to_ne_bytes())
}

pub(super) fn seed_from_column(value: i64) -> u64 {
    u64::from_ne_bytes(value.to_ne_bytes())
}

pub(super) fn millis_to_column(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

pub(super) fn millis_from_column(value: i64) -> Result<u64, Fault> {
    u64::try_from(value).map_err(|_| Fault::invalid(format!("negative duration {value}")))
}

pub(super) fn count_to_column(value: u32) -> i64 {
    i64::from(value)
}

pub(super) fn count_from_column(value: i64) -> Result<u32, Fault> {
    u32::try_from(value).map_err(|_| Fault::invalid(format!("move count {value} out of range")))
}

/// Current UTC time as Unix milliseconds.
pub fn now_millis() -> i64 {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    i64::try_from(elapsed).unwrap_or(i64::MAX)
}

pub(super) fn variant_to_column(variant: Variant) -> Result<String, Fault> {
    Ok(serde_json::to_string(&variant)?)
}

pub(super) fn variant_from_column(text: &str) -> Result<Variant, Fault> {
    Ok(serde_json::from_str(text)?)
}

/// The other text that rows of `variant` may hold: FreeCell was saved by its bare name before it had
/// rule sets. A query that compares the column with a variant has to accept both texts.
pub(super) fn legacy_variant_column(variant: Variant) -> Option<&'static str> {
    (variant == Variant::FreeCell(FreeCellRules::Classic)).then_some(LEGACY_FREECELL_VARIANT)
}

pub(super) fn options_to_column(options: GameOptions) -> Result<String, Fault> {
    Ok(serde_json::to_string(&options)?)
}

/// Missing fields read as the default rules, so `{}` (every row written before rule options were
/// stored) is the default.
pub(super) fn options_from_column(text: &str) -> Result<GameOptions, Fault> {
    Ok(serde_json::from_str(text)?)
}

pub(super) fn outcome_to_column(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Won => OUTCOME_WON,
        Outcome::Abandoned => OUTCOME_ABANDONED,
    }
}

pub(super) fn outcome_from_column(text: &str) -> Result<Outcome, Fault> {
    match text {
        OUTCOME_WON => Ok(Outcome::Won),
        OUTCOME_ABANDONED => Ok(Outcome::Abandoned),
        other => Err(Fault::invalid(format!("unknown outcome `{other}`"))),
    }
}

pub(super) fn proof_to_column(proof: Proof) -> &'static str {
    match proof {
        Proof::Winnable => PROOF_WINNABLE,
        Proof::Unwinnable => PROOF_UNWINNABLE,
        Proof::Unknown => PROOF_UNKNOWN,
    }
}

pub(super) fn proof_from_column(text: &str) -> Result<Proof, Fault> {
    match text {
        PROOF_WINNABLE => Ok(Proof::Winnable),
        PROOF_UNWINNABLE => Ok(Proof::Unwinnable),
        PROOF_UNKNOWN => Ok(Proof::Unknown),
        other => Err(Fault::invalid(format!("unknown proof `{other}`"))),
    }
}
