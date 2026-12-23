use super::Columns;
use crate::solver_models::face::Face;

impl<const COLUMNS: usize, const DEPTH: usize> Columns<COLUMNS, DEPTH> {
    #[inline]
    pub(in crate::solver_models) fn push(&mut self, column: usize, card: Face) {
        self.cards[column][usize::from(self.len[column])] = card;
        self.len[column] += 1;
    }

    /// Removes the top card of `column` and turns over the card it uncovers.
    #[inline]
    pub(in crate::solver_models) fn pop(&mut self, column: usize) {
        self.drop_top(column, 1);
    }

    /// Removes the top `count` cards of `column` and turns over the card they uncover.
    #[inline]
    pub(in crate::solver_models) fn drop_top(&mut self, column: usize, count: u8) {
        self.len[column] -= count;
        self.turn_over(column);
    }

    #[cfg(test)]
    pub(in crate::solver_models) fn set_hidden_for_test(&mut self, column: usize, hidden: u8) {
        self.hidden[column] = hidden;
    }

    #[cfg(test)]
    pub(in crate::solver_models) fn mut_card_for_test(
        &mut self,
        column: usize,
        index: usize,
    ) -> &mut Face {
        &mut self.cards[column][index]
    }

    /// Moves the top `count` cards in their order and turns over the card they uncover.
    pub(in crate::solver_models) fn move_top(&mut self, from: usize, to: usize, count: u8) {
        let start = self.len[from] - count;
        for at in start..self.len[from] {
            self.push(to, self.cards[from][usize::from(at)]);
        }
        self.len[from] = start;
        self.turn_over(from);
    }

    pub(in crate::solver_models) fn reset_with_hidden(&mut self, column: usize, hidden: u8) {
        self.hidden[column] = hidden;
        self.len[column] = hidden;
    }

    pub(in crate::solver_models) fn set_len(&mut self, column: usize, len: usize) -> Option<()> {
        self.len[column] = u8::try_from(len).ok()?;
        Some(())
    }

    #[inline]
    fn turn_over(&mut self, column: usize) {
        if self.len[column] == self.hidden[column] {
            self.hidden[column] = self.hidden[column].saturating_sub(1);
        }
    }
}
