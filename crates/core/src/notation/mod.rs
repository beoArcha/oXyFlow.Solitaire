//! Codes of the snapshot: a card and a pile as printable ASCII, each read back to the value it
//! names, with an English description for the export's guide.
//!
//! - A card is a rank (`A 2 3 4 5 6 7 8 9 T J Q K`) then a suit (`S H D C`): `AS`, `TH`. A card
//!   that lies face down in the player view is [`FACE_DOWN`].
//! - A pile is the letter of its kind then a one-based index: `S` stock, `W` waste, `T3` tableau,
//!   `F1` foundation, `C1` free cell, `R1` reserve, and `P1.1`..`P4.10` for the pyramid and peak
//!   rows, as row then position.
//! - A move is `<from>-<to>`, with `x<n>` for more than one card (`T3-F1`, `T2-T5x3`); the stock
//!   turn is `S`, and a removal is named by its places (`W-P4.2` for a pair, `W-` for a lone king).
//!
//! Reading checks the shape of a code, not whether the pile or move exists in a game: the caller
//! compares the result with the game it holds. No text makes a reader panic.

mod card;
mod error;
mod moves;
mod pile;
#[cfg(test)]
mod tests;

pub use card::{CardCode, FACE_DOWN, card_code, player_card_code, read_card};
pub use error::NotationError;
pub use moves::{move_code, move_description, read_move};
pub use pile::{pile_code, pile_description, read_pile};

/// Base of the decimal numbers written in code indexes and card counts.
const DECIMAL_BASE: u16 = 10;

/// Reads one or more ASCII digits as a number in `1..=255` without a leading zero, giving the byte
/// offset of the first wrong character on failure.
fn read_number(part: &str) -> Result<u8, usize> {
    let mut value: u16 = 0;
    for (at, byte) in part.bytes().enumerate() {
        if !byte.is_ascii_digit() {
            return Err(at);
        }
        let digit = u16::from(byte - b'0');
        if at == 0 && digit == 0 {
            return Err(at);
        }
        value = value * DECIMAL_BASE + digit;
        if value > u16::from(u8::MAX) {
            return Err(at);
        }
    }
    if part.is_empty() {
        return Err(0);
    }
    u8::try_from(value).map_err(|_| part.len())
}
