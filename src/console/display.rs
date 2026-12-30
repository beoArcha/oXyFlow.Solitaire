//! Full screen of the console window: the kind of terminal the game runs in and the switch the TUI
//! asks for through `ConsoleDisplay`. Only the classic Windows console can be switched by the
//! game; every other terminal gets a hint that names its own key.

use std::io;

use super::refit::GridFitter;
use oxysol_tui::caps::Platform;
use oxysol_tui::settings::TerminalKind;
use oxysol_tui::{ConsoleDisplay, WindowFit};

/// Environment variable set by Windows Terminal to identify its sessions.
pub(crate) const WT_SESSION_VARIABLE: &str = "WT_SESSION";

/// Window class of the classic Windows console host.
pub(crate) const CLASSIC_CONSOLE_WINDOW_CLASS: &str = "ConsoleWindowClass";

/// Window class of a pseudo console host (ConPTY), such as Windows Terminal.
pub(crate) const PSEUDO_CONSOLE_WINDOW_CLASS: &str = "PseudoConsoleWindow";

/// The kind of terminal on `platform`. `env` reads an environment variable. On Windows, the
/// console window class decides when known: `ConsoleWindowClass` is the classic console even if
/// `WT_SESSION` was inherited, and `PseudoConsoleWindow` is treated as Windows Terminal even
/// without `WT_SESSION`. Otherwise `WT_SESSION` decides.
pub fn terminal_kind(
    platform: Platform,
    env: &dyn Fn(&str) -> Option<String>,
    window_class: Option<&str>,
) -> TerminalKind {
    match platform {
        Platform::Windows => match window_class {
            Some(PSEUDO_CONSOLE_WINDOW_CLASS) => TerminalKind::WindowsTerminal,
            Some(CLASSIC_CONSOLE_WINDOW_CLASS) => TerminalKind::ClassicConsole,
            _ if env(WT_SESSION_VARIABLE).is_some() => TerminalKind::WindowsTerminal,
            _ => TerminalKind::ClassicConsole,
        },
        Platform::MacOs => TerminalKind::MacOs,
        Platform::Linux => TerminalKind::Linux,
    }
}

/// Detects the kind of terminal the running process is attached to.
pub fn detect_terminal_kind(
    platform: Platform,
    env: &dyn Fn(&str) -> Option<String>,
) -> TerminalKind {
    let window_class = (platform == Platform::Windows)
        .then(platform::console_window_class)
        .flatten();
    terminal_kind(platform, env, window_class.as_deref())
}

/// Confirms that the console's reported full-screen state matches the requested switch.
#[cfg(any(windows, test))]
fn verify_mode_result(requested: bool, actual: io::Result<bool>) -> io::Result<()> {
    if actual? == requested {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "the console did not change full-screen mode",
        ))
    }
}

/// The console window of this process. It leaves full screen again when dropped, if it entered it,
/// so a console that was not the game's own is returned as it was found.
#[derive(Debug, Default)]
pub struct ConsoleWindow {
    entered: bool,
    grid: GridFitter,
}

impl ConsoleDisplay for ConsoleWindow {
    fn set_full_screen(&mut self, on: bool) -> bool {
        match switch(on) {
            Ok(()) => {
                self.entered = on;
                tracing::info!(on, "the console switched full screen");
                true
            }
            Err(error) => {
                tracing::debug!(
                    on,
                    error = &error as &dyn std::error::Error,
                    "the console refused to switch full screen"
                );
                false
            }
        }
    }

    fn set_window_size(&mut self, columns: u16, rows: u16) -> bool {
        let applied = crate::console::set_owned_window_size(columns, rows);
        if applied {
            tracing::info!(columns, rows, "the console window size was applied");
        } else {
            tracing::debug!(columns, rows, "the console refused the window size");
        }
        applied
    }

    fn refit_window(&mut self) -> WindowFit {
        self.grid.refit()
    }
}

impl Drop for ConsoleWindow {
    fn drop(&mut self) {
        if self.entered
            && let Err(error) = switch(false)
        {
            tracing::debug!(
                error = &error as &dyn std::error::Error,
                "the console stayed in full screen at exit"
            );
        }
        self.grid.refit_at_exit();
    }
}

/// Whether the console of this process shows full screen now, whoever switched it.
#[cfg(windows)]
pub(super) fn is_full_screen() -> io::Result<bool> {
    platform::is_full_screen()
}

/// Switches the console of this process to full screen or back to its window. A console that is not
/// a classic one, or output that is redirected, refuses with an error.
fn switch(full_screen: bool) -> io::Result<()> {
    platform::switch(full_screen)
}

/// The classic Windows console: `SetConsoleDisplayMode` where the system implements it, otherwise
/// the Alt+Enter keystroke posted to the console window, which is what conhost itself handles.
#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "the console and window calls have no safe wrapper in std and the crate avoids windows-sys"
)]
mod platform {
    use std::io;
    use std::os::windows::io::{AsRawHandle, RawHandle};
    use std::thread;
    use std::time::Duration;

    type Handle = RawHandle;

