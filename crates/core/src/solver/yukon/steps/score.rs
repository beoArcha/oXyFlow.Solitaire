use super::super::position::Position;
use super::{Dest, Step};
use crate::solver::face::Face;

impl Position {
    pub(super) fn score_step(&self, step: Step) -> Option<u32> {
        match step {
            Step::Group { from, to, count } => {
                self.score_group(usize::from(from), usize::from(to), usize::from(count))
            }
            Step::Up { from } => Some(self.score_up(usize::from(from))),
            Step::Talon { draws, to } => Some(self.score_talon(draws, to)),
            Step::Down { .. } => Some(50),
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
        base.saturating_sub(20 * u32::from(draws))
    }

    fn score_group(&self, from: usize, to: usize, count: usize) -> Option<u32> {
        let (up, hidden) = (self.columns.face_up(from), self.columns.hidden(from));
        let to_empty = self.columns.is_empty(to);
        let (rest, group) = up.split_at_checked(up.len().checked_sub(count)?)?;
        match rest.last() {
            None => score_whole_group(hidden, to_empty),
            Some(&exposed) => Some(self.score_partial_group(exposed, *group.first()?, to_empty)),
        }
    }

    fn score_partial_group(&self, exposed: Face, moving: Face, to_empty: bool) -> u32 {
        if self.foundations.accepts(exposed) {
            return 700;
        }
        if self.fits(exposed, moving) {
            return 100;
        }
        if to_empty { 400 } else { 300 }
    }
}

fn score_whole_group(hidden: u8, to_empty: bool) -> Option<u32> {
    match hidden {
        0 if to_empty => None,
        0 => Some(450),
        _ => Some(1000 + 30 * u32::from(hidden)),
    }
}
