//! The header row of the board at 120 columns: one cell free at its right edge, the seed click
//! target under its text, and the corner of the latest earned achievement.

use std::collections::BTreeMap;

use oxysol_core::FreeCellRules;
use oxysol_core::achievements::ids;

use super::*;
use crate::text::width as cell_width;

const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const SEED: u64 = 5;

#[test]
fn the_header_keeps_its_last_column_free_at_120_columns() {
    let storage = MemoryStorage {
        achievements: BTreeMap::from([(ids::FIRST_GAME.to_owned(), 1_700_000_000_000)]),
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, TRUE_COLOR, 120, 40);
    h.app.apply(Effect::Start {
        variant: FREECELL,
        seed: Some(SEED),
        undo_allowed: true,
    });
    let header = h.lines().into_iter().next().unwrap_or_default();
    assert!(
        header.contains("First game"),
        "the corner badge is drawn: {header:?}"
    );
    assert!(
        header.ends_with(' '),
        "the last column stays free: {header:?}"
    );
}

#[test]
fn a_click_on_the_seed_in_the_header_copies_it_at_120_columns() {
    let mut h = start(FREECELL, SEED);
    let header = h.lines().into_iter().next().unwrap_or_default();
    let Some(byte) = header.find("seed 5") else {
        unreachable!("the header names the seed: {header}")
    };
    let column = u16::try_from(cell_width(&header[..byte]) + cell_width("seed ")).unwrap_or(0);
    h.click(column, 0);
    assert_eq!(h.clipboard.borrow().copies, ["free_cell 5"]);
}
