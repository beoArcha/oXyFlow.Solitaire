//! Fitting the grid of character cells to the console window after the size of a cell changed.
//!
//! The classic console works out the grid only when the rectangle of its window changes. In an
//! ordinary window a new font changes that rectangle, because the window follows the grid. A
//! full-screen or maximised window keeps its rectangle, so the console goes on with the old number
//! of cells: with a smaller font they fill only the top left corner, with a larger one they run off
//! the screen. An ordinary window whose grid outgrows the screen is cut off in the same way.
//!
//! The size calls of the console refuse such a window. Making it one pixel shorter and putting it
//! back makes the console work out the grid itself, exactly as it does when it enters full screen.
//! That is done to any fixed window, but only a window opened for the game ever gets another size.

use std::io;

use super::sizing::{self, fit_window};
use oxysol_tui::app::WindowFit;

/// How the console window is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    /// Not at all: the console belongs to another program that draws it, such as an editor.
    Hidden,
    /// As a button on the task bar; its rectangle is not the one it will have again.
    Minimised,
    /// In full screen or maximised, so its rectangle does not follow the grid.
    Fixed,
    /// In a rectangle that follows the grid.
    Ordinary,
}

/// What the console window looks like when the size of a cell has changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowFacts {
    pub state: WindowState,
    /// Whether the window was opened for the game. The size of any other one is the player's.
    pub owned: bool,
    /// The columns and rows the window has now.
    pub grid: (u16, u16),
    /// The most columns and rows the screen can show in the current font.
    pub largest: (u16, u16),
}

/// What has to be done so that the grid fits the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// The window has followed the font, or it is not the game's to fit.
    Keep,
    /// The window has to be shown again first.
    Wait,
    /// The console has to work out the grid from the rectangle of the window.
    Renew,
    /// The window gets this many columns and rows.
    Resize((u16, u16)),
}

/// A window made smaller because the screen could not show the whole of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cut {
    whole: (u16, u16),
    shown: (u16, u16),
}

/// Fits the grid to the window, and remembers the size of a window it had to cut, so a smaller font
/// brings that size back.
#[derive(Debug, Default)]
pub struct GridFitter {
    cut: Option<Cut>,
    renewed: bool,
}

impl GridFitter {
    /// The size the window would have on a screen large enough. A window that no longer has the size
    /// it was cut to was resized by the player, and that size counts.
    fn whole(&self, grid: (u16, u16)) -> (u16, u16) {
        self.cut
            .filter(|cut| cut.shown == grid)
            .map_or(grid, |cut| cut.whole)
    }

    fn fit(&self, facts: WindowFacts) -> Fit {
        match facts.state {
            WindowState::Hidden => return Fit::Keep,
            WindowState::Minimised => return Fit::Wait,
            WindowState::Fixed => return Fit::Renew,
            WindowState::Ordinary if !facts.owned => return Fit::Keep,
            WindowState::Ordinary => {}
        }
        match fit_window(self.whole(facts.grid), facts.largest) {
            Some(target) if target != facts.grid => Fit::Resize(target),
            _ => Fit::Keep,
        }
    }

    fn resized(&mut self, before: (u16, u16), shown: (u16, u16)) {
        let whole = self.whole(before);
        self.cut = (shown != whole).then_some(Cut { whole, shown });
    }

    /// Fits the grid to the console window if it does not follow the font by itself.
    pub fn refit(&mut self) -> WindowFit {
        self.try_refit().unwrap_or_else(|error| {
            tracing::debug!(
                error = &error as &dyn std::error::Error,
                "the console grid could not be fitted to its window"
            );
            WindowFit::Kept
        })
    }

    /// Fits the grid once more after the old font came back, if the game ever worked it out anew: the
    /// console would otherwise keep the grid of the game's font for the player's shell.
    pub fn refit_at_exit(&mut self) {
        if self.renewed {
            self.refit();
        }
    }

