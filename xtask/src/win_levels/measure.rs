//! The measured deals of one set of rules, and the scale and the limits they give.

use std::fmt;

use oxysol_core::curated::rating::{
    LEVEL_LIMITS, Limits, Measures, SCALE_POINTS, Scale, changed_options,
};
use oxysol_core::solver::has_model;
use oxysol_core::{GameOptions, Variant};

use crate::curated_seeds::scan::{POOL_MINIMUM, Pool, pool};
use crate::curated_seeds::score::{Candidate, LEVELS};

/// A variant with one combination of its rule options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleSet {
    pub variant: Variant,
    pub options: GameOptions,
}

impl RuleSet {
    /// The key of the variant and the options that differ from the default, by their saved names.
    pub fn key(&self) -> (&'static str, Vec<(&'static str, &'static str)>) {
        (
            self.variant.rules().key(),
            changed_options(self.variant, self.options),
        )
    }
}

impl fmt::Display for RuleSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (variant, options) = self.key();
        write!(f, "{variant}")?;
        for (name, value) in options {
            write!(f, " {name}={value}")?;
        }
        Ok(())
    }
}

/// Every combination of the rule options of `variant`, the default rules first; none without a
/// solver.
pub fn rule_sets(variant: Variant) -> Vec<RuleSet> {
    if !has_model(variant) {
        return Vec::new();
    }
    let mut combinations = vec![GameOptions::DEFAULT];
    for option in variant.rules().options() {
        combinations = combinations
            .into_iter()
            .flat_map(|options| {
                (0..option.values.as_strs().len()).filter_map(move |index| {
                    let mut changed = options;
                    option.apply(&mut changed, index).then_some(changed)
                })
            })
            .collect();
    }
    combinations
        .into_iter()
        .map(|options| RuleSet { variant, options })
        .collect()
}

/// What the winnable deals of one set of rules gave.
pub struct Measured {
    pub rules: RuleSet,
    pub scanned_to: u64,
    pub deals: Vec<Measures>,
    /// `None` when fewer deals are winnable than the levels need.
    pub limits: Option<Limits>,
}

impl Measured {
    pub fn of(rules: &RuleSet) -> Self {
        let Pool { deals, scanned_to } = pool(rules.variant, rules.options);
        Self::from_deals(*rules, scanned_to, deals.iter().map(measures).collect())
    }

    pub fn from_deals(rules: RuleSet, scanned_to: u64, deals: Vec<Measures>) -> Self {
        let limits = limits(&deals);
        Self {
            rules,
            scanned_to,
            deals,
            limits,
        }
    }

    fn moved_by(&self, other: &Limits) -> usize {
        self.limits.map_or(0, |own| {
            self.deals
                .iter()
                .filter(|deal| own.level(deal) != other.level(deal))
                .count()
        })
    }
}

impl fmt::Display for Measured {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} winnable, seeds 0 to {}",
            self.rules,
            self.deals.len(),
            self.scanned_to
        )
    }
}

/// How many deals of every set of changed rules the limits of the default rules would put on
/// another level, one line each.
pub fn default_limits_report(measured: &[Measured]) -> Vec<String> {
    let default_of = |variant| {
        measured
            .iter()
            .find(|entry| entry.rules.variant == variant && entry.rules.options.is_default())
            .and_then(|entry| entry.limits)
    };
    measured
        .iter()
        .filter(|entry| entry.limits.is_some() && !entry.rules.options.is_default())
        .filter_map(|entry| Some((entry, default_of(entry.rules.variant)?)))
        .map(|(entry, default)| {
            format!(
                "{}: the default limits move {} of {} deals",
                entry.rules,
                entry.moved_by(&default),
                entry.deals.len()
            )
        })
        .collect()
}

fn measures(deal: &Candidate) -> Measures {
    Measures {
        effort: deal.effort,
        length: deal.length,
        hints_win: deal.hint_win,
    }
}

/// The scale of `deals` and the limits that cut them into five equal parts by their score.
fn limits(deals: &[Measures]) -> Option<Limits> {
    if deals.len() < POOL_MINIMUM {
        return None;
    }
    let scale = Scale {
        effort: points(deals.iter().map(|deal| deal.effort).collect()),
        length: points(deals.iter().map(|deal| deal.length).collect()),
    };
    let mut scores: Vec<i64> = deals.iter().map(|deal| scale.score(deal)).collect();
    scores.sort_unstable();
    let levels: [i64; LEVEL_LIMITS] =
        std::array::from_fn(|limit| scores[(limit + 1) * scores.len() / LEVELS]);
    Some(Limits { scale, levels })
}

/// The smallest value, the value after each twentieth of the deals and the largest value; a point
/// between two deals is interpolated.
fn points(mut values: Vec<u64>) -> [u64; SCALE_POINTS] {
    values.sort_unstable();
    let steps = SCALE_POINTS - 1;
    std::array::from_fn(|point| {
        let position = point * (values.len() - 1);
        let (index, part) = (position / steps, (position % steps) as u64);
        let low = values[index];
        let high = values.get(index + 1).copied().unwrap_or(low);
        low + (high - low) * part / steps as u64
    })
}
