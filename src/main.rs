//! Entry point of the `oxysol` binary: arguments, paths, logging, the panic hook, storage, and
//! then the terminal interface.

use std::fs::File;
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
use oxysol::paths::AppPaths;
use oxysol::priority::{Native, ProcessControl, SystemPriority};
use oxysol::snapshot::FileExporter;
use oxysol::solver::ThreadSolver;
use oxysol::storage::SqliteStorage;
use oxysol::theme::load_user_theme;
use oxysol::{logging, new_window, panic_hook, seed};
use oxysol_tui::app::{ConsoleFont, DisplayDeps, DisplayFacts, NullConsoleFont, PriorityDeps};
use oxysol_tui::caps::{self, ColorDepth, Platform, TerminalCaps};
use oxysol_tui::i18n::{self, Locale};
use oxysol_tui::settings::TerminalKind;
use oxysol_tui::{Deps, NullSolver, Solver, Zone};
use time::UtcOffset;
use time::error::IndeterminateOffset;

fn main() -> ExitCode {
    i18n::set_locale(startup_locale());
    let raw: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse(raw.iter().cloned()) {
        Ok(args) => {
            #[cfg(feature = "dev-bridge")]
            if !args.show_help && !args.show_version && args.is_dev_mode() {
                return oxysol::dev_bridge::entry::run_cli(&args);
            }
            finish(launch(&args, &raw))
        }
        Err(error) => finish(Err(AppError::from(error))),
    }
}

fn finish(outcome: Result<(), AppError>) -> ExitCode {
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let code = report(&error);
            if console::should_pause(true, console::owns_window(), console::stdin_is_terminal()) {
                console::wait_for_enter();
            }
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
    let _log = start_logging(&paths, level.as_deref());
    let context = new_window::Context::current(raw)?;
    tracing::info!(exe = %context.exe.display(), "opening oXySol in a new console window");
    new_window::open(&context)?;
    Ok(())
}

fn start_logging(paths: &AppPaths, level: Option<&str>) -> Option<File> {
    match logging::start(paths, level) {
        Ok(file) => Some(file),
        Err(_) => {
            let path = paths.log_file().display().to_string();
            write_stderr(&i18n::tf("cli.log_unavailable", &[("path", path.as_str())]));
            None
        }
    }
}

fn start(args: &Cli) -> Result<(), AppError> {
    let local_offset = read_local_offset();
    let paths = AppPaths::detect()?;
    let level = std::env::var(logging::LEVEL_VARIABLE).ok();
    let diagnostics = start_logging(&paths, level.as_deref());
    panic_hook::install(paths.log_file(), diagnostics);
    if console::owns_window() {
        console::widen_owned_window();
    }
    tracing::info!(
        version = env!("OXYSOL_VERSION"),
        data_dir = %paths.data_dir().display(),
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
    panic_hook::panic_if_requested();
    let zone = zone_of(local_offset);
    let storage = SqliteStorage::open(&paths).map_err(|error| {
        tracing::error!(target: "oxysol::critical", %error, "the database cannot be opened");
        AppError::from(error)
    })?;
    let caps = terminal_caps(args);
    let user_theme = load_user_theme(&paths);
    let native: Arc<dyn Native> = Arc::new(SystemPriority);
    let deps = Deps {
        storage: Box::new(storage),
        audio: audio::create_with_seed(&caps, seed::fresh()),
        clipboard: Box::new(SystemClipboard::new(caps.remote)),
        exporter: Box::new(FileExporter::new(paths.data_dir(), zone)),
        caps,
        seeds: Box::new(seed::fresh),
        celebration_seed: seed::fresh(),
        start_seed: args.seed,
        sound_styles: audio::style_list(),
        user_theme,
        solver: start_solver(Arc::clone(&native)),
        display: display_deps(args, native),
        version: env!("OXYSOL_VERSION"),
        zone,
        catalog: oxysol_core::Catalog::STANDARD,
    };
    oxysol_tui::run(deps).map_err(|error| {
        tracing::error!(%error, "the terminal interface stopped");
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
            tracing::info!(%error, "the local UTC offset is unknown; the statistics stay in UTC");
            Zone::Utc
        }
    }
}

fn display_deps(args: &Cli, native: Arc<dyn Native>) -> DisplayDeps {
    let kind = display::terminal_kind(platform(), &|key: &str| std::env::var(key).ok());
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
            tracing::warn!(%error, "no solver thread; deals are never proven winnable");
            Box::new(NullSolver::default())
        }
    }
}

