//! The Windows console sizing calls: the console output handle, the largest window the screen
//! allows, the screen buffer and the window rectangle.

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Coord {
    x: i16,
    y: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SmallRect {
    left: i16,
    top: i16,
    right: i16,
    bottom: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct ConsoleScreenBufferInfo {
    size: Coord,
    cursor_position: Coord,
    attributes: u16,
    window: SmallRect,
    maximum_window_size: Coord,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *const c_void,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: *mut c_void,
    ) -> *mut c_void;
    fn CloseHandle(object: *mut c_void) -> i32;
    fn GetConsoleMode(console_handle: *mut c_void, mode: *mut u32) -> i32;
    fn SetConsoleMode(console_handle: *mut c_void, mode: u32) -> i32;
    fn WriteConsoleA(
        console_output: *mut c_void,
        buffer: *const u8,
        chars_to_write: u32,
        chars_written: *mut u32,
        reserved: *mut c_void,
    ) -> i32;
    fn GetConsoleScreenBufferInfo(
        console_output: *mut c_void,
        info: *mut ConsoleScreenBufferInfo,
    ) -> i32;
    fn GetLargestConsoleWindowSize(console_output: *mut c_void) -> Coord;
    fn SetConsoleScreenBufferSize(console_output: *mut c_void, size: Coord) -> i32;
    fn SetConsoleWindowInfo(
        console_output: *mut c_void,
        absolute: i32,
        console_window: *const SmallRect,
    ) -> i32;
}

const GENERIC_READ_WRITE: u32 = 0xC000_0000;
const FILE_SHARE_READ_WRITE: u32 = 0x0000_0003;
const OPEN_EXISTING: u32 = 3;
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
const INVALID_HANDLE_VALUE: *mut c_void = (-1_isize) as *mut c_void;
const ABSOLUTE_WINDOW_RECT: i32 = 1;
const CONOUT: [u16; 8] = [
    b'C' as u16,
    b'O' as u16,
    b'N' as u16,
    b'O' as u16,
    b'U' as u16,
    b'T' as u16,
    b'$' as u16,
    0,
];

struct OwnedHandle(*mut c_void);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: `self.0` is the open handle `CreateFileW` returned; only this drop closes it.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub(super) struct ConsoleHandle {
    stdout: OwnedHandle,
    buffer: Coord,
    pub(super) current: (u16, u16),
    pub(super) largest: (u16, u16),
}

fn u16_pair(x: i32, y: i32) -> Option<(u16, u16)> {
    if x <= 0 || y <= 0 {
        return None;
    }
    Some((u16::try_from(x).ok()?, u16::try_from(y).ok()?))
}

fn window_size_of(info: &ConsoleScreenBufferInfo) -> Option<(u16, u16)> {
    u16_pair(
        i32::from(info.window.right) - i32::from(info.window.left) + 1,
        i32::from(info.window.bottom) - i32::from(info.window.top) + 1,
    )
}

pub(super) fn query_console() -> Option<ConsoleHandle> {
    // SAFETY: `CONOUT` is null-terminated UTF-16 `"CONOUT$"`, the flags are valid constants, both other pointers may be null.
    let raw = unsafe {
        CreateFileW(
            CONOUT.as_ptr(),
            GENERIC_READ_WRITE,
            FILE_SHARE_READ_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if raw.is_null() || raw == INVALID_HANDLE_VALUE {
        tracing::debug!("the active console output handle is not available");
        return None;
    }
    let stdout = OwnedHandle(raw);
    let mut info = ConsoleScreenBufferInfo::default();
    // SAFETY: `stdout.0` is open until `stdout` drops; `info` is a writable CONSOLE_SCREEN_BUFFER_INFO that outlives the call.
    if unsafe { GetConsoleScreenBufferInfo(stdout.0, &mut info) } == 0 {
        tracing::debug!("failed to read console screen buffer info");
        return None;
    }
    let current = window_size_of(&info)?;
    // SAFETY: `stdout.0` is an open console handle; the COORD comes back by value, (0, 0) on failure.
    let max = unsafe { GetLargestConsoleWindowSize(stdout.0) };
    let largest = u16_pair(i32::from(max.x), i32::from(max.y))?;
    Some(ConsoleHandle {
        stdout,
        buffer: info.size,
        current,
        largest,
    })
}

fn window_size(stdout: *mut c_void) -> Option<(u16, u16)> {
    let mut info = ConsoleScreenBufferInfo::default();
    // SAFETY: `stdout` is the open handle of the caller's `ConsoleHandle`; `info` is a writable CONSOLE_SCREEN_BUFFER_INFO that outlives the call.
    if unsafe { GetConsoleScreenBufferInfo(stdout, &mut info) } == 0 {
        return None;
    }
    window_size_of(&info)
}

fn set_buffer(stdout: *mut c_void, size: Coord) -> bool {
    // SAFETY: `stdout` is the open handle of the caller's `ConsoleHandle`; `size` goes by value and a bad one only fails.
    let ok = unsafe { SetConsoleScreenBufferSize(stdout, size) } != 0;
    if !ok {
        tracing::debug!(
            x = size.x,
            y = size.y,
            "failed to set console screen buffer size"
        );
    }
    ok
}

fn resize_with_vt(stdout: *mut c_void, target: (u16, u16)) -> bool {
    let mut mode = 0_u32;
    // SAFETY: `stdout` is the open handle of the caller's `ConsoleHandle`; `mode` is a writable u32 that outlives the call.
    if unsafe { GetConsoleMode(stdout, &mut mode) } == 0 {
        return false;
    }
    let vt_mode = mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
    // SAFETY: `stdout` is the same open handle; `vt_mode` only adds a documented output flag.
    if vt_mode != mode && unsafe { SetConsoleMode(stdout, vt_mode) } == 0 {
        return false;
    }
    let seq = format!("\x1b[8;{};{}t", target.1, target.0);
    let Ok(len) = u32::try_from(seq.len()) else {
        return false;
    };
    let mut written = 0_u32;
    // SAFETY: `stdout` is the same open handle, `seq` is valid for `len` bytes, `written` is a writable u32, the last pointer must be null.
    if unsafe {
        WriteConsoleA(
            stdout,
            seq.as_ptr(),
            len,
            &mut written,
            std::ptr::null_mut(),
        )
    } == 0
    {
        return false;
    }
    window_size(stdout) == Some(target)
}

/// Gives the window `target` columns and rows. In the alternate screen buffer the console can accept
/// `SetConsoleWindowInfo` and leave the window as it was, so the size is read back before it counts.
pub(super) fn apply_window_size(
    handle: &ConsoleHandle,
    target: (u16, u16),
    exact_buffer: bool,
) -> bool {
    let (Ok(target_x), Ok(target_y)) = (i16::try_from(target.0), i16::try_from(target.1)) else {
        return false;
    };
    let safe_buffer = Coord {
        x: handle.buffer.x.max(target_x),
        y: handle.buffer.y.max(target_y),
    };
    if safe_buffer != handle.buffer && !set_buffer(handle.stdout.0, safe_buffer) {
        return false;
    }
    let rect = SmallRect {
        left: 0,
        top: 0,
        right: target_x - 1,
        bottom: target_y - 1,
    };
    // SAFETY: `handle` keeps `stdout.0` open; `rect` is a SMALL_RECT that outlives the call and fits within `safe_buffer`.
    let accepted =
        unsafe { SetConsoleWindowInfo(handle.stdout.0, ABSOLUTE_WINDOW_RECT, &rect) } != 0;
    let refusal = (!accepted).then(std::io::Error::last_os_error);
    let resized = accepted && window_size(handle.stdout.0) == Some(target);
    if !resized && !resize_with_vt(handle.stdout.0, target) {
        tracing::debug!(
            target_x,
            target_y,
            accepted,
            error = refusal
                .as_ref()
                .map(|error| error as &dyn std::error::Error),
            "failed to resize console window"
        );
        return false;
    }
    let exact = Coord {
        x: target_x,
        y: target_y,
    };
    if exact_buffer
        && exact != safe_buffer
        && !set_buffer(handle.stdout.0, exact)
        && !resize_with_vt(handle.stdout.0, target)
    {
        tracing::debug!(
            target_x,
            target_y,
            "VT fallback resize did not apply the exact buffer size"
        );
    }
    true
}
