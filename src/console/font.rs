//! The font size of the classic Windows console. Ctrl+Plus, Ctrl+Minus and Ctrl+0 reach the game only
//! in a console that has no zoom of its own; there the game makes the font 2 pixels larger or smaller
//! or returns it to the size it started with. Only the size changes, the face stays. The TUI asks
//! through `ConsoleFont`; [`FontZoom`] answers with the pure step of [`target_height`] and a
//! [`Console`], the one place that talks to the system.

use std::cell::Cell;
use std::io;

use super::card_font;
use oxysol_tui::app::{CardFontState, ConsoleFont, FontStep, fitted_font_size};

/// The pixels a larger or a smaller font differs by.
pub const STEP: i16 = 2;
/// The smallest font height the game asks for, in pixels.
pub const MIN_HEIGHT: i16 = 8;
/// The largest font height the game asks for, in pixels.
pub const MAX_HEIGHT: i16 = 72;
/// UTF-16 buffer length of `CONSOLE_FONT_INFOEX::FaceName` (`LF_FACESIZE`), including the null
/// terminator.
pub(super) const LF_FACESIZE: usize = 32;
/// Width `0` asks the console to derive cell width proportionally from the requested height.
const AUTO_FONT_WIDTH: i16 = 0;

/// The font of a console, as `CONSOLE_FONT_INFOEX` describes it without its own size field. The face
/// is kept as the system gave it, so setting a font back never changes the face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontInfo {
    pub index: u32,
    pub width: i16,
    pub height: i16,
    pub family: u32,
    pub weight: u32,
    pub face: [u16; LF_FACESIZE],
}

impl FontInfo {
    fn cell_size(&self) -> Option<(u16, u16)> {
        let width = u16::try_from(self.width).ok().filter(|width| *width > 0)?;
        let height = u16::try_from(self.height)
            .ok()
            .filter(|height| *height > 0)?;
        Some((width, height))
    }
}

/// What the game needs from a console window. [`ClassicConsole`] implements it for the classic Windows
/// console; the tests use a fake.
pub trait Console {
    /// The font the console shows now.
    fn font(&self) -> io::Result<FontInfo>;
    /// Makes the console show `font`.
    fn set_font(&mut self, font: &FontInfo) -> io::Result<()>;
    /// How many cells (columns, rows) the screen would hold with a font of `height` pixels, or
    /// `None` when the console does not tell it.
    fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> {
        let _ = height;
        None
    }
}

/// How many cells the screen holds at `target_height`, scaled from the largest window
/// `largest` at the current font height: a taller font fits proportionally fewer cells.
fn cells_at_height(
    largest: (u16, u16),
    current_height: u16,
    target_height: u16,
) -> Option<(u16, u16)> {
    if largest.0 == 0 || largest.1 == 0 || current_height == 0 || target_height == 0 {
        return None;
    }
    let scaled = |cells: u16| {
        u16::try_from(u32::from(cells) * u32::from(current_height) / u32::from(target_height))
            .unwrap_or(u16::MAX)
    };
    Some((scaled(largest.0), scaled(largest.1)))
}

/// The font height `step` leads to from `current`, or `None` when nothing would change: at a limit,
/// or already at the start size.
pub fn target_height(start: i16, current: i16, step: FontStep) -> Option<i16> {
    let target = match step {
        FontStep::Larger => current.saturating_add(STEP).min(MAX_HEIGHT),
        FontStep::Smaller => current.saturating_sub(STEP).max(MIN_HEIGHT),
        FontStep::Reset => start,
    };
    (target != current).then_some(target)
}

/// Changes the font size of a [`Console`] and remembers the font it started with.
pub struct FontZoom {
    console: Box<dyn Console>,
    start: FontInfo,
    saved: Option<FontInfo>,
    card_active: bool,
    dirty: bool,
    /// Whether the last read gave no cell size. Every drawn frame asks, so only a change is logged.
    cell_size_missing: Cell<bool>,
}

impl FontZoom {
    /// Reads the font the console has now as the size to return to. `None` when it cannot be read,
    /// for example when the output is not a console.
    pub fn new(console: Box<dyn Console>) -> Option<Self> {
        match console.font() {
            Ok(start) => Some(Self {
                console,
                start,
                saved: None,
                card_active: false,
                dirty: false,
                cell_size_missing: Cell::new(false),
            }),
            Err(error) => {
                tracing::info!(
                    error = &error as &dyn std::error::Error,
                    "the console font cannot be read; no font zoom"
                );
                None
            }
        }
    }

    fn change(&mut self, step: FontStep) -> io::Result<bool> {
        let mut font = self.console.font()?;
        let Some(height) = target_height(self.start.height, font.height, step) else {
            return Ok(false);
        };
        font.height = height;
        font.width = match step {
            FontStep::Reset => self.start.width,
            FontStep::Larger | FontStep::Smaller => AUTO_FONT_WIDTH,
        };
        self.console.set_font(&font)?;
        self.dirty = true;
        Ok(true)
    }
}

impl ConsoleFont for FontZoom {
    fn step(&mut self, step: FontStep) -> bool {
        match self.change(step) {
            Ok(changed) => {
                tracing::debug!(?step, changed, "the console font size was asked to change");
                changed
            }
            Err(error) => {
                tracing::info!(
                    ?step,
                    error = &error as &dyn std::error::Error,
                    "the console refused the font size"
                );
                false
            }
        }
    }

    fn cell_size(&self) -> Option<(u16, u16)> {
        let font = match self.console.font() {
            Ok(font) => font,
            Err(error) => {
                if !self.cell_size_missing.replace(true) {
                    tracing::debug!(
                        error = &error as &dyn std::error::Error,
                        "the console font cannot be read for cell size"
                    );
                }
                return None;
            }
        };
        let size = font.cell_size();
        if size.is_none() && !self.cell_size_missing.get() {
            tracing::debug!(
                width = font.width,
                height = font.height,
                "the console font cell size is unusable"
            );
        }
        self.cell_size_missing.set(size.is_none());
        size
    }

