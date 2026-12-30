//! Entry point of the `oxysol` binary: arguments, paths, logging, the panic hook, storage, and
//! then the terminal interface.

use std::error::Error;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use oxysol::about;
use oxysol::audio;
use oxysol::cli::{self, Cli, ColorArg};
use oxysol::clipboard::SystemClipboard;
use oxysol::console::font::{ClassicConsole, FontZoom};
use oxysol::console::{self, display};
use oxysol::error::AppError;
use oxysol::logging::LoggingError;
use oxysol::new_window::NewWindowError;
use oxysol::panic_hook::{PANIC_AT_START, PANIC_IN_GAME};
use oxysol::paths::{self, AppPaths};
use oxysol::priority::{Native, ProcessControl, SystemPriority};
use oxysol::snapshot::FileExporter;
use oxysol::solver::ThreadSolver;
use oxysol::storage::SqliteStorage;
use oxysol::theme::load_user_theme;
use oxysol::{logging, new_window, panic_hook, seed};
use oxysol_tui::caps::{self, ColorDepth, Platform, TerminalCaps};
use oxysol_tui::i18n;
use oxysol_tui::settings::TerminalKind;
use oxysol_tui::{ConsoleFont, DisplayDeps, DisplayFacts, NullConsoleFont, PriorityDeps};
use oxysol_tui::{Deps, NullSolver, Solver, StorageError, Zone};
use time::UtcOffset;
use time::error::IndeterminateOffset;

fn main() -> ExitCode {
    i18n::set_locale(startup_locale::startup_locale());
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if let Some(locale) = cli::requested_locale(&raw) {
        i18n::set_locale(locale);
    }
    match cli::parse(raw.iter().cloned()) {
        Ok(args) => {
            #[cfg(feature = "dev-bridge")]
            if !args.show_help && !args.show_version && args.is_dev_mode() {
                return oxysol::dev_bridge::entry::run_cli(&args);
            }
            finish(console::hold_after_panic(
                || launch(&args, &raw),
                console::pause_after_failure,
            ))
        }
        Err(error) => finish(Err(AppError::from(error))),
    }
}

fn finish(outcome: Result<(), AppError>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let code = report(&error);
            console::pause_after_failure();
            code
        }
    }
}

fn launch(args: &Cli, raw: &[String]) -> Result<(), AppError> {
    if args.show_help {
        return print_stdout(&i18n::t("cli.help"));
    }
    if args.show_version {
        return print_stdout(&about::version_text());
    }
    if args.new_window {
        return relaunch(raw);
    }
    start(args)
}

fn relaunch(raw: &[String]) -> Result<(), AppError> {
    let paths = AppPaths::detect()?;
    let level = std::env::var(logging::LEVEL_VARIABLE).ok();
    let _log = start_logging(&paths, level.as_deref(), true);
    open_new_window(raw).map_err(|error| {
        log_new_window_failure(&error);
        AppError::from(error)
    })
}

fn open_new_window(raw: &[String]) -> Result<(), NewWindowError> {
    let mut context = new_window::Context::current(raw)?;
    context.env.push((
        logging::RELAUNCH_VARIABLE.to_owned(),
        logging::RELAUNCH_VALUE.to_owned(),
    ));
    tracing::info!(exe = %paths::file_name(&context.exe), "opening oXySol in a new console window");
    new_window::open(&context)
}

fn log_new_window_failure(error: &NewWindowError) {
    tracing::error!(
        error = error as &dyn std::error::Error,
        "no new console window could be opened"
    );
}

fn start_logging(
    paths: &AppPaths,
    level: Option<&str>,
    rotate: bool,
) -> Option<logging::LogHandle> {
    match logging::start(paths, level, rotate) {
        Ok(handle) => Some(handle),
        Err(error) => {
            write_stderr(&log_unavailable_text(&paths.log_file(), &error));
            None
        }
    }
}

fn log_unavailable_text(log_file: &Path, error: &LoggingError) -> String {
    let path = log_file.display().to_string();
    let cause = error
        .source()
        .map_or_else(|| error.to_string(), ToString::to_string);
    i18n::tf(
        "cli.log_unavailable",
        &[("path", path.as_str()), ("error", cause.as_str())],
    )
}

fn start(args: &Cli) -> Result<(), AppError> {
    let local_offset = read_local_offset();
    let paths = AppPaths::detect()?;
    let level = std::env::var(logging::LEVEL_VARIABLE).ok();
    let diagnostics = start_logging(&paths, level.as_deref(), !logging::relaunched());
    panic_hook::install(paths.log_file(), diagnostics);
    let kind = display::detect_terminal_kind(platform(), &|key: &str| std::env::var(key).ok());
    if console::owns_window() && kind == TerminalKind::ClassicConsole {
        console::widen_owned_window();
    }
    tracing::info!(
        version = env!("OXYSOL_VERSION"),
        storage_mode = %paths.mode().name(),
        "oXySol starting"
    );
    if let Some(seed) = args.seed {
        tracing::info!(seed, "seed given on the command line");
    }
    if let Some(level) = args.priority {
        tracing::info!(
            level = level.flag_name(),
            "priority given on the command line"
        );
    }
    panic_hook::panic_if_requested(PANIC_AT_START);
    let zone = zone_of(local_offset);
    let storage = SqliteStorage::open(&paths).map_err(|error| {
        tracing::error!(
            target: "oxysol::critical",
            error = &error as &dyn std::error::Error,
            "the database cannot be opened"
        );
        AppError::from(error)
    })?;
    let caps = terminal_caps(args);
    let user_theme = load_user_theme(&paths);
    let native: Arc<dyn Native> = Arc::new(SystemPriority);
    let deps = Deps {
        storage: Box::new(storage),
        audio: audio::create_with_seed(&caps, seed::fresh()),
        clipboard: Box::new(SystemClipboard::new(caps.remote)),
        exporter: Box::new(FileExporter::new_in(paths.data_dir(), zone, paths.mode())),
        caps,
        seeds: Box::new(seed::fresh),
        unix_ms: Box::new(oxysol::storage::now_millis),
        seasons_follow_date: true,
        celebration_seed: seed::fresh(),
        start_seed: args.seed,
        start_game: args.game,
        start_locale: args.lang,
        start_ascii: args.ascii,
        sound_styles: audio::style_list(),
        user_theme,
        solver: start_solver(Arc::clone(&native)),
        display: display_deps(args, native, kind),
        version: env!("OXYSOL_VERSION"),
        zone,
        catalog: oxysol_core::Catalog::STANDARD,
    };
    oxysol_tui::run(deps, || panic_hook::panic_if_requested(PANIC_IN_GAME)).map_err(|error| {
        tracing::error!(
            error = &error as &dyn std::error::Error,
            "the terminal interface stopped"
        );
        AppError::from(error)
    })
}