    #[repr(C)]
    struct Coord {
        x: i16,
        y: i16,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleDisplayMode(output: Handle, flags: u32, new_dimensions: *mut Coord) -> i32;
        fn GetConsoleDisplayMode(mode: *mut u32) -> i32;
        fn GetConsoleWindow() -> Handle;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn PostMessageW(window: Handle, message: u32, w_param: usize, l_param: isize) -> i32;
        fn GetClassNameW(window: Handle, class_name: *mut u16, max_count: i32) -> i32;
    }

    const CONSOLE_FULLSCREEN_MODE: u32 = 1;
    const CONSOLE_WINDOWED_MODE: u32 = 2;
    const WINDOW_CLASS_BUFFER_LEN: usize = 64;
    const WM_SYSKEYDOWN: u32 = 0x0104;
    const WM_SYSKEYUP: u32 = 0x0105;
    const VK_RETURN: usize = 0x0D;
    const ENTER_SCAN_CODE: isize = 0x1C << 16;
    const ALT_CONTEXT: isize = 1 << 29;
    const KEY_UP_FLAGS: isize = 0b11 << 30;
    /// Maximum polls waiting for conhost to toggle full screen after posting Alt+Enter.
    const ALT_ENTER_POLL_ATTEMPTS: u32 = 25;
    /// Delay between consecutive full-screen state polls after posting Alt+Enter.
    const ALT_ENTER_POLL_INTERVAL: Duration = Duration::from_millis(20);

    enum DisplayModeError {
        Refused(io::Error),
        NotApplied(io::Error),
    }

    pub fn console_window_class() -> Option<String> {
        // SAFETY: GetConsoleWindow takes no arguments and returns this console's window or null.
        let window = unsafe { GetConsoleWindow() };
        if window.is_null() {
            return None;
        }
        let mut buffer = [0_u16; WINDOW_CLASS_BUFFER_LEN];
        let max_count = i32::try_from(buffer.len()).ok()?;
        // SAFETY: `window` is the non-null console window just returned; `buffer` holds `max_count` UTF-16 units and outlives the call.
        let len = unsafe { GetClassNameW(window, buffer.as_mut_ptr(), max_count) };
        if len <= 0 {
            return None;
        }
        let len = usize::try_from(len).ok()?;
        Some(String::from_utf16_lossy(&buffer[..len]))
    }

    pub fn switch(full_screen: bool) -> io::Result<()> {
        if console_window_class().as_deref() == Some(super::PSEUDO_CONSOLE_WINDOW_CLASS) {
            return Err(io::ErrorKind::Unsupported.into());
        }
        match set_display_mode(full_screen) {
            Ok(()) => Ok(()),
            Err(DisplayModeError::NotApplied(error)) => Err(error),
            Err(DisplayModeError::Refused(refused)) => {
                tracing::debug!(
                    error = &refused as &dyn std::error::Error,
                    "SetConsoleDisplayMode refused; trying Alt+Enter"
                );
                toggle_with_alt_enter(full_screen)
            }
        }
    }

    fn set_display_mode(full_screen: bool) -> Result<(), DisplayModeError> {
        let flags = if full_screen {
            CONSOLE_FULLSCREEN_MODE
        } else {
            CONSOLE_WINDOWED_MODE
        };
        let mut dimensions = Coord { x: 0, y: 0 };
        let output = io::stdout().as_raw_handle();
        // SAFETY: `output` is the process's stdout handle (null or redirected only fails); `dimensions` is a writable COORD that outlives the call.
        let accepted = unsafe { SetConsoleDisplayMode(output, flags, &mut dimensions) };
        if accepted == 0 {
            return Err(DisplayModeError::Refused(io::Error::last_os_error()));
        }
        super::verify_mode_result(full_screen, is_full_screen())
            .map_err(DisplayModeError::NotApplied)
    }

    pub fn is_full_screen() -> io::Result<bool> {
        let mut mode = 0_u32;
        // SAFETY: `mode` is a valid u32 that outlives the call and is only written through the pointer.
        let read = unsafe { GetConsoleDisplayMode(&mut mode) };
        if read == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(mode != 0)
    }

    fn post_alt_enter() -> io::Result<()> {
        // SAFETY: GetConsoleWindow takes no arguments and returns this console's window or null.
        let window = unsafe { GetConsoleWindow() };
        if window.is_null() {
            return Err(io::ErrorKind::NotFound.into());
        }
        let down = ALT_CONTEXT | ENTER_SCAN_CODE | 1;
        let up = KEY_UP_FLAGS | down;
        // SAFETY: `window` is the non-null handle just returned (a closed window only fails) and the messages carry plain integers.
        let posted = unsafe {
            PostMessageW(window, WM_SYSKEYDOWN, VK_RETURN, down) != 0
                && PostMessageW(window, WM_SYSKEYUP, VK_RETURN, up) != 0
        };
        if posted {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    fn toggle_with_alt_enter(full_screen: bool) -> io::Result<()> {
        if is_full_screen()? == full_screen {
            return Ok(());
        }
        post_alt_enter()?;
        for _ in 0..ALT_ENTER_POLL_ATTEMPTS {
            thread::sleep(ALT_ENTER_POLL_INTERVAL);
            if is_full_screen()? == full_screen {
                return Ok(());
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}

/// Without a console API the game cannot switch anything.
#[cfg(not(windows))]
mod platform {
    use std::io;

    pub fn console_window_class() -> Option<String> {
        None
    }

    pub fn switch(_full_screen: bool) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(test)]
mod tests;
