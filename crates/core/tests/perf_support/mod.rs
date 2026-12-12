//! The timing and the variant filter shared by the manual benchmarks `solver_perf` and `hint_perf`.
//! What each benchmark measures, prints and names stays in its own file.

use oxysol_core::Variant;
use std::time::Duration;

/// The total and the slowest time of one benchmark run, accumulated measurement by measurement.
#[derive(Debug, Default)]
pub struct Timing {
    total: Duration,
    slowest: Duration,
}

impl Timing {
    /// Adds one measurement.
    pub fn record(&mut self, took: Duration) {
        self.total += took;
        self.slowest = self.slowest.max(took);
    }

    /// Every measurement together, in milliseconds.
    pub fn total_ms(&self) -> f64 {
        self.total.as_secs_f64() * 1000.0
    }

    /// The longest single measurement, in milliseconds.
    pub fn slowest_ms(&self) -> f64 {
        self.slowest.as_secs_f64() * 1000.0
    }
}

/// `count` of `total` as a percentage.
pub fn percent(count: u32, total: u32) -> f64 {
    f64::from(count) * 100.0 / f64::from(total)
}

/// The `*_ONLY` filter of a benchmark: a case-sensitive substring of the variant's debug name, empty
/// for every variant.
pub struct Only {
    text: String,
}

impl Only {
    /// Reads the filter from the environment variable `variable`; an unset variable keeps every
    /// variant.
    pub fn from_env(variable: &str) -> Self {
        Self {
            text: std::env::var(variable).unwrap_or_default(),
        }
    }

    /// Whether `variant` passes the filter.
    pub fn accepts(&self, variant: Variant) -> bool {
        self.text.is_empty() || format!("{variant:?}").contains(&self.text)
    }
}
