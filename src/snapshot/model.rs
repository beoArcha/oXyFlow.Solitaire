//! The serde structure of the export (P8-34, decision T-77): one shape for JSON and TOML,
//! fields in the order of the contract. An absent value is an `Option` left out of the text,
//! never a placeholder.

use oxysol_core::GameOptions;
use serde::{Deserialize, Serialize};

use super::View;

/// One export of a game: everything an AI or a person needs to read the position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Export {
    /// The version of the export format (`snapshot::FORMAT_VERSION`).
    pub format: u32,
    /// The stable name of the variant (for example `klondike_one` or `free_cell`).
    pub game: String,
    /// The rule options of the game, defaults included.
    pub options: GameOptions,
    /// Which view this export is: the player's knowledge or everything.
    pub view: View,
    /// Moves made, elapsed time and the stock counters that apply.
    pub counters: Counters,
    /// Every pile, cards from bottom to top; the player view's stock carries only a count.
    pub piles: Vec<PileExport>,
    /// The codes of the moves the rules allow now.
    pub legal_moves: Vec<String>,
    /// How this game is played, in short English.
    pub rules: String,
    /// How to read the codes and the views.
    pub guide: String,
    /// The deal's seed as a decimal string; the full view only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<String>,
    /// The codes of the moves played from the start; the full view only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<Vec<String>>,
}

/// The counters of the export: what was spent and what the stock still holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counters {
    /// Moves played so far.
    pub moves: u64,
    /// Seconds since the game started, as the caller measured it.
    pub elapsed_seconds: u64,
    /// Waste-to-stock recycles made; absent in a game without a stock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recycles: Option<u32>,
    /// Recycles still allowed; absent when unlimited or in a game without a stock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recycles_left: Option<u32>,
    /// Stock row deals still in the stock (Spider, Scorpion); absent elsewhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deals_left: Option<u32>,
}

/// One pile of the export: its code and its cards from bottom to top.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PileExport {
    /// The pile's code (`T3`, `F1`, `S`, `P4.2`, ...).
    pub code: String,
    /// The card codes, bottom to top; left out when empty. The player view's stock lists
    /// only its face-up top cards (Pyramid), the rest is in `count`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<String>,
    /// How many cards the pile holds; only the player view's stock gives a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// The full view only: how many cards at the bottom of the pile lie face down at the
    /// board; left out when none do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down: Option<usize>,
}
