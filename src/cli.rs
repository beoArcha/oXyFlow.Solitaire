//! Command-line argument parsing.

#[cfg(feature = "dev-bridge")]
use std::path::PathBuf;

use std::fmt;

use oxysol_core::Variant;
use oxysol_tui::i18n::{self, Locale};
use oxysol_tui::settings::ProcessPriority;

pub(crate) const FLAG_NEW_WINDOW: &str = "--new-window";
pub(crate) const FLAG_NEW_WINDOW_SHORT: &str = "-n";
const FLAG_COLORS: &str = "--colors";
const FLAG_GAME: &str = "--game";
const FLAG_SEED: &str = "--seed";
const FLAG_LANG: &str = "--lang";
const FLAG_PRIORITY: &str = "--priority";
#[cfg(feature = "dev-bridge")]
const FLAG_DEV_BRIDGE: &str = "--dev-bridge";
#[cfg(feature = "dev-bridge")]
const FLAG_DEV_LOG: &str = "--dev-log";
#[cfg(feature = "dev-bridge")]
const FLAG_DEV_SCRIPT: &str = "--dev-script";
#[cfg(feature = "dev-bridge")]
const FLAG_DEV_OUT: &str = "--dev-out";
#[cfg(feature = "dev-bridge")]
const FLAG_DEV_VIEWPORT: &str = "--dev-viewport";
#[cfg(feature = "dev-bridge")]
const FLAG_DEV_STRICT: &str = "--dev-strict";

/// Color depth argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorArg {
    Ansi16,
    Ansi256,
    TrueColor,
}

/// Terminal size given with `--dev-viewport <cols>x<rows>`.
#[cfg(feature = "dev-bridge")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevViewport {
    pub cols: u16,
    pub rows: u16,
}

/// Parsed command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cli {
    pub show_version: bool,
    pub show_help: bool,
    pub ascii: bool,
    pub new_window: bool,
    pub colors: Option<ColorArg>,
    pub game: Option<Variant>,
    pub seed: Option<u64>,
    pub lang: Option<Locale>,
    /// `--fullscreen` / `-f` / `-fs` (`Some(true)`) or `--no-fullscreen` (`Some(false)`); the last one given wins.
    pub full_screen: Option<bool>,
    /// `--priority <level>`: the process priority for this run, whatever the setting says.
    pub priority: Option<ProcessPriority>,
    #[cfg(feature = "dev-bridge")]
    pub dev_bridge: bool,
    #[cfg(feature = "dev-bridge")]
    pub dev_log: Option<PathBuf>,
    #[cfg(feature = "dev-bridge")]
    pub dev_script: Option<PathBuf>,
    #[cfg(feature = "dev-bridge")]
    pub dev_out: Option<PathBuf>,
    #[cfg(feature = "dev-bridge")]
    pub dev_viewport: Option<DevViewport>,
    #[cfg(feature = "dev-bridge")]
    pub dev_strict: bool,
}

impl Cli {
    /// Returns whether any developer bridge or script mode was selected.
    #[cfg(feature = "dev-bridge")]
    pub fn is_dev_mode(&self) -> bool {
        self.dev_bridge || self.dev_script.is_some()
    }
}

/// Command-line parsing error. Its text comes from the `cli.error_*` keys, in the language the
/// usage line around it uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    UnknownArgument(String),
    UnknownGame(String),
    UnknownLanguage(String),
    MissingValue(&'static str),
    InvalidValue {
        flag: &'static str,
        value: String,
    },
    #[cfg(feature = "dev-bridge")]
    Requires {
        flag: &'static str,
        required: &'static str,
    },
    #[cfg(feature = "dev-bridge")]
    Conflicts {
        flag: &'static str,
        other: &'static str,
    },
}

impl CliError {
    /// The text of the error in the current locale.
    pub fn localized(&self) -> String {
        match self {
            CliError::UnknownArgument(argument) => {
                i18n::tf("cli.error_unknown", &[("arg", argument.as_str())])
            }
            CliError::UnknownGame(game) => {
                let list = game_list();
                i18n::tf(
                    "cli.error_unknown_game",
                    &[("game", game.as_str()), ("list", list.as_str())],
                )
            }
            CliError::UnknownLanguage(language) => {
                let list = locale_list();
                i18n::tf(
                    "cli.error_unknown_language",
                    &[("lang", language.as_str()), ("list", list.as_str())],
                )
            }
            CliError::MissingValue(flag) => i18n::tf("cli.error_missing_value", &[("flag", flag)]),
            CliError::InvalidValue { flag, value } => i18n::tf(
                "cli.error_invalid_value",
                &[("value", value.as_str()), ("flag", flag)],
            ),
            #[cfg(feature = "dev-bridge")]
            CliError::Requires { flag, required } => i18n::tf(
                "cli.error_requires",
                &[("flag", flag), ("required", required)],
            ),
            #[cfg(feature = "dev-bridge")]
            CliError::Conflicts { flag, other } => {
                i18n::tf("cli.error_conflicts", &[("flag", flag), ("other", other)])
            }
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.localized())
    }
}

