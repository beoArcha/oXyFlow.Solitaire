//! The drop order of the `Do:` row: when the row is too narrow, it keeps the parts with the lowest
//! numbers that fit. The numbers are distinct, so the order never depends on where a part stands in
//! the row. Pause and Moves outlast every other part except the primary action (pick up, drop, or
//! new game) and the way out to the menu, because on narrow screens the `Do:` row is the only place
//! their mouse buttons live, and every action must stay reachable by mouse. Help outlasts the play
//! hints, because it says where all the other keys are listed. Hint outlasts Restart: it is the way on
//! for a player who sees no move, while Restart is a wide part, needed rarely, and also a button of
//! Possible moves, quick options and the pause window.
//! On a board that cannot go on, Undo is the first way out and takes the first number, and Restart,
//! another way out, comes before Hint.
//! The export has its button in the Possible moves list, so it needs no part here and no number of
//! its own. The `Now:` row never carries buttons: a hint that does not fit is dropped, not moved
//! there.

pub(crate) const UNDO_ENDED: u8 = 0;
pub(crate) const PRIMARY: u8 = 1;
pub(crate) const MENU: u8 = 2;
pub(crate) const PAUSE: u8 = 3;
pub(crate) const MOVES: u8 = 4;
pub(crate) const PUT_BACK: u8 = 5;
pub(crate) const FINISH: u8 = 6;
pub(crate) const HELP: u8 = 7;
pub(crate) const OPTIONS: u8 = 8;
pub(crate) const CHOOSE_TARGET: u8 = 9;
pub(crate) const QUICK: u8 = 10;
pub(crate) const WASTE_QUICK: u8 = 11;
pub(crate) const STOCK: u8 = 12;
pub(crate) const UNDO: u8 = 13;
pub(crate) const RUN: u8 = 14;
pub(crate) const RESTART_ENDED: u8 = 15;
pub(crate) const HINT: u8 = 16;
pub(crate) const RESTART: u8 = 17;
pub(crate) const REDO: u8 = 18;
pub(crate) const GUIDE: u8 = 19;
pub(crate) const MOVE_KEYS: u8 = 20;
pub(crate) const RULES: u8 = 21;
pub(crate) const BEST_MOVE: u8 = 22;
pub(crate) const WINNABLE: u8 = 23;
pub(crate) const REDEAL: u8 = 24;
