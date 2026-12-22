//! `cargo xtask-art win-levels`: measures how hard the wins of every set of rules are and writes the
//! limits of the five levels, `limits.toml` for people and the same numbers as the Rust table
//! `limits.rs` for the engine, which reads no files. Run it in a release build: it solves the deals
//! of every variant with a solver under every combination of its rule options.

mod file;
mod measure;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use oxysol_core::Catalog;
use thiserror::Error;

use file::LimitsFile;
use measure::{Measured, RuleSet};

const TOML_PATH: &str = "crates/core/src/curated/limits.toml";
const TABLE_PATH: &str = "crates/core/src/curated/limits.rs";

/// Searches that run at the same time. The numbers do not depend on it; it leaves most of the
/// computer to its user.
const WORKERS: usize = 4;

/// Error while measuring the limits of the levels.
#[derive(Debug, Error)]
pub enum WinLevelsError {
    #[error("the default rules of `{variant}` have too few winnable deals: {found}")]
    DefaultRulesUnrated { variant: String, found: usize },
    #[error("the limits of `{rules}` do not rise: {levels:?}")]
    LevelsDoNotRise { rules: String, levels: Vec<i64> },
    #[error("a measuring thread panicked")]
    MeasurePanicked,
    #[error("the limits cannot be written as TOML")]
    Encode(#[from] toml::ser::Error),
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Measures every set of rules of `catalog` and writes both files under `root`.
pub fn run(root: &Path, catalog: Catalog) -> Result<(), WinLevelsError> {
    let started = Instant::now();
    let rules: Vec<RuleSet> = catalog.variants().flat_map(measure::rule_sets).collect();
    let measured = measure_all(&rules)?;
    for line in measure::default_limits_report(&measured) {
        println!("{line}");
    }
    let file = LimitsFile::new(&measured)?;
    write(root.join(TOML_PATH), &file.toml()?)?;
    write(root.join(TABLE_PATH), &file.table())?;
    println!(
        "wrote {TOML_PATH} and {TABLE_PATH} in {} s",
        started.elapsed().as_secs()
    );
    Ok(())
}

fn measure_all(rules: &[RuleSet]) -> Result<Vec<Measured>, WinLevelsError> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(rules.len()));
    let work = || {
        while let Some((index, rules)) = take(&next, rules) {
            let started = Instant::now();
            let measured = Measured::of(rules);
            println!("{} in {} s", measured, started.elapsed().as_secs());
            done.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((index, measured));
        }
    };
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS).map(|_| scope.spawn(work)).collect();
        workers.into_iter().try_for_each(|worker| {
            worker
                .join()
                .map_err(|_payload| WinLevelsError::MeasurePanicked)
        })
    })?;
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|(index, _)| *index);
    Ok(done.into_iter().map(|(_, measured)| measured).collect())
}

fn take<'a>(next: &AtomicUsize, rules: &'a [RuleSet]) -> Option<(usize, &'a RuleSet)> {
    let index = next.fetch_add(1, Ordering::Relaxed);
    rules.get(index).map(|rules| (index, rules))
}

fn write(path: PathBuf, text: &str) -> Result<(), WinLevelsError> {
    fs::write(&path, text).map_err(|source| WinLevelsError::Write { path, source })
}
