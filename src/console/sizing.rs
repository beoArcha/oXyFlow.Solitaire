//! The console window size: the size the game widens an owned window to, and the clamp for a size
//! chosen in Settings. The `win` module holds the Windows system calls that apply it.

/// Minimum width for an owned console window, fitting the guide panel.
pub const TARGET_COLUMNS: u16 = 130;

/// Minimum height for an owned console window.
pub const TARGET_ROWS: u16 = 30;

/// Returns the widened window size `(columns, rows)`, or `None` when no change is needed or possible.
pub fn widened(current: (u16, u16), largest: (u16, u16)) -> Option<(u16, u16)> {
    if largest.0 < TARGET_COLUMNS {
        return None;
    }
    if current.0 >= TARGET_COLUMNS && current.1 >= TARGET_ROWS {
        return None;
    }
    let width = current.0.max(TARGET_COLUMNS);
    let height = current.1.max(TARGET_ROWS);
    if width > largest.0 || height > largest.1 {
        return None;
    }
    Some((width, height))
}

/// Clamps a requested window size `(columns, rows)` to `largest`, or returns `None` when
/// either dimension is zero.
pub fn fit_window(requested: (u16, u16), largest: (u16, u16)) -> Option<(u16, u16)> {
    let columns = requested.0.min(largest.0);
    let rows = requested.1.min(largest.1);
    if columns == 0 || rows == 0 {
        return None;
    }
    Some((columns, rows))
}

/// Widens an owned console window to at least 130 columns and 30 rows if the screen allows it.
#[cfg(windows)]
pub fn widen_owned_window() {
    let Some(handle) = win::query_console() else {
        return;
    };
    let Some(target) = widened(handle.current, handle.largest) else {
        return;
    };
    if !win::apply_window_size(&handle, target, false) {
        tracing::debug!(
            columns = target.0,
            rows = target.1,
            "the owned console window could not be widened"
        );
    }
}

/// Resizing an owned console window is only implemented on Windows.
#[cfg(not(windows))]
pub fn widen_owned_window() {}

/// Requests `columns` by `rows` (clamped to the largest window that fits) for an owned classic
/// console window. Returns whether the resize was applied.
#[cfg(windows)]
pub fn set_owned_window_size(columns: u16, rows: u16) -> bool {
    if !super::owns_window() {
        return false;
    }
    let Some(handle) = win::query_console() else {
        return false;
    };
    let Some(target) = fit_window((columns, rows), handle.largest) else {
        return false;
    };
    win::apply_window_size(&handle, target, true)
}

/// Resizing an owned console window is only implemented on Windows.
#[cfg(not(windows))]
pub fn set_owned_window_size(_columns: u16, _rows: u16) -> bool {
    false
}

/// The size of the console window and the largest one the screen can show in the current font, both
/// in columns and rows.
#[cfg(windows)]
pub(super) fn grid_and_largest() -> Option<((u16, u16), (u16, u16))> {
    win::query_console().map(|handle| (handle.current, handle.largest))
}

/// The size of a console window can only be asked on Windows.
#[cfg(not(windows))]
pub(super) fn grid_and_largest() -> Option<((u16, u16), (u16, u16))> {
    None
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "Win32 console sizing APIs have no safe wrappers in std and the crate avoids windows-sys"
)]
mod win;