    fn use_card_font(&mut self, on: bool) -> CardFontState {
        self.dirty = true;
        if on {
            let state = card_font::apply(&mut *self.console, &mut self.saved);
            self.card_active = state == CardFontState::Active;
            state
        } else {
            self.card_active = false;
            card_font::restore_face(&mut *self.console, &mut self.saved);
            CardFontState::Off
        }
    }

    fn use_face(&mut self, face: Option<&str>) -> CardFontState {
        if self.card_active {
            tracing::debug!(
                ?face,
                "keeping the active card font instead of applying a console face"
            );
            return CardFontState::Off;
        }
        self.dirty = true;
        match face {
            Some(name) => card_font::apply_face(&mut *self.console, &mut self.saved, name),
            None => {
                card_font::restore_face(&mut *self.console, &mut self.saved);
                CardFontState::Off
            }
        }
    }

    fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> {
        self.console.cells_for_height(height)
    }

    fn use_size(&mut self, height: Option<u16>) -> bool {
        let fitted = height.map(|asked| {
            fitted_font_size(asked, |candidate| self.console.cells_for_height(candidate))
        });
        let result = self.console.font().and_then(|mut font| {
            match fitted.and_then(|height| i16::try_from(height).ok()) {
                Some(height) => {
                    font.height = height;
                    font.width = AUTO_FONT_WIDTH;
                }
                None => {
                    font.height = self.start.height;
                    font.width = self.start.width;
                }
            }
            self.console.set_font(&font)
        });
        match result {
            Ok(()) => {
                self.dirty = true;
                tracing::debug!(?height, ?fitted, "the console font size was applied");
                true
            }
            Err(error) => {
                tracing::info!(
                    ?height,
                    error = &error as &dyn std::error::Error,
                    "the console refused the font size"
                );
                false
            }
        }
    }
}

impl Drop for FontZoom {
    /// Sets the font back that the game changed (card font, face, or size from Settings or the keys), so the
    /// console is left as it was found.
    fn drop(&mut self) {
        if self.dirty || self.saved.is_some() {
            self.saved = None;
            card_font::put_back(&mut *self.console, &self.start);
        }
    }
}

/// The console window of this process, through the system's console font calls.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClassicConsole;

impl Console for ClassicConsole {
    fn font(&self) -> io::Result<FontInfo> {
        platform::font()
    }

    fn set_font(&mut self, font: &FontInfo) -> io::Result<()> {
        platform::set_font(font)
    }

    fn cells_for_height(&self, height: u16) -> Option<(u16, u16)> {
        let current = self.font().ok()?.cell_size()?;
        let (_, largest) = super::sizing::grid_and_largest()?;
        cells_at_height(largest, current.1, height)
    }
}

/// `GetCurrentConsoleFontEx` and `SetCurrentConsoleFontEx` on the standard output of the process.
#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "the console font calls have no safe wrapper in std and the crate avoids windows-sys"
)]
mod platform {
    use std::io::{self, Write};
    use std::mem::size_of;
    use std::os::windows::io::{AsRawHandle, RawHandle};

    use super::{FontInfo, LF_FACESIZE};

    type Handle = RawHandle;

    #[repr(C)]
    struct ConsoleFontInfoEx {
        size: u32,
        font: u32,
        width: i16,
        height: i16,
        family: u32,
        weight: u32,
        face: [u16; LF_FACESIZE],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentConsoleFontEx(
            output: Handle,
            maximum_window: i32,
            info: *mut ConsoleFontInfoEx,
        ) -> i32;
        fn SetCurrentConsoleFontEx(
            output: Handle,
            maximum_window: i32,
            info: *const ConsoleFontInfoEx,
        ) -> i32;
    }

    fn raw_size() -> u32 {
        u32::try_from(size_of::<ConsoleFontInfoEx>()).unwrap_or(0)
    }

    pub fn font() -> io::Result<FontInfo> {
        let mut raw = ConsoleFontInfoEx {
            size: raw_size(),
            font: 0,
            width: 0,
            height: 0,
            family: 0,
            weight: 0,
            face: [0; LF_FACESIZE],
        };
        let output = io::stdout().as_raw_handle();
        // SAFETY: `output` is the process's stdout handle (null or redirected only fails); `raw` is a writable, sized CONSOLE_FONT_INFOEX that outlives the call.
        let read = unsafe { GetCurrentConsoleFontEx(output, 0, &mut raw) };
        if read == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(FontInfo {
            index: raw.font,
            width: raw.width,
            height: raw.height,
            family: raw.family,
            weight: raw.weight,
            face: raw.face,
        })
    }

    pub fn set_font(font: &FontInfo) -> io::Result<()> {
        let raw = ConsoleFontInfoEx {
            size: raw_size(),
            font: font.index,
            width: font.width,
            height: font.height,
            family: font.family,
            weight: font.weight,
            face: font.face,
        };
        io::stdout().flush()?;
        let output = io::stdout().as_raw_handle();
        // SAFETY: `output` is the process's stdout handle (null or redirected only fails); `raw` is a sized, fully initialized CONSOLE_FONT_INFOEX that outlives the call.
        let accepted = unsafe { SetCurrentConsoleFontEx(output, 0, &raw) };
        if accepted == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// Without a console API the game cannot change a font.
#[cfg(not(windows))]
mod platform {
    use std::io;

    use super::FontInfo;

    pub fn font() -> io::Result<FontInfo> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn set_font(_font: &FontInfo) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(test)]
pub(super) mod tests;
