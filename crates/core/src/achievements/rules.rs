//! Achievement rule trait, shared threshold rule, icon metadata and registry check.

use std::borrow::Borrow;
use std::collections::BTreeSet;

use crate::game::{GameFamily, Variant};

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

/// Rule over a set of variants: every variant in the set, all of [`Variant::ALL`] when `family` is
/// `None`, has a positive value under the counter `key` builds for it.
#[derive(Debug, Clone, Copy)]
pub struct EveryVariant {
    pub id: &'static str,
    pub family: Option<GameFamily>,
    pub key: fn(Variant) -> String,
}

impl Achievement for EveryVariant {
    fn id(&self) -> &'static str {
        self.id
    }

    fn earned(&self, counters: &Counters) -> bool {
        Variant::ALL
            .iter()
            .filter(|variant| {
                self.family
                    .is_none_or(|family| variant.spec().family == family)
            })
            .all(|variant| counters.get(&(self.key)(*variant)) >= 1)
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