    fn try_refit(&mut self) -> io::Result<WindowFit> {
        let window = platform::window()?;
        let (grid, largest) = sizing::grid_and_largest().ok_or(io::ErrorKind::NotFound)?;
        let facts = WindowFacts {
            state: platform::state(window)?,
            owned: super::owns_window(),
            grid,
            largest,
        };
        let fit = self.fit(facts);
        if fit != Fit::Wait {
            tracing::debug!(?facts, ?fit, "the size of a console cell changed");
        }
        match fit {
            Fit::Keep => Ok(WindowFit::Kept),
            Fit::Wait => Ok(WindowFit::Later),
            Fit::Renew => {
                platform::renew_rectangle(window)?;
                self.renewed = true;
                Ok(WindowFit::Changed)
            }
            Fit::Resize((columns, rows)) => {
                sizing::set_owned_window_size(columns, rows);
                let shown = sizing::grid_and_largest().map_or(grid, |(shown, _)| shown);
                self.resized(grid, shown);
                Ok(if shown == grid {
                    WindowFit::Kept
                } else {
                    WindowFit::Changed
                })
            }
        }
    }
}

/// The size `(width, height)` in pixels of a window one pixel shorter than the given one, or `None`
/// for a window too small to shrink.
#[cfg(any(windows, test))]
fn one_pixel_shorter((width, height): (i32, i32)) -> Option<(i32, i32)> {
    (width > 0 && height > 1).then_some((width, height - 1))
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "the window calls have no safe wrapper in std and the crate avoids windows-sys"
)]
mod platform {
    use std::ffi::c_void;
    use std::io;

    use super::{WindowState, one_pixel_shorter};
    use crate::console::display;

