//! Why a text is not a code: which code kind it should have been, the text, and where the wrong
//! part starts.

use thiserror::Error;

/// A text that is not a code of the snapshot. The offset is a byte offset into the text read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NotationError {
    #[error("nothing to read at offset 0: the text is empty")]
    Empty,
    #[error(
        "`{text}` at offset {offset} is not a card code, expected a rank and a suit such as `AS` or `XX`"
    )]
    Card { offset: usize, text: String },
    #[error(
        "`{text}` at offset {offset} is not a pile code, expected e.g. `S`, `T3`, `F1` or `P4.2`"
    )]
    Pile { offset: usize, text: String },
    #[error(
        "`{text}` at offset {offset} is not a move code, expected e.g. `S`, `T3-F1` or `P4.2-W`"
    )]
    Move { offset: usize, text: String },
    #[error(
        "`{text}` at offset {offset} is not a card count, expected `x` and a number from 2 to 255"
    )]
    Count { offset: usize, text: String },
}
