//! The FreeCell family: the cells and the runs they carry, the suits of Baker's Game, the kings of
//! Eight Off and Seahaven Towers, and the win, by keys and by mouse.

use oxysol_core::{FreeCellCells, GameOptions, PileRef};
use oxysol_tui::Settings;

use crate::support::board::{assert_hidden, assert_shown, cards_in, folder, open_deal, returning};
use crate::support::deals::Deal;
use crate::support::deals::positions::{
    BAKERS_EMPTY_COLUMN, BAKERS_SUITS, EIGHT_OFF_EMPTY_COLUMN, EIGHT_OFF_RUN_LIMIT,
    FREECELL_FOUR_CELLS_LIMIT, FREECELL_RUN_OF_THREE, FREECELL_THREE_CELLS_LIMIT,
    FREECELL_TWO_CELLS_LIMIT, SEAHAVEN_EMPTY_COLUMN,
};
use crate::support::deals::wins::FREECELL_WIN;
use crate::support::harness::{Harness, MINIMUM_SIZE, Setup, WIDE_SIZE};
use crate::support::play::{Hand, REJECTED, assert_refuses, assert_takes, corners, win};

const NO_SPACE: &str = "× Illegal move: not enough free space.";

/// The badge of every number of cells but the usual four.
const BADGES: [(FreeCellCells, usize, &str); 3] = [
    (FreeCellCells::One, 1, "| 1 free cell |"),
    (FreeCellCells::Two, 2, "| 2 free cells |"),
    (FreeCellCells::Three, 3, "| 3 free cells |"),
];

fn with_cells(deal: Deal, cells: FreeCellCells) -> Deal {
    Deal {
        options: GameOptions {
            freecell_cells: cells,
            ..GameOptions::DEFAULT
        },
        ..deal
    }
}

/// Opens `deal` before its first move, with nothing beside the board.
fn as_dealt(folder: &tempfile::TempDir, deal: &Deal, size: (u16, u16)) -> Harness {
    let no_panels = |settings: &mut Settings| {
        settings.guide_panel = false;
        settings.moves_panel = false;
    };
    let setup = Setup {
        size,
        ..returning(no_panels)
    };
    open_deal(folder.path(), deal, setup, 0)
}

/// Asserts that `deal` starts with as many cells as each option says, beside four foundations.
fn assert_cells_follow_the_option(deal: impl Fn(FreeCellCells) -> Deal) {
    for (option, cells, badge) in BADGES {
        let folder = folder();
        let mut h = as_dealt(&folder, &deal(option), MINIMUM_SIZE);
        assert_shown(&mut h, badge);
        assert_eq!(corners(&mut h)[0], vec![""; cells + 4]);
    }
    let folder = folder();
    let mut h = as_dealt(&folder, &deal(FreeCellCells::Four), MINIMUM_SIZE);
    assert_hidden(&mut h, "free cell");
    assert_eq!(corners(&mut h)[0], [""; 8]);
}

#[test]
fn j_frc_01_the_option_sets_the_number_of_cells() {
    assert_cells_follow_the_option(|cells| with_cells(FREECELL_RUN_OF_THREE, cells));
}

#[test]
fn j_frc_01_a_run_needs_free_cells() {
    for (deal, run) in [
        (FREECELL_RUN_OF_THREE, "T4-T8x3"),
        (FREECELL_TWO_CELLS_LIMIT, "T1-T3x3"),
        (FREECELL_THREE_CELLS_LIMIT, "T4-T6x2"),
        (FREECELL_FOUR_CELLS_LIMIT, "T2-T5x2"),
    ] {
        assert_refuses(&deal, &[(run, NO_SPACE)]);
    }
}

#[test]
fn j_frc_01_one_more_cell_carries_the_run() {
    for (deal, cells, run, now) in [
        (
            FREECELL_RUN_OF_THREE,
            FreeCellCells::Two,
            "T4-T8x3",
            "Tableau 8: ",
        ),
        (
            FREECELL_TWO_CELLS_LIMIT,
            FreeCellCells::Three,
            "T1-T3x3",
            "Tableau 3: ",
        ),
        (
            FREECELL_THREE_CELLS_LIMIT,
            FreeCellCells::Four,
            "T4-T6x2",
            "Tableau 6: ",
        ),
    ] {
        assert_takes(&with_cells(deal, cells), &[(run, now)]);
    }
}