    type Window = *mut c_void;

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleWindow() -> Window;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsWindowVisible(window: Window) -> i32;
        fn IsIconic(window: Window) -> i32;
        fn IsZoomed(window: Window) -> i32;
        fn GetWindowRect(window: Window, rect: *mut Rect) -> i32;
        fn SetWindowPos(
            window: Window,
            insert_after: Window,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            flags: u32,
        ) -> i32;
        fn SetThreadDpiAwarenessContext(context: isize) -> isize;
    }

    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE: isize = -3;

    /// Makes this thread measure windows in real pixels until dropped. In scaled ones the window
    /// could come back a pixel smaller than it was.
    struct RealPixels {
        previous: isize,
    }

    impl RealPixels {
        fn enter() -> Self {
            // SAFETY: the argument is a documented context constant; the call changes only this thread and returns 0 when it fails.
            let previous =
                unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE) };
            Self { previous }
        }
    }

    impl Drop for RealPixels {
        fn drop(&mut self) {
            if self.previous != 0 {
                // SAFETY: `previous` is the context the same call returned for this thread.
                unsafe { SetThreadDpiAwarenessContext(self.previous) };
            }
        }
    }

    pub fn window() -> io::Result<Window> {
        // SAFETY: GetConsoleWindow takes no arguments and returns this console's window or null.
        let window = unsafe { GetConsoleWindow() };
        if window.is_null() {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(window)
    }

    pub fn state(window: Window) -> io::Result<WindowState> {
        // SAFETY: `window` is the non-null console window; a closed one only gives 0.
        let (visible, minimised, maximised) = unsafe {
            (
                IsWindowVisible(window) != 0,
                IsIconic(window) != 0,
                IsZoomed(window) != 0,
            )
        };
        Ok(if !visible {
            WindowState::Hidden
        } else if minimised {
            WindowState::Minimised
        } else if maximised || display::is_full_screen()? {
            WindowState::Fixed
        } else {
            WindowState::Ordinary
        })
    }

    /// Makes the window one pixel shorter and puts it back. A taller one is refused in full screen.
    /// An error means the window was not touched; one that did not come back is only logged.
    pub fn renew_rectangle(window: Window) -> io::Result<()> {
        let _real_pixels = RealPixels::enter();
        let before = size(window)?;
        let shorter = one_pixel_shorter(before).ok_or(io::ErrorKind::InvalidInput)?;
        resize(window, shorter)?;
        let restored = resize(window, before).and_then(|()| size(window));
        if !matches!(&restored, Ok(after) if *after == before) {
            tracing::info!(
                ?before,
                ?restored,
                "the console window did not get its height back"
            );
        }
        Ok(())
    }

    fn size(window: Window) -> io::Result<(i32, i32)> {
        let mut rect = Rect::default();
        // SAFETY: `window` is the non-null console window; `rect` is a writable RECT that outlives the call.
        if unsafe { GetWindowRect(window, &mut rect) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((rect.right - rect.left, rect.bottom - rect.top))
    }

    fn resize(window: Window, (width, height): (i32, i32)) -> io::Result<()> {
        let flags = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
        // SAFETY: `window` is the non-null console window (a closed one only fails); the null `insert_after` is ignored under SWP_NOZORDER.
        if unsafe { SetWindowPos(window, std::ptr::null_mut(), 0, 0, width, height, flags) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// Without a console API there is no window to fit.
#[cfg(not(windows))]
mod platform {
    use std::ffi::c_void;
    use std::io;

    use super::WindowState;

    type Window = *mut c_void;

    pub fn window() -> io::Result<Window> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn state(_window: Window) -> io::Result<WindowState> {
        Err(io::ErrorKind::Unsupported.into())
    }

    pub fn renew_rectangle(_window: Window) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LARGEST: (u16, u16) = (286, 51);

    fn facts(state: WindowState, grid: (u16, u16)) -> WindowFacts {
        WindowFacts {
            state,
            owned: true,
            grid,
            largest: LARGEST,
        }
    }

    #[test]
    fn a_window_the_game_does_not_own_keeps_its_size_but_a_fixed_one_is_fitted() {
        let fitter = GridFitter::default();
        let foreign = |state| WindowFacts {
            owned: false,
            ..facts(state, (379, 72))
        };
        assert_eq!(fitter.fit(foreign(WindowState::Ordinary)), Fit::Keep);
        assert_eq!(fitter.fit(foreign(WindowState::Fixed)), Fit::Renew);
    }

    #[test]
    fn a_hidden_window_is_left_alone_and_a_minimised_one_waits() {
        let fitter = GridFitter::default();
        for owned in [true, false] {
            let window = |state| WindowFacts {
                owned,
                ..facts(state, (379, 72))
            };
            assert_eq!(fitter.fit(window(WindowState::Hidden)), Fit::Keep);
            assert_eq!(fitter.fit(window(WindowState::Minimised)), Fit::Wait);
        }
    }

    #[test]
    fn a_window_without_room_is_never_made_shorter() {
        assert_eq!(one_pixel_shorter((100, 50)), Some((100, 49)));
        assert_eq!(one_pixel_shorter((100, 1)), None);
        assert_eq!(one_pixel_shorter((0, 50)), None);
    }

    #[test]
    fn a_window_that_keeps_its_rectangle_is_always_fitted() {
        for grid in [(379, 72), (130, 40), LARGEST] {
            assert_eq!(
                GridFitter::default().fit(facts(WindowState::Fixed, grid)),
                Fit::Renew,
                "{grid:?}"
            );
        }
    }

    #[test]
    fn an_ordinary_window_is_cut_only_when_its_grid_outgrows_the_screen() {
        let fitter = GridFitter::default();
        assert_eq!(
            fitter.fit(facts(WindowState::Ordinary, (130, 40))),
            Fit::Keep
        );
        assert_eq!(fitter.fit(facts(WindowState::Ordinary, LARGEST)), Fit::Keep);
        assert_eq!(
            fitter.fit(facts(WindowState::Ordinary, (287, 40))),
            Fit::Resize((286, 40))
        );
        assert_eq!(
            fitter.fit(facts(WindowState::Ordinary, (130, 60))),
            Fit::Resize((130, 51))
        );
    }

    #[test]
    fn a_cut_window_gets_its_size_back_in_a_smaller_font() {
        let mut fitter = GridFitter::default();
        fitter.resized((130, 60), (130, 25));
        assert_eq!(
            fitter.fit(facts(WindowState::Ordinary, (130, 25))),
            Fit::Resize((130, 51))
        );
        fitter.resized((130, 25), (130, 51));
        let roomy = WindowFacts {
            largest: (382, 72),
            ..facts(WindowState::Ordinary, (130, 51))
        };
        assert_eq!(fitter.fit(roomy), Fit::Resize((130, 60)));
        fitter.resized((130, 51), (130, 60));
        assert_eq!(fitter.cut, None);
    }

    #[test]
    fn a_size_the_player_gave_a_cut_window_counts() {
        let mut fitter = GridFitter::default();
        fitter.resized((130, 60), (130, 25));
        assert_eq!(
            fitter.fit(facts(WindowState::Ordinary, (110, 33))),
            Fit::Keep
        );
    }
}
