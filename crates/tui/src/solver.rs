//! The winnability service the application asks for deals proven winnable. The TUI never solves
//! anything itself: a [`Solver`] runs queries off the UI thread (the binary wires a worker thread,
//! tests a stub) and the application collects the [`Answer`]s on every input and tick.

use oxysol_core::solver::has_model;
use oxysol_core::{GameOptions, PyramidRules, Variant, YukonRules};
#[cfg(feature = "dev")]
use oxysol_core::{SolveBudget, Verdict, solve};
use serde::{Deserialize, Serialize};

/// What is known about one deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proof {
    Winnable,
    Unwinnable,
    Unknown,
}

/// What the board knows about the running deal, for the header.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DealCheck {
    /// A random deal nobody asked about: the header says nothing.
    #[default]
    Unchecked,
    /// The solver is working on it.
    Checking,
    Known(Proof),
}

impl DealCheck {
    /// Localization key of the header text, `None` when there is nothing to say.
    pub const fn label_key(self) -> Option<&'static str> {
        match self {
            DealCheck::Unchecked => None,
            DealCheck::Checking => Some("board.header.winnable_checking"),
            DealCheck::Known(Proof::Winnable) => Some("board.header.winnable_yes"),
            DealCheck::Known(Proof::Unknown) => Some("board.header.winnable_unknown"),
            DealCheck::Known(Proof::Unwinnable) => Some("board.header.winnable_no"),
        }
    }
}

/// One deal to check. `id` is chosen by the application and comes back in the [`Answer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Query {
    pub id: u64,
    pub variant: Variant,
    pub seed: u64,
}

/// The verdict for the query with the same `id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer {
    pub id: u64,
    pub proof: Proof,
}

/// Checks deals in the background. Implementations must never block the caller.
pub trait Solver {
    /// Queues a query; its answer arrives through [`Solver::poll`] in submission order.
    fn submit(&mut self, query: Query);
    /// Drops every query that has not started. An answer already in flight may still arrive and
    /// is ignored by the application.
    fn cancel(&mut self);
    /// The answers that arrived since the last call, oldest first.
    fn poll(&mut self) -> Vec<Answer>;
}

/// A solver that answers every query with [`Proof::Unknown`] at once: the fallback when no
/// worker is available.
#[derive(Debug, Default)]
pub struct NullSolver {
    answers: Vec<Answer>,
}

impl Solver for NullSolver {
    fn submit(&mut self, query: Query) {
        self.answers.push(Answer {
            id: query.id,
            proof: Proof::Unknown,
        });
    }

    fn cancel(&mut self) {
        self.answers.clear();
    }

    fn poll(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
    }
}

/// A synchronous solver that runs [`oxysol_core::solve`] on submission with no threads.
#[cfg(feature = "dev")]
#[derive(Debug, Default)]
pub struct SyncSolver {
    answers: Vec<Answer>,
}

#[cfg(feature = "dev")]
impl Solver for SyncSolver {
    fn submit(&mut self, query: Query) {
        let verdict = solve(
            query.variant,
            query.seed,
            SolveBudget::default_for(query.variant),
        );
        let proof = match verdict {
            Verdict::Winnable { .. } => Proof::Winnable,
            Verdict::Unwinnable => Proof::Unwinnable,
            Verdict::Unknown => Proof::Unknown,
        };
        self.answers.push(Answer {
            id: query.id,
            proof,
        });
    }

    fn cancel(&mut self) {
        self.answers.clear();
    }

    fn poll(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
    }
}

/// Whether the solver models `variant` under `options`: only variants with a solver model
/// under their default rules (T-53).
pub(crate) fn solver_covers(variant: Variant, options: GameOptions) -> bool {
    has_model(variant) && options.is_default_for(variant)
}

/// Variants of which the solver proves only a small share of the deals winnable (decision T-29:
/// Pyramid Classic; T-41: Russian Solitaire), so a search for a winnable deal can take long.
/// Spider with 2 and 4 suits left the list with its own search (P5-05).
pub const fn slow_to_prove(variant: Variant) -> bool {
    matches!(
        variant,
        Variant::Pyramid(PyramidRules::Classic) | Variant::Yukon(YukonRules::Russian)
    )
}

#[cfg(test)]
mod tests {
    use oxysol_core::{DrawCount, SuitCount};

    use super::*;

    #[test]
    fn only_the_rarely_proven_variants_are_slow() {
        let slow: Vec<Variant> = Variant::ALL
            .into_iter()
            .filter(|variant| slow_to_prove(*variant))
            .collect();
        assert_eq!(
            slow,
            vec![
                Variant::Pyramid(PyramidRules::Classic),
                Variant::Yukon(YukonRules::Russian),
            ]
        );
        assert!(!slow_to_prove(Variant::Klondike(DrawCount::Three)));
        assert!(!slow_to_prove(Variant::Spider(SuitCount::Four)));
    }

    #[test]
    fn the_null_solver_answers_unknown_and_forgets_on_cancel() {
        let mut solver = NullSolver::default();
        let query = Query {
            id: 5,
            variant: Variant::FreeCell,
            seed: 1,
        };
        solver.submit(query);
        assert_eq!(
            solver.poll(),
            vec![Answer {
                id: 5,
                proof: Proof::Unknown
            }]
        );
        solver.submit(query);
        solver.cancel();
        assert!(solver.poll().is_empty());
    }

    #[cfg(feature = "dev")]
    #[test]
    fn the_sync_solver_solves_synchronously_and_clears_on_cancel() {
        let mut solver = SyncSolver::default();
        let query = Query {
            id: 1,
            variant: Variant::Klondike(DrawCount::One),
            seed: 0,
        };
        solver.submit(query);
        let answers = solver.poll();
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].id, 1);
        assert_eq!(answers[0].proof, Proof::Winnable);
        solver.submit(query);
        solver.cancel();
        assert!(solver.poll().is_empty());
    }
}