/// The system's offset from UTC. It is read first in `start`, before any thread exists, because the
/// `time` crate refuses to read the local offset on some Unix systems once threads are running.
fn read_local_offset() -> Result<UtcOffset, IndeterminateOffset> {
    UtcOffset::current_local_offset()
}

/// The zone of the statistics history; without a known offset the history stays in UTC, and the
/// heading says so.
fn zone_of(offset: Result<UtcOffset, IndeterminateOffset>) -> Zone {
    match offset {
        Ok(offset) => Zone::Local {
            minutes: i32::from(offset.whole_minutes()),
        },
        Err(error) => {
            tracing::info!(
                error = &error as &dyn std::error::Error,
                "the local UTC offset is unknown; the statistics stay in UTC"
            );
            Zone::Utc
        }
    }
}

fn display_deps(args: &Cli, native: Arc<dyn Native>, kind: TerminalKind) -> DisplayDeps {
    DisplayDeps {
        display: Box::new(display::ConsoleWindow::default()),
        facts: DisplayFacts {
            owns_window: console::owns_window(),
            kind,
            flag: args.full_screen,
        },
        font: console_font(kind),
        priority: PriorityDeps {
            control: Box::new(ProcessControl::new(native)),
            flag: args.priority,
        },
    }
}

/// The font zoom of the classic Windows console; every other terminal zooms its font by itself.
fn console_font(kind: TerminalKind) -> Box<dyn ConsoleFont> {
    if kind != TerminalKind::ClassicConsole {
        return Box::new(NullConsoleFont);
    }
    match FontZoom::new(Box::new(ClassicConsole)) {
        Some(zoom) => Box::new(zoom),
        None => Box::new(NullConsoleFont),
    }
}

fn start_solver(native: Arc<dyn Native>) -> Box<dyn Solver> {
    match ThreadSolver::spawn_with(native) {
        Ok(solver) => Box::new(solver),
        Err(error) => {
            tracing::warn!(
                error = &error as &dyn std::error::Error,
                "no solver thread; deals are never proven winnable"
            );
            Box::new(NullSolver::default())
        }
    }
}

fn terminal_caps(args: &Cli) -> TerminalCaps {
    let mut caps = caps::detect(&|key: &str| std::env::var(key).ok(), platform());
    if let Some(color) = args.colors {
        caps.color = color_depth(color);
    }
    caps
}

fn platform() -> Platform {
    if cfg!(windows) {
        Platform::Windows
    } else if cfg!(target_os = "macos") {
        Platform::MacOs
    } else {
        Platform::Linux
    }
}

fn color_depth(color: ColorArg) -> ColorDepth {
    match color {
        ColorArg::Ansi16 => ColorDepth::Ansi16,
        ColorArg::Ansi256 => ColorDepth::Ansi256,
        ColorArg::TrueColor => ColorDepth::TrueColor,
    }
}

fn print_stdout(text: &str) -> Result<(), AppError> {
    writeln!(io::stdout(), "{text}")?;
    Ok(())
}

fn write_stderr(text: &str) {
    if let Err(write_error) = writeln!(io::stderr(), "{text}") {
        tracing::warn!(
            error = &write_error as &dyn std::error::Error,
            "stderr cannot be written"
        );
    }
}

fn storage_error_text(cause: &StorageError) -> String {
    if matches!(cause, StorageError::Incompatible { .. }) {
        i18n::t("cli.storage_newer").into_owned()
    } else {
        i18n::t("cli.storage_failed").into_owned()
    }
}

fn report(error: &AppError) -> ExitCode {
    let text = match error {
        AppError::Arguments(cause) => {
            let detail = cause.to_string();
            i18n::tf("cli.usage_error", &[("error", detail.as_str())])
        }
        AppError::NewWindow(cause) => {
            let tried = cause.tried();
            i18n::tf("cli.new_window_failed", &[("tried", tried.as_str())])
        }
        AppError::Paths(_) => i18n::t("cli.paths_failed").into_owned(),
        AppError::Storage(cause) => storage_error_text(cause),
        AppError::Terminal(_) => i18n::t("cli.terminal_failed").into_owned(),
        AppError::Output(_) => i18n::t("cli.output_failed").into_owned(),
    };
    write_stderr(&text);
    error.exit_code()
}

mod startup_locale;

#[cfg(test)]
mod main_tests;

#[cfg(test)]
mod test_support;
