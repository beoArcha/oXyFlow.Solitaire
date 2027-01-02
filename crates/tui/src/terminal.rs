//! Terminal setup, the event loop and restoring the terminal on every exit path.

use std::cell::Cell;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor::{Hide, Show};
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use thiserror::Error;

use crate::app::{App, Deps};
use crate::clock::{Clock, INTERFACE_TICK, SystemClock};
use crate::input::Input;

/// An operational failure of the terminal: raw mode refused, output failed.
#[derive(Debug, Error)]
pub enum TuiError {
    #[error("terminal input or output failed")]
    Io(#[from] io::Error),
}

/// A step of restoring the terminal that failed; the other steps were tried all the same.
#[derive(Debug)]
pub struct RestoreFailure {
    pub step: &'static str,
    pub error: io::Error,
}

/// The name of a step for the log, and the step.
type RestoreStep = (&'static str, fn() -> io::Result<()>);

const RESTORE_STEPS: [RestoreStep; 5] = [
    ("show cursor", || execute!(io::stdout(), Show)),
    ("disable bracketed paste", || {
        execute!(io::stdout(), DisableBracketedPaste)
    }),
    ("disable mouse capture", || {
        execute!(io::stdout(), DisableMouseCapture)
    }),
    ("leave alternate screen", || {
        execute!(io::stdout(), LeaveAlternateScreen)
    }),
    ("disable raw mode", disable_raw_mode),
];

const WINDOWS_RESTORE_STEPS: [RestoreStep; 4] = [
    ("show cursor", || execute!(io::stdout(), Show)),
    ("disable mouse capture", || {
        execute!(io::stdout(), DisableMouseCapture)
    }),
    ("leave alternate screen", || {
        execute!(io::stdout(), LeaveAlternateScreen)
    }),
    ("disable raw mode", disable_raw_mode),
];

/// Whether bracketed paste is switched on: crossterm reports a paste as `Event::Paste` only on
/// Unix-like terminals, so Windows keeps the key-by-key way and never receives the mode.
const fn uses_bracketed_paste(windows: bool) -> bool {
    !windows
}

const fn restore_steps(bracketed_paste: bool) -> &'static [RestoreStep] {
    if bracketed_paste {
        &RESTORE_STEPS
    } else {
        &WINDOWS_RESTORE_STEPS
    }
}

/// Whether the terminal is in game mode now, and how to leave that mode.
///
/// Leaving a second time would move the cursor back to where the game started, so the shell prompt
/// would cover a message printed after the first time. The mode is therefore left only once, by
/// whoever comes first: the panic hook or the guard.
struct GameMode {
    entered: AtomicBool,
    steps: &'static [RestoreStep],
}

static GAME_MODE: GameMode = GameMode::new(restore_steps(uses_bracketed_paste(cfg!(windows))));

impl GameMode {
    const fn new(steps: &'static [RestoreStep]) -> Self {
        Self {
            entered: AtomicBool::new(false),
            steps,
        }
    }

    fn begin(&self) -> TerminalGuard<'_> {
        self.entered.store(true, Ordering::SeqCst);
        TerminalGuard { mode: self }
    }

    /// Tries every step, even if an earlier one failed, and returns the failures. It logs nothing:
    /// the panic hook may run while this thread holds the log writer, and logging would then block
    /// forever.
    fn end(&self) -> Vec<RestoreFailure> {
        if !self.entered.swap(false, Ordering::SeqCst) {
            return Vec::new();
        }
        self.steps
            .iter()
            .filter_map(|(step, run)| run().err().map(|error| RestoreFailure { step, error }))
            .collect()
    }
}

/// Ends the game mode when dropped, so every exit path (normal, error, unwinding panic) leaves the
/// terminal as it was found.
struct TerminalGuard<'a> {
    mode: &'a GameMode,
}

impl Drop for TerminalGuard<'_> {
    fn drop(&mut self) {
        for failure in self.mode.end() {
            tracing::warn!(
                step = failure.step,
                error = &failure.error as &dyn std::error::Error,
                "terminal restore step failed"
            );
        }
    }
}

fn enter_game_mode() -> io::Result<TerminalGuard<'static>> {
    enable_raw_mode()?;
    let guard = GAME_MODE.begin();
    execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture, Hide)?;
    if uses_bracketed_paste(cfg!(windows))
        && let Err(error) = execute!(io::stdout(), EnableBracketedPaste)
    {
        tracing::warn!(
            error = &error as &dyn std::error::Error,
            "bracketed paste could not be enabled"
        );
    }
    Ok(guard)
}

/// Restores the terminal if it is in game mode and does nothing otherwise. The panic hook calls it
/// before it prints its message, and must write the returned failures itself: nothing is logged here.
#[must_use = "the failed steps are logged nowhere else"]
pub fn restore_terminal() -> Vec<RestoreFailure> {
    GAME_MODE.end()
}

pub(crate) fn translate(event: Event) -> Input {
    match event {
        Event::Key(key) => Input::Key(key),
        Event::Mouse(mouse) => Input::Mouse(mouse),
        Event::Paste(text) => Input::Paste(text),
        Event::Resize(width, height) => Input::Resize(width, height),
        _ => Input::Tick,
    }
}

fn read_input(timeout: Duration) -> io::Result<Input> {
    if event::poll(timeout)? {
        Ok(translate(event::read()?))
    } else {
        Ok(Input::Tick)
    }
}

/// Handles one `input` at `clock.now()`, then draws while the application stays open.
/// Shared by [`drive`] and the headless driver.
pub(crate) fn step(
    app: &mut App,
    clock: &impl Clock,
    input: Input,
    draw: &mut impl FnMut(&mut App) -> io::Result<()>,
) -> io::Result<()> {
    app.handle(input, clock.now());
    if !app.should_quit() {
        draw(app)?;
    }
    Ok(())
}

/// The loop: draw, wait for one input, handle it, until the application wants to quit.
pub(crate) fn drive(
    app: &mut App,
    clock: &impl Clock,
    mut draw: impl FnMut(&mut App) -> io::Result<()>,
    mut next: impl FnMut() -> io::Result<Input>,
) -> io::Result<()> {
    if !app.should_quit() {
        draw(app)?;
    }
    while !app.should_quit() {
        let input = next()?;
        step(app, clock, input, &mut draw)?;
    }
    Ok(())
}

/// Runs the application on the real terminal until the player quits. `on_game_mode` is called once,
/// when the terminal is in game mode and before the first frame.
pub fn run(deps: Deps, on_game_mode: impl FnOnce()) -> Result<(), TuiError> {
    let mut app = App::new(deps, SystemClock.now());
    let _guard = enter_game_mode()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    on_game_mode();
    let wait = Cell::new(INTERFACE_TICK);
    drive(
        &mut app,
        &SystemClock,
        |app| {
            if app.take_redraw_all() {
                terminal.clear()?;
            }
            terminal.draw(|frame| app.draw(frame))?;
            wait.set(app.wait_for_input(SystemClock.now()));
            Ok(())
        },
        || read_input(wait.get()),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests;
