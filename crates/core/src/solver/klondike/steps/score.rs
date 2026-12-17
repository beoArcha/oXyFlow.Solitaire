use super::super::is_safe;
use super::super::position::Position;
use super::{Dest, Step};

impl Position {
    pub(super) fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Run { from, to, count } => {
                self.score_run(usize::from(from), usize::from(to), usize::from(count))
            }
            Step::Up { from } => Some(self.score_up(usize::from(from))),
            Step::Talon { draws, to } => Some(self.score_talon(draws, to)),
            Step::Down { suit, .. } => self
                .foundations
                .top(suit)
                .filter(|&card| !is_safe(&self.foundations, card))
                .map(|_| 50),
        }
    }

    fn score_up(&self, from: usize) -> u32 {
        let reveals = self.columns.face_up(from).len() == 1 && self.columns.hidden(from) > 0;
        if reveals { 900 } else { 800 }
    }

    fn score_talon(&self, draws: u8, to: Dest) -> u32 {
        let base: u32 = match to {
            Dest::Foundation => 750,
            Dest::Column(column) if self.columns.is_empty(usize::from(column)) => 650,
            Dest::Column(_) => 600,
        };
        base.saturating_sub(u32::from(draws))
    }

    fn score_run(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let hidden = self.columns.hidden(from);
        let whole = count == self.columns.face_up(from).len();
        let to_empty = self.columns.is_empty(to);
        if whole && to_empty && hidden == 0 {
            return None;
        }
        if whole && hidden > 0 {
            return Some(1000 + 30 * u32::from(hidden));
        }
        if whole {
            return Some(400);
        }
        let exposed = self.columns.cards(from)[self.columns.len(from) - count - 1];
        Some(if self.foundations.accepts(exposed) {
            700
        } else {
            150
        })
    }
}
