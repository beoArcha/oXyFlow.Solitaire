//! The last table that was fitted at 256 colours. That fit walks the whole palette and takes more
//! than a millisecond, while every frame asks for the same table several times.

use std::cell::Cell;

use super::{TableColour, Theme};

#[derive(Clone, Copy)]
struct Fitted {
    around: Theme,
    colour: TableColour,
    felt: Theme,
}

thread_local! {
    static LAST: Cell<Option<Fitted>> = const { Cell::new(None) };
}

/// The theme `around` with the table `colour`: the last one again when both are the same, else the
/// answer of `fit`.
pub(super) fn get_or_fit(
    around: &Theme,
    colour: TableColour,
    fit: impl FnOnce(&Theme, TableColour) -> Theme,
) -> Theme {
    if let Some(last) = LAST.get()
        && last.colour == colour
        && last.around == *around
    {
        return last.felt;
    }
    let felt = fit(around, colour);
    LAST.set(Some(Fitted {
        around: *around,
        colour,
        felt,
    }));
    felt
}
