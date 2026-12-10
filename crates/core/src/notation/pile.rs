//! Pile codes: a kind letter then a one-based index (`T3`, `F1`, `C1`, `R1`), `S` and `W` for the
//! stock and the waste, and row then position (`P4.2`) for a pyramid or a peak.

use crate::game::{GameFamily, Variant};
use crate::pile::PileRef;

use super::error::NotationError;
use super::read_number;

const STOCK: char = 'S';
const WASTE: char = 'W';
const TABLEAU: char = 'T';
const FOUNDATION: char = 'F';
const CELL: char = 'C';
const RESERVE: char = 'R';
const PYRAMID: char = 'P';

/// The code of a pile in the game of `variant`.
pub fn pile_code(variant: Variant, pile: PileRef) -> String {
    match pile {
        PileRef::Stock => STOCK.to_string(),
        PileRef::Waste => WASTE.to_string(),
        PileRef::Foundation(index) => indexed(FOUNDATION, index),
        PileRef::Tableau(index) => indexed(TABLEAU, index),
        PileRef::Cell(index) => indexed(cell_letter(variant), index),
        PileRef::Pyramid { row, index } => format!("{PYRAMID}{}.{}", number(row), number(index)),
    }
}

/// The English name of a pile for the export's guide: `tableau 3`, `free cell 1`, `reserve 2`.
pub fn pile_description(variant: Variant, pile: PileRef) -> String {
    match pile {
        PileRef::Stock => "stock".to_owned(),
        PileRef::Waste => "waste".to_owned(),
        PileRef::Foundation(index) => format!("foundation {}", number(index)),
        PileRef::Tableau(index) => format!("tableau {}", number(index)),
        PileRef::Cell(index) => format!("{} {}", cell_name(variant), number(index)),
        PileRef::Pyramid { row, index } => format!(
            "{} position {}.{}",
            position_name(variant),
            number(row),
            number(index)
        ),
    }
}

/// Reads a pile code of the game of `variant`.
pub fn read_pile(variant: Variant, text: &str) -> Result<PileRef, NotationError> {
    if text.is_empty() {
        return Err(NotationError::Empty);
    }
    read_pile_in(variant, text, text, 0)
}

/// Reads a pile code that is `part` of the whole `text` and starts at `offset`.
pub(super) fn read_pile_in(
    variant: Variant,
    text: &str,
    part: &str,
    offset: usize,
) -> Result<PileRef, NotationError> {
    let Some(letter) = part.chars().next() else {
        return Err(pile_error(text, offset));
    };
    let rest = part.get(letter.len_utf8()..).unwrap_or_default();
    let rest_at = offset + letter.len_utf8();
    if (letter == CELL && cell_letter(variant) != CELL)
        || (letter == RESERVE && cell_letter(variant) != RESERVE)
    {
        return Err(pile_error(text, offset));
    }
    match letter {
        STOCK => no_rest(text, rest, rest_at).map(|()| PileRef::Stock),
        WASTE => no_rest(text, rest, rest_at).map(|()| PileRef::Waste),
        TABLEAU => index(text, rest, rest_at).map(PileRef::Tableau),
        FOUNDATION => index(text, rest, rest_at).map(PileRef::Foundation),
        CELL | RESERVE => index(text, rest, rest_at).map(PileRef::Cell),
        PYRAMID => position(text, rest, rest_at),
        _ => Err(pile_error(text, offset)),
    }
}

fn pile_error(text: &str, offset: usize) -> NotationError {
    NotationError::Pile {
        offset,
        text: text.to_owned(),
    }
}

fn no_rest(text: &str, rest: &str, rest_at: usize) -> Result<(), NotationError> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(pile_error(text, rest_at))
    }
}

fn index(text: &str, rest: &str, rest_at: usize) -> Result<u8, NotationError> {
    let value = read_number(rest).map_err(|at| pile_error(text, rest_at + at))?;
    value
        .checked_sub(1)
        .ok_or_else(|| pile_error(text, rest_at))
}

fn position(text: &str, rest: &str, rest_at: usize) -> Result<PileRef, NotationError> {
    let Some((row, index_part)) = rest.split_once('.') else {
        return Err(pile_error(text, rest_at + rest.len()));
    };
    let index_at = rest_at + row.len() + 1;
    let row = index(text, row, rest_at)?;
    let index = index(text, index_part, index_at)?;
    Ok(PileRef::Pyramid { row, index })
}

fn indexed(letter: char, index: u8) -> String {
    format!("{letter}{}", number(index))
}

fn number(index: u8) -> u16 {
    u16::from(index) + 1
}

fn cell_letter(variant: Variant) -> char {
    if variant.has_reserve() { RESERVE } else { CELL }
}

fn cell_name(variant: Variant) -> &'static str {
    if variant.has_reserve() {
        "reserve"
    } else {
        "free cell"
    }
}

fn position_name(variant: Variant) -> &'static str {
    match variant.family() {
        GameFamily::TriPeaks => "peak",
        GameFamily::Klondike
        | GameFamily::Spider
        | GameFamily::FreeCell
        | GameFamily::Pyramid
        | GameFamily::Yukon
        | GameFamily::Scorpion
        | GameFamily::Golf => "pyramid",
    }
}
