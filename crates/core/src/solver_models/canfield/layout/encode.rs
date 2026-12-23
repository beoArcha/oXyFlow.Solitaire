use super::super::position::{COLUMNS, Position};
use super::{
    COLUMN_BITS, CROSSING_BITS, CURSOR_BITS, Code, EMPTY_COLUMN, FOUNDATION_BITS, Layout,
    PAYLOAD_BITS, RESERVE_BITS, TALON_BITS, Word, crossing_bit, in_second_half,
};
use crate::solver_models::face::Face;
use crate::solver_models::packed::Writer;

/// The pairs of `cards`, one column, whose cards lie crosswise.
fn crossings(cards: &[Face]) -> u64 {
    cards
        .windows(2)
        .filter(|pair| in_second_half(pair[0]) != in_second_half(pair[1]))
        .fold(0, |bits, pair| bits | crossing_bit(pair[1]))
}

impl Layout {
    pub(super) fn encode(&self, position: &Position) -> Option<Code> {
        let rules = |position: &Position| (position.draw, position.partial_move);
        (rules(position) == rules(&self.root)).then_some(())?;
        self.root
            .reserve()
            .starts_with(position.reserve())
            .then_some(())?;
        let mut writer = Writer::<Word>::default();
        for height in position.foundations.heights() {
            writer.put(FOUNDATION_BITS, u64::from(height));
        }
        writer.put(RESERVE_BITS, u64::from(position.reserve_len));
        let (cards, drawn) = position.talon.in_order();
        writer.put(TALON_BITS, self.talon_set(cards)?);
        writer.put(CURSOR_BITS, u64::try_from(drawn).ok()?);
        let mut crossed = 0;
        for column in 0..COLUMNS {
            let cards = position.columns.cards(column);
            writer.put(
                COLUMN_BITS,
                cards.first().map_or(EMPTY_COLUMN, |&card| u64::from(card)),
            );
            crossed |= crossings(cards);
        }
        writer.put(CROSSING_BITS, crossed);
        writer.seal(PAYLOAD_BITS)
    }

    /// Which cards of the root talon `cards` still has. `None` when their order is not the root's.
    fn talon_set(&self, cards: impl Iterator<Item = Face>) -> Option<u64> {
        let mut set = 0;
        let mut root = (0..).zip(self.talon);
        for card in cards {
            let (at, _) = root.find(|&(_, other)| other == card)?;
            set |= 1 << at;
        }
        Some(set)
    }
}
