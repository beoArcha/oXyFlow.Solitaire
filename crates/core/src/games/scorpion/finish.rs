//! The forced win of Scorpion.

use super::{Column, Scorpion};
use crate::games::finish::greedy_finish;
use crate::games::index_ref;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::rules;

impl Scorpion {
    /// Only when the stock and reserves are empty and every column is a single face-up same-suit
    /// descending run. Joining whole runs onto the run they continue builds each king-to-ace run
    /// and collects it to a foundation until the game is won.
    pub(super) fn finishing_moves(&self) -> Option<Vec<Move>> {
        if !self.stock.is_empty()
            || self.reserves.iter().any(|cards| !cards.is_empty())
            || !self.columns.iter().all(Self::is_single_run)
        {
            return None;
        }
        greedy_finish(self, Self::next_join)
    }

    fn is_single_run(column: &Column) -> bool {
        column.down.is_empty() && rules::descending_same_suit(&column.up)
    }

    fn next_join(&self) -> Option<Move> {
        let columns = || self.columns.iter().enumerate();
        columns().find_map(|(from, source)| {
            let first = source.up.first()?;
            let count = u8::try_from(source.up.len()).ok()?;
            columns().find_map(|(to, target)| {
                let top = target.up.last()?;
                let joins = to != from && rules::fits_same_suit(*top, *first);
                joins.then_some(Move::Transfer {
                    from: PileRef::Tableau(index_ref(from)),
                    to: PileRef::Tableau(index_ref(to)),
                    count,
                })
            })
        })
    }
}
