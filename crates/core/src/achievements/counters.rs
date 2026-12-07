//! Achievement counters, counter change operations and per-variant key helpers.

use std::collections::BTreeMap;

use crate::game::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};

/// Stable keys for global achievement counters.
pub mod keys {
    pub const GAMES_STARTED: &str = "games_started";
    pub const WINS: &str = "wins";
    pub const RESTARTS: &str = "restarts";
    pub const WINS_AFTER_RESTART: &str = "wins_after_restart";
    pub const WIN_STREAK: &str = "win_streak";
    pub const BEST_WIN_STREAK: &str = "best_win_streak";
}

const STARTED_PREFIX: &str = "started.";
const WON_PREFIX: &str = "won.";

/// Stable snake_case name per concrete variant, never derived from `Debug` or a display label.
pub const fn variant_name(variant: Variant) -> &'static str {
    match variant {
        Variant::Klondike(DrawCount::One) => "klondike_one",
        Variant::Klondike(DrawCount::Three) => "klondike_three",
        Variant::Spider(SuitCount::One) => "spider_one",
        Variant::Spider(SuitCount::Two) => "spider_two",
        Variant::Spider(SuitCount::Four) => "spider_four",
        Variant::FreeCell(FreeCellRules::Classic) => "free_cell",
        Variant::FreeCell(FreeCellRules::BakersGame) => "bakers_game",
        Variant::Pyramid(PyramidRules::Relaxed) => "pyramid_relaxed",
        Variant::Pyramid(PyramidRules::Classic) => "pyramid_classic",
        Variant::Yukon(YukonRules::Classic) => "yukon_classic",
        Variant::Yukon(YukonRules::Russian) => "yukon_russian",
        Variant::Yukon(YukonRules::Alaska) => "yukon_alaska",
        Variant::Yukon(YukonRules::Moosehide) => "yukon_moosehide",
        Variant::Yukon(YukonRules::Australian) => "yukon_australian",
        Variant::Scorpion(ScorpionRules::Classic) => "scorpion_classic",
        Variant::Scorpion(ScorpionRules::Wasp) => "scorpion_wasp",
        Variant::Scorpion(ScorpionRules::ThreeBlindMice) => "scorpion_three_blind_mice",
        Variant::Golf => "golf",
        Variant::TriPeaks => "tri_peaks",
    }
}

/// Counter key for deals started of `variant`: `started.<name>`.
pub fn started_key(variant: Variant) -> String {
    format!("{STARTED_PREFIX}{}", variant_name(variant))
}

/// Counter key for games won of `variant`: `won.<name>`.
pub fn won_key(variant: Variant) -> String {
    format!("{WON_PREFIX}{}", variant_name(variant))
}

/// How a single counter changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterOp {
    /// Adds one to the counter, starting from zero when absent.
    AddOne,
    /// Resets the counter to zero.
    SetZero,
    /// Keeps the larger of the counter's current value and the current value of `source`.
    KeepMaxOf(String),
}

/// One atomic update to a counter, applied in order inside a single transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterChange {
    pub key: String,
    pub op: CounterOp,
}

impl CounterChange {
    /// Adds one to `key`.
    pub fn add_one(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            op: CounterOp::AddOne,
        }
    }

    /// Resets `key` to zero.
    pub fn set_zero(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            op: CounterOp::SetZero,
        }
    }

    /// Keeps the maximum of `key` and the current value of `source`.
    pub fn keep_max_of(key: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            op: CounterOp::KeepMaxOf(source.into()),
        }
    }
}

/// Snapshot of counter values keyed by their stable names. Missing keys read as zero.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counters {
    values: BTreeMap<String, u64>,
}

impl Counters {
    pub fn new() -> Self {
        Self::default()
    }

    /// Current value of `key`, or `0` when absent.
    pub fn get(&self, key: &str) -> u64 {
        self.values.get(key).copied().unwrap_or(0)
    }

    /// Stores `value` under `key`.
    pub fn set(&mut self, key: impl Into<String>, value: u64) {
        self.values.insert(key.into(), value);
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, u64)> {
        self.values
            .iter()
            .map(|(key, value)| (key.as_str(), *value))
    }

    /// Applies one change in memory and returns the new value of `change.key`.
    pub fn apply(&mut self, change: &CounterChange) -> u64 {
        let next = match &change.op {
            CounterOp::AddOne => self.get(&change.key).saturating_add(1),
            CounterOp::SetZero => 0,
            CounterOp::KeepMaxOf(source) => self.get(&change.key).max(self.get(source)),
        };
        self.values.insert(change.key.clone(), next);
        next
    }

    /// Applies every change in order and returns the new values of the changed counters.
    pub fn apply_all(&mut self, changes: &[CounterChange]) -> Counters {
        let mut updated = Counters::new();
        for change in changes {
            let value = self.apply(change);
            updated.set(change.key.clone(), value);
        }
        updated
    }
}

impl FromIterator<(String, u64)> for Counters {
    fn from_iter<T: IntoIterator<Item = (String, u64)>>(iter: T) -> Self {
        Self {
            values: iter.into_iter().collect(),
        }
    }
}