fn terminal_caps(args: &Cli) -> TerminalCaps {
    let mut caps = caps::detect(&|key: &str| std::env::var(key).ok(), platform());
    if args.ascii {
        caps.unicode = false;
    }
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

fn startup_locale() -> Locale {
    let system = system_language_tag();
    let env = environment_tags();
    let env_refs = [env[0].as_deref(), env[1].as_deref(), env[2].as_deref()];
    pick_startup_locale(saved_locale(), system.as_deref(), &env_refs)
}

/// The language of the first messages: the saved language of the game, else the language of the
/// system, else `LC_ALL`, `LC_MESSAGES` and `LANG` in that order, else English. A source naming
/// no known language is skipped; a saved language the game cannot fully offer falls back to the
/// source locale, as the game itself does.
fn pick_startup_locale(
    saved: Option<Locale>,
    system: Option<&str>,
    env: &[Option<&str>; 3],
) -> Locale {
    if let Some(saved) = saved {
        return saved.or_source();
    }
    for tag in std::iter::once(system).chain(env.iter().copied()).flatten() {
        if let Some(locale) = Locale::from_language_tag(tag) {
            return locale.or_source();
        }
    }
    Locale::EnUs
}

fn environment_tags() -> [Option<String>; 3] {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
}

fn saved_locale() -> Option<Locale> {
    AppPaths::detect()
        .ok()
        .and_then(|paths| saved_locale_at(&paths.database_file()))
}

fn saved_locale_at(file: &Path) -> Option<Locale> {
    use rusqlite::OptionalExtension;
    if !file.is_file() {
        return None;
    }
    let conn =
        rusqlite::Connection::open_with_flags(file, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .ok()?;
    let json: Option<String> = conn
        .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
            row.get(0)
        })
        .optional()
        .ok()?;
    json.as_deref().and_then(saved_locale_in)
}

fn saved_locale_in(text: &str) -> Option<Locale> {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()?
        .get("locale")?
        .as_str()
        .and_then(Locale::from_id)
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "the locale calls have no safe wrapper in std and the crate avoids windows-sys"
)]
fn system_language_tag() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(locale: u32, name: *mut u16, count: i32, flags: u32) -> i32;
    }
    // SAFETY: `buffer` holds 85 wchars, the API writes at most that many including the null, and `written` counts them.
    unsafe {
        let mut buffer = [0u16; 85];
        let written = LCIDToLocaleName(
            u32::from(GetUserDefaultUILanguage()),
            buffer.as_mut_ptr(),
            85,
            0,
        );
        if written <= 1 {
            return None;
        }
        let name = String::from_utf16_lossy(&buffer[..usize::try_from(written - 1).ok()?]);
        (!name.is_empty()).then_some(name)
    }
}

#[cfg(not(windows))]
fn system_language_tag() -> Option<String> {
    None
}

fn print_stdout(text: &str) -> Result<(), AppError> {
    writeln!(io::stdout(), "{text}")?;
    Ok(())
}

fn write_stderr(text: &str) {
    if let Err(write_error) = writeln!(io::stderr(), "{text}") {
        tracing::warn!(%write_error, "stderr cannot be written");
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
        AppError::Storage(_) => i18n::t("cli.storage_failed").into_owned(),
        AppError::Terminal(_) => i18n::t("cli.terminal_failed").into_owned(),
        AppError::Output(_) => i18n::t("cli.output_failed").into_owned(),
    };
    write_stderr(&text);
    error.exit_code()
}

#[cfg(test)]
mod main_tests;