impl std::error::Error for CliError {}

fn parse_colors(val: &str) -> Option<ColorArg> {
    match val {
        "16" => Some(ColorArg::Ansi16),
        "256" => Some(ColorArg::Ansi256),
        "truecolor" => Some(ColorArg::TrueColor),
        _ => None,
    }
}

fn game_list() -> String {
    Variant::ALL
        .iter()
        .map(|variant| variant.spec().name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn locale_list() -> String {
    Locale::offered()
        .iter()
        .map(|locale| locale.id())
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn parse_language(tag: &str) -> Option<Locale> {
    if let Some(exact) = Locale::offered()
        .into_iter()
        .find(|locale| locale.id().eq_ignore_ascii_case(tag))
    {
        return Some(exact);
    }
    Locale::from_language_tag(tag).filter(|locale| locale.is_complete())
}

/// The language of the last valid `--lang` on the line, for the error messages printed before
/// the arguments are parsed.
pub fn requested_locale(args: &[String]) -> Option<Locale> {
    let mut found = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if arg == FLAG_LANG
            && let Some(value) = it.next()
            && let Some(locale) = parse_language(value)
        {
            found = Some(locale);
        }
    }
    found
}

#[cfg(feature = "dev-bridge")]
fn parse_viewport(val: &str) -> Option<DevViewport> {
    let (cols, rows) = val.split_once('x')?;
    let cols = cols.parse::<u16>().ok().filter(|&n| n > 0)?;
    let rows = rows.parse::<u16>().ok().filter(|&n| n > 0)?;
    Some(DevViewport { cols, rows })
}

/// Parses command-line arguments.
///
/// The iterator `args` must exclude the program name.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Cli, CliError> {
    let mut cli = Cli::default();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        parse_flag(&mut cli, arg, &mut it)?;
    }
    #[cfg(feature = "dev-bridge")]
    validate_dev_flags(&cli)?;
    Ok(cli)
}

fn parse_flag<I: Iterator<Item = String>>(
    cli: &mut Cli,
    arg: String,
    it: &mut I,
) -> Result<(), CliError> {
    match arg.as_str() {
        "--version" | "-V" => cli.show_version = true,
        "--help" | "-h" => cli.show_help = true,
        "--ascii" => cli.ascii = true,
        FLAG_NEW_WINDOW | FLAG_NEW_WINDOW_SHORT => cli.new_window = true,
        "--fullscreen" | "-f" | "-fs" => cli.full_screen = Some(true),
        "--no-fullscreen" => cli.full_screen = Some(false),
        #[cfg(feature = "dev-bridge")]
        FLAG_DEV_BRIDGE => cli.dev_bridge = true,
        #[cfg(feature = "dev-bridge")]
        FLAG_DEV_LOG => cli.dev_log = Some(path_value(it, FLAG_DEV_LOG)?),
        #[cfg(feature = "dev-bridge")]
        FLAG_DEV_SCRIPT => cli.dev_script = Some(path_value(it, FLAG_DEV_SCRIPT)?),
        #[cfg(feature = "dev-bridge")]
        FLAG_DEV_OUT => cli.dev_out = Some(path_value(it, FLAG_DEV_OUT)?),
        #[cfg(feature = "dev-bridge")]
        FLAG_DEV_VIEWPORT => {
            let val = it.next().ok_or(CliError::MissingValue(FLAG_DEV_VIEWPORT))?;
            let viewport = parse_viewport(&val).ok_or(CliError::InvalidValue {
                flag: FLAG_DEV_VIEWPORT,
                value: val,
            })?;
            cli.dev_viewport = Some(viewport);
        }
        #[cfg(feature = "dev-bridge")]
        FLAG_DEV_STRICT => cli.dev_strict = true,
        FLAG_COLORS => {
            let val = it.next().ok_or(CliError::MissingValue(FLAG_COLORS))?;
            let color = parse_colors(&val).ok_or(CliError::InvalidValue {
                flag: FLAG_COLORS,
                value: val,
            })?;
            cli.colors = Some(color);
        }
        FLAG_GAME => {
            let val = it.next().ok_or(CliError::MissingValue(FLAG_GAME))?;
            let variant = Variant::from_slug(&val).ok_or(CliError::UnknownGame(val))?;
            cli.game = Some(variant);
        }
        FLAG_SEED => {
            let val = it.next().ok_or(CliError::MissingValue(FLAG_SEED))?;
            let seed = val.parse::<u64>().map_err(|_err| CliError::InvalidValue {
                flag: FLAG_SEED,
                value: val,
            })?;
            cli.seed = Some(seed);
        }
        FLAG_LANG => {
            let val = it.next().ok_or(CliError::MissingValue(FLAG_LANG))?;
            let locale = parse_language(&val).ok_or(CliError::UnknownLanguage(val))?;
            cli.lang = Some(locale);
        }
        FLAG_PRIORITY => {
            let val = it.next().ok_or(CliError::MissingValue(FLAG_PRIORITY))?;
            let level = ProcessPriority::from_flag_name(&val).ok_or(CliError::InvalidValue {
                flag: FLAG_PRIORITY,
                value: val,
            })?;
            cli.priority = Some(level);
        }
        _ => return Err(CliError::UnknownArgument(arg)),
    }
    Ok(())
}

