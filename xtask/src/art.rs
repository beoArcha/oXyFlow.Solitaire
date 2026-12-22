//! The commands that need the application crates and the snapshot renderer (`icon`, `locale-diff`,
//! `screenshots`, `curated-seeds`, `win-levels`, `scenarios`, `site-pages`). They sit behind the `art` feature so the other
//! commands build without `oxysol-tui`, `oxysol-core`, `ratatui` and `oxysol-snapshot`; run them
//! with `cargo xtask-art`. `scenarios` reads the game's minimum grid from `oxysol-tui`, so it
//! cannot join the plain build either.

use crate::error::XtaskError;

pub const COMMANDS: [&str; 7] = [
    "icon",
    "locale-diff",
    "screenshots",
    "curated-seeds",
    "win-levels",
    "scenarios",
    "site-pages",
];

#[cfg(not(feature = "art"))]
pub fn run(command: &str, _flags: &[String]) -> Result<(), XtaskError> {
    let command = COMMANDS
        .iter()
        .copied()
        .find(|known| *known == command)
        .unwrap_or("icon");
    Err(XtaskError::ArtRequired { command })
}

#[cfg(feature = "art")]
pub fn run(command: &str, flags: &[String]) -> Result<(), XtaskError> {
    use crate::check::workspace_root;
    use crate::{curated_seeds, icon, locale_diff, scenarios, screenshots, site_pages, win_levels};

    let root = workspace_root()?;
    match command {
        "icon" => Ok(icon::run(&root, crate::parse_flag(flags, "--check")?)?),
        "screenshots" if flags.is_empty() => Ok(screenshots::run(&root)?),
        "scenarios" => Ok(scenarios::run(&root, &scenarios::parse_options(flags)?)?),
        "curated-seeds" if flags.is_empty() => {
            Ok(curated_seeds::run(&root, oxysol_core::Catalog::STANDARD)?)
        }
        "win-levels" if flags.is_empty() => {
            Ok(win_levels::run(&root, oxysol_core::Catalog::STANDARD)?)
        }
        "locale-diff" => {
            let options = locale_diff::parse_options(flags).ok_or_else(crate::usage)?;
            Ok(locale_diff::run(&root, &options)?)
        }
        "site-pages" if flags.is_empty() => Ok(site_pages::run(&root)?),
        _ => Err(crate::usage()),
    }
}
