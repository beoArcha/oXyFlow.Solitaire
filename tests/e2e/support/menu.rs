//! Reading the main menu and the pages of "New game from seed" as they are drawn.

use super::harness::Harness;

/// The rows at the top of the main menu that belong to the language selector and its tooltip.
const SELECTOR_ROWS: usize = 5;

/// The label with the focus marker, outside the language selector.
pub(crate) fn focused(h: &mut Harness) -> Option<String> {
    let lines = h.lines();
    let above_the_keys = SELECTOR_ROWS..lines.len() - 1;
    lines[above_the_keys].iter().find_map(|line| {
        let (_, label) = line.split_once("► ")?;
        label
            .split("  ")
            .next()
            .map(|label| label.trim().to_owned())
    })
}

/// Whether the language selector has the focus: only then it shows both of its arrows.
pub(crate) fn selector_focused(h: &mut Harness) -> bool {
    h.lines().iter().any(|line| line.starts_with(" ◄ "))
}
