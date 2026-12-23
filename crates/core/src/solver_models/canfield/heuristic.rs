//! The estimate of the work left in a Canfield position (lower is closer to a win).

use super::position::{COLUMNS, Position};
use crate::solver_models::board::buried_work;
use crate::variant::SINGLE_DECK_SIZE;

/// One card that is not on its foundation yet.
const PER_CARD_AWAY: u32 = 28;
/// One card still in the reserve, on top of its [`PER_CARD_AWAY`]: only its top card is free.
const PER_RESERVE_CARD: u32 = 10;
/// One card of a column above the card a foundation needs next.
const PER_CARD_ABOVE_NEXT: u32 = 6;
/// One search step already taken: without it the search digs into one long line and rarely leaves
/// it.
pub(super) const PER_STEP_TAKEN: u32 = 8;

impl Position {
    pub(super) fn work_left(&self) -> u32 {
        let home: u8 = self.foundations.heights().into_iter().sum();
        let away = u32::from(SINGLE_DECK_SIZE) - u32::from(home);
        let buried = buried_work(&self.foundations, &self.columns, COLUMNS);
        PER_CARD_AWAY * away
            + PER_RESERVE_CARD * u32::from(self.reserve_len)
            + PER_CARD_ABOVE_NEXT * u32::try_from(buried).unwrap_or(0)
    }
}