#[cfg(feature = "dev-bridge")]
fn validate_dev_flags(cli: &Cli) -> Result<(), CliError> {
    check_dev_script_flags(cli)?;
    if cli.dev_log.is_some() && !cli.dev_bridge {
        return Err(CliError::Requires {
            flag: FLAG_DEV_LOG,
            required: FLAG_DEV_BRIDGE,
        });
    }
    reject_dev_mode_with_start(cli)
}

#[cfg(feature = "dev-bridge")]
fn reject_dev_mode_with_start(cli: &Cli) -> Result<(), CliError> {
    if !cli.is_dev_mode() {
        return Ok(());
    }
    let other = if cli.dev_script.is_some() {
        FLAG_DEV_SCRIPT
    } else {
        FLAG_DEV_BRIDGE
    };
    if cli.game.is_some() {
        return Err(CliError::Conflicts {
            flag: FLAG_GAME,
            other,
        });
    }
    if cli.lang.is_some() {
        return Err(CliError::Conflicts {
            flag: FLAG_LANG,
            other,
        });
    }
    Ok(())
}

#[cfg(feature = "dev-bridge")]
fn path_value<I: Iterator<Item = String>>(
    it: &mut I,
    flag: &'static str,
) -> Result<PathBuf, CliError> {
    let val = it.next().ok_or(CliError::MissingValue(flag))?;
    if val.is_empty() {
        return Err(CliError::InvalidValue { flag, value: val });
    }
    Ok(PathBuf::from(val))
}

#[cfg(feature = "dev-bridge")]
fn check_dev_script_flags(cli: &Cli) -> Result<(), CliError> {
    if cli.dev_script.is_none() {
        if cli.dev_out.is_some() {
            return Err(CliError::Requires {
                flag: FLAG_DEV_OUT,
                required: FLAG_DEV_SCRIPT,
            });
        }
        if cli.dev_viewport.is_some() {
            return Err(CliError::Requires {
                flag: FLAG_DEV_VIEWPORT,
                required: FLAG_DEV_SCRIPT,
            });
        }
        if cli.dev_strict {
            return Err(CliError::Requires {
                flag: FLAG_DEV_STRICT,
                required: FLAG_DEV_SCRIPT,
            });
        }
        return Ok(());
    }
    if cli.dev_bridge {
        return Err(CliError::Conflicts {
            flag: FLAG_DEV_SCRIPT,
            other: FLAG_DEV_BRIDGE,
        });
    }
    if cli.dev_log.is_some() {
        return Err(CliError::Conflicts {
            flag: FLAG_DEV_SCRIPT,
            other: FLAG_DEV_LOG,
        });
    }
    if cli.dev_out.is_none() {
        return Err(CliError::Requires {
            flag: FLAG_DEV_SCRIPT,
            required: FLAG_DEV_OUT,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "dev-bridge"))]
mod dev_script_tests;