#[test]
fn j_frc_01_the_last_card_wins() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = win(&folder, &FREECELL_WIN, hand);
        let mut tops = corners(&mut h)[0].clone();
        tops.sort_unstable();
        assert_eq!(tops, ["", "", "", "", "K♠", "K♣", "K♥", "K♦"]);
        for foundation in 0..4 {
            assert_eq!(cards_in(&h, PileRef::Foundation(foundation)), 13);
        }
    }
}

#[test]
fn j_frc_02_bakers_game_builds_in_suit_and_fills_a_column_with_any_card() {
    assert_takes(&BAKERS_SUITS, &[("T4-T8", "Tableau 8: eight of hearts")]);
    assert_refuses(&BAKERS_SUITS, &[("T3-T5", REJECTED), ("T2-T4", REJECTED)]);
    assert_takes(
        &BAKERS_EMPTY_COLUMN,
        &[("T1-T7", "Tableau 7: six of hearts")],
    );
}

#[test]
fn j_frc_02_the_option_sets_the_cells_of_bakers_game() {
    assert_cells_follow_the_option(|cells| with_cells(BAKERS_SUITS, cells));
}

#[test]
fn j_frc_03_eight_off_starts_with_four_of_eight_cells_filled() {
    let folder = folder();
    let mut h = as_dealt(&folder, &EIGHT_OFF_EMPTY_COLUMN, MINIMUM_SIZE);
    let rows = corners(&mut h);
    let cells = ["10♦", "J♥", "9♣", "6♠", "", "", "", ""];
    assert_eq!(rows[0][..8], cells);
    assert_eq!(rows[0][8..], ["", "", "", ""]);
    assert_eq!(rows[1..].iter().map(Vec::len).collect::<Vec<_>>(), [8; 6]);
}

#[test]
fn j_frc_03_eight_off_builds_in_suit_and_wants_a_king_on_an_empty_column() {
    assert_takes(
        &EIGHT_OFF_EMPTY_COLUMN,
        &[
            ("T7-T1", "Tableau 1: eight of spades"),
            ("T4-T5", "Tableau 5: king of spades"),
        ],
    );
    assert_refuses(
        &EIGHT_OFF_EMPTY_COLUMN,
        &[("T2-T3", REJECTED), ("T8-T5", REJECTED)],
    );
}

#[test]
fn j_frc_03_an_empty_column_carries_no_run_in_eight_off() {
    let folder = folder();
    let setup = returning(|_| {});
    let h = open_deal(folder.path(), &EIGHT_OFF_RUN_LIMIT, setup, usize::MAX);
    assert!((0..8).all(|cell| cards_in(&h, PileRef::Cell(cell)) == 1));
    assert!((0..8).any(|column| cards_in(&h, PileRef::Tableau(column)) == 0));
    assert_refuses(&EIGHT_OFF_RUN_LIMIT, &[("T5-T1x2", NO_SPACE)]);
}

#[test]
fn j_frc_04_seahaven_towers_starts_with_the_two_middle_cells_filled() {
    for size in [MINIMUM_SIZE, WIDE_SIZE] {
        let folder = folder();
        let mut h = as_dealt(&folder, &SEAHAVEN_EMPTY_COLUMN, size);
        let rows = corners(&mut h);
        assert_eq!(rows[0], ["", "2♣", "J♦", "", "", "", "", ""], "{size:?}");
        let columns: Vec<usize> = rows[1..].iter().map(Vec::len).collect();
        assert_eq!(columns, [10; 5], "{size:?}");
    }
}

#[test]
fn j_frc_04_seahaven_towers_builds_in_suit_and_wants_a_king_on_an_empty_column() {
    assert_takes(
        &SEAHAVEN_EMPTY_COLUMN,
        &[
            ("T7-T2", "Tableau 2: four of hearts"),
            ("T1-T8", "Tableau 8: king of hearts"),
        ],
    );
    assert_refuses(
        &SEAHAVEN_EMPTY_COLUMN,
        &[
            ("T4-T2", REJECTED),
            ("T6-T3", REJECTED),
            ("T10-T8", REJECTED),
        ],
    );
}
