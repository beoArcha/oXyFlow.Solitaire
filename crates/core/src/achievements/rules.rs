//! Achievement rule trait, shared threshold rule, icon metadata and registry check.

use std::borrow::Borrow;
use std::collections::BTreeSet;

use super::counters::Counters;

/// One achievement rule evaluated solely against [`Counters`].
pub trait Achievement: Sync {
    /// Stable identifier persisted in storage; never changes once shipped.
    fn id(&self) -> &'static str;

    /// Whether the rule holds for `counters`.
    fn earned(&self, counters: &Counters) -> bool;
}

/// Shared rule for achievements unlocked once a single counter reaches `at_least`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Threshold {
    pub id: &'static str,
    pub counter: &'static str,
    pub at_least: u64,
}

impl Achievement for Threshold {
    fn id(&self) -> &'static str {
        self.id
    }

    fn earned(&self, counters: &Counters) -> bool {
        counters.get(self.counter) >= self.at_least
    }
}

/// Icon glyphs carried in the registry for presentation layers (Unicode WGL4 and printable ASCII).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AchievementIcon {
    pub unicode: &'static str,
    pub ascii: &'static str,
}

/// One entry in the achievement registry pairing its rule with its icon data.
#[derive(Clone, Copy)]
pub struct AchievementEntry {
    pub rule: &'static dyn Achievement,
    pub icon: AchievementIcon,
}

impl AchievementEntry {
    pub fn id(&self) -> &'static str {
        self.rule.id()
    }
}

/// Returns the ids of achievements in `registry` whose rule holds for `counters` and that are not
/// already in `already_earned`, in registry order.
pub fn check_in<S>(
    registry: &[AchievementEntry],
    counters: &Counters,
    already_earned: &BTreeSet<S>,
) -> Vec<&'static str>
where
    S: Borrow<str> + Ord,
{
    registry
        .iter()
        .filter(|entry| !already_earned.contains(entry.rule.id()) && entry.rule.earned(counters))
        .map(|entry| entry.rule.id())
        .collect()
}
