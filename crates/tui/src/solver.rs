//! The winnability service the application asks for deals proven winnable. The TUI never solves
//! anything itself: a [`Solver`] runs queries off the UI thread (the binary wires a worker thread,
//! tests a stub) and the application collects the [`Answer`]s on every input and tick.

use oxysol_core::{
    DrawCount, FreeCellRules, GameOptions, Move, PyramidRules, Report, ScorpionRules, SolveBudget,
    StockPasses, SuitCount, Variant, Verdict, YukonRules, solve_stoppable_with,
};
use serde::{Deserialize, Serialize};

use crate::screens::variant_ui;

/// What is known about one deal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proof {
    Winnable,
    Unwinnable,
    Unknown,
}

impl From<&Verdict> for Proof {
    fn from(verdict: &Verdict) -> Self {
        match verdict {
            Verdict::Winnable { .. } => Proof::Winnable,
            Verdict::Unwinnable => Proof::Unwinnable,
            Verdict::Unknown => Proof::Unknown,
        }
    }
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

/// The queue a query waits in. A solver works at most one search per lane at the same time, so
/// the two lanes together never run more than two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    /// Whole deals: the search for a winnable deal, the check of a chosen deal, the statistics.
    Deals,
    /// A position in play, which never waits behind the deals.
    Position,
}

/// One deal, or one position of a deal, to check. `id` is chosen by the application and comes
/// back in the [`Answer`]. `options` are the game's rule options. `played` are the moves from the
/// deal to the position, none for the deal itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub id: u64,
    pub variant: Variant,
    pub seed: u64,
    pub options: GameOptions,
    pub played: Vec<Move>,
}

impl Query {
    /// The query for the deal of `variant` and `seed` with default options.
    pub const fn deal(id: u64, variant: Variant, seed: u64) -> Self {
        Self::deal_with(id, variant, seed, GameOptions::DEFAULT)
    }

    /// The query for the deal of `variant`, `seed` and `options`.
    pub const fn deal_with(id: u64, variant: Variant, seed: u64, options: GameOptions) -> Self {
        Self {
            id,
            variant,
            seed,
            options,
            played: Vec::new(),
        }
    }

    /// The lane the query belongs to: a position in play has its own.
    pub fn lane(&self) -> Lane {
        if self.played.is_empty() {
            Lane::Deals
        } else {
            Lane::Position
        }
    }

    /// Whether checking this query can exceed 10 MiB of solver heap (decision T-70), so at
    /// most one such search may run at a time.
    pub const fn is_heavy(&self) -> bool {
        is_heavy_search(self.variant, self.options)
    }
}

/// Whether searching `variant` under `options` can exceed 10 MiB of solver heap (decision T-70,
/// matching `crates/core/tests/solver_memory.rs`), so at most one heavy search runs at a time.
pub const fn is_heavy_search(variant: Variant, options: GameOptions) -> bool {
    match variant {
        Variant::Spider(SuitCount::Two | SuitCount::Four)
        | Variant::Pyramid(PyramidRules::Relaxed)
        | Variant::Yukon(YukonRules::Australian) => true,
        Variant::Klondike(DrawCount::One | DrawCount::Three) => {
            !matches!(options.klondike_passes, StockPasses::Unlimited)
        }
        Variant::Spider(SuitCount::One)
        | Variant::Pyramid(PyramidRules::Classic)
        | Variant::Yukon(
            YukonRules::Classic | YukonRules::Russian | YukonRules::Alaska | YukonRules::Moosehide,
        )
        | Variant::FreeCell(
            FreeCellRules::Classic
            | FreeCellRules::BakersGame
            | FreeCellRules::EightOff
            | FreeCellRules::SeahavenTowers,
        )
        | Variant::Scorpion(
            ScorpionRules::Classic | ScorpionRules::Wasp | ScorpionRules::ThreeBlindMice,
        )
        | Variant::Golf
        | Variant::TriPeaks => false,
    }
}

/// Checks `query` with the default budget of its variant and options, polling `stop` every
/// [`oxysol_core::solver::STOP_POLL_NODES`] candidates.
pub fn solve_query(query: &Query, stop: &dyn Fn() -> bool) -> Answer {
    let budget = SolveBudget::default_for_with(query.variant, query.options);
    let report = solve_stoppable_with(
        query.variant,
        query.seed,
        query.options,
        &query.played,
        budget,
        stop,
    );
    Answer::from_report(query.id, report)
}

/// The proof for `query`, from the engine with the default budget of its variant and options.
/// This is the work of a solver thread: it takes as long as the search does.
pub fn prove(query: &Query) -> Proof {
    solve_query(query, &|| false).proof
}

/// The verdict for the query with the same `id`, together with its winning line (empty unless
/// `proof` is [`Proof::Winnable`]), generated positions and whether a stop signal ended it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub id: u64,
    pub proof: Proof,
    pub moves: Vec<Move>,
    pub nodes: u64,
    pub stopped: bool,
}

impl Answer {
    /// An unproven answer with no moves and zero nodes.
    pub const fn unknown(id: u64) -> Self {
        Self {
            id,
            proof: Proof::Unknown,
            moves: Vec::new(),
            nodes: 0,
            stopped: false,
        }
    }

    fn from_report(id: u64, report: Report) -> Self {
        let (proof, moves) = match report.verdict {
            Verdict::Winnable { moves } => (Proof::Winnable, moves),
            Verdict::Unwinnable => (Proof::Unwinnable, Vec::new()),
            Verdict::Unknown => (Proof::Unknown, Vec::new()),
        };
        Self {
            id,
            proof,
            moves,
            nodes: report.nodes,
            stopped: report.stopped,
        }
    }
}

/// Checks deals in the background. Implementations must never block the caller.
pub trait Solver {
    /// Queues a query; its answer arrives through [`Solver::poll`] in submission order.
    fn submit(&mut self, query: Query);
    /// Stops any running query of `lane` and drops every query of `lane` that has not started; the
    /// other lane is left alone.
    fn cancel(&mut self, lane: Lane);
    /// The answers that arrived since the last call, oldest first.
    fn poll(&mut self) -> Vec<Answer>;
}

/// A solver that answers every query with [`Proof::Unknown`] at once: the fallback when no
/// worker is available.
#[derive(Debug, Default)]
pub struct NullSolver {
    answers: Vec<(Lane, Answer)>,
}

impl Solver for NullSolver {
    fn submit(&mut self, query: Query) {
        let lane = query.lane();
        self.answers.push((lane, Answer::unknown(query.id)));
    }

    fn cancel(&mut self, lane: Lane) {
        self.answers.retain(|(queued, _)| *queued != lane);
    }

    fn poll(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
            .into_iter()
            .map(|(_, answer)| answer)
            .collect()
    }
}

/// A synchronous solver that runs [`prove`] on submission with no threads.
#[cfg(feature = "dev")]
#[derive(Debug, Default)]
pub struct SyncSolver {
    answers: Vec<(Lane, Answer)>,
}

#[cfg(feature = "dev")]
impl Solver for SyncSolver {
    fn submit(&mut self, query: Query) {
        let lane = query.lane();
        self.answers.push((lane, solve_query(&query, &|| false)));
    }

    fn cancel(&mut self, lane: Lane) {
        self.answers.retain(|(queued, _)| *queued != lane);
    }

    fn poll(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
            .into_iter()
            .map(|(_, answer)| answer)
            .collect()
    }
}

/// Whether the solver models `variant` under `options`, as declared by its [`SolverRecipe`](oxysol_core::SolverRecipe).
pub(crate) fn solver_covers(variant: Variant, options: GameOptions) -> bool {
    variant
        .rules()
        .solver()
        .is_some_and(|recipe| recipe.covers(options.for_variant(variant)))
}

/// Variants of which the solver proves only a small share of the deals winnable (decision T-29:
/// Pyramid Classic; T-41: Russian Solitaire), so a search for a winnable deal can take long.
/// Spider with 2 and 4 suits left the list with its own search (P5-05).
pub const fn slow_to_prove(variant: Variant) -> bool {
    variant_ui(variant).slow_to_prove
}

#[cfg(test)]
mod tests {
    use oxysol_core::{DrawCount, PyramidRules, SuitCount, YukonRules};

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
        let query = Query::deal(5, Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 1);
        solver.submit(query.clone());
        assert_eq!(solver.poll(), vec![Answer::unknown(5)]);
        solver.submit(query);
        solver.cancel(Lane::Deals);
        assert!(solver.poll().is_empty());
    }

    #[test]
    fn cancelling_a_lane_keeps_the_answers_of_the_other_one() {
        let mut solver = NullSolver::default();
        let deal = Query::deal(1, Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 1);
        let position = Query {
            played: vec![Move::Stock],
            ..Query::deal(2, Variant::FreeCell(oxysol_core::FreeCellRules::Classic), 1)
        };
        assert_eq!(position.lane(), Lane::Position);
        solver.submit(deal);
        solver.submit(position);
        solver.cancel(Lane::Deals);
        let ids: Vec<u64> = solver.poll().iter().map(|answer| answer.id).collect();
        assert_eq!(ids, vec![2]);
    }

    #[cfg(feature = "dev")]
    #[test]
    fn the_sync_solver_solves_synchronously_and_clears_on_cancel() {
        let mut solver = SyncSolver::default();
        let query = Query::deal(1, Variant::Klondike(DrawCount::One), 0);
        solver.submit(query.clone());
        let answers = solver.poll();
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].id, 1);
        assert_eq!(answers[0].proof, Proof::Winnable);
        solver.submit(query);
        solver.cancel(Lane::Deals);
        assert!(solver.poll().is_empty());
    }

    #[test]
    fn prove_answers_unknown_for_a_variant_without_a_model() {
        let uncovered = Query::deal_with(
            2,
            Variant::Scorpion(oxysol_core::ScorpionRules::Classic),
            0,
            GameOptions::DEFAULT,
        );
        assert_eq!(prove(&uncovered), Proof::Unknown);
    }

    #[test]
    fn prove_uses_the_option_aware_default_budget_for_limited_klondike() {
        let variant = Variant::Klondike(DrawCount::One);
        let three_passes = GameOptions {
            klondike_passes: oxysol_core::StockPasses::Three,
            ..GameOptions::DEFAULT
        };
        assert_eq!(
            oxysol_core::solve_with(variant, 14, three_passes, SolveBudget::default_for(variant),),
            Verdict::Unknown
        );
        let query = Query::deal_with(3, variant, 14, three_passes);
        assert_eq!(prove(&query), Proof::Winnable);
    }

    #[test]
    fn solver_covers_accepts_every_freecell_cell_count() {
        for rules in [
            oxysol_core::FreeCellRules::Classic,
            oxysol_core::FreeCellRules::BakersGame,
            oxysol_core::FreeCellRules::EightOff,
            oxysol_core::FreeCellRules::SeahavenTowers,
        ] {
            let variant = Variant::FreeCell(rules);
            assert!(solver_covers(variant, GameOptions::DEFAULT));
            for cells in oxysol_core::FreeCellCells::ALL {
                let options = GameOptions {
                    freecell_cells: cells,
                    ..GameOptions::DEFAULT
                };
                assert!(solver_covers(variant, options), "{rules:?} {cells:?}");
            }
        }
    }

    #[test]
    fn solver_covers_follows_has_model_for_every_option() {
        let freecell_two = GameOptions {
            freecell_cells: oxysol_core::FreeCellCells::Two,
            ..GameOptions::DEFAULT
        };
        assert!(solver_covers(
            Variant::Klondike(DrawCount::One),
            freecell_two
        ));
        assert!(solver_covers(
            Variant::FreeCell(oxysol_core::FreeCellRules::Classic),
            freecell_two
        ));
        let golf_both = GameOptions {
            golf_wrap: true,
            golf_king_stops: true,
            ..GameOptions::DEFAULT
        };
        assert!(solver_covers(Variant::Golf, golf_both));

        let mut samples = vec![GameOptions::DEFAULT];
        for variant in Variant::ALL {
            for opt in variant.rules().options() {
                let mut changed = GameOptions::DEFAULT;
                assert!(opt.apply(&mut changed, 1), "{variant:?} {}", opt.name);
                if !samples.contains(&changed) {
                    samples.push(changed);
                }
            }
        }
        for variant in Variant::ALL {
            for &options in &samples {
                assert_eq!(
                    solver_covers(variant, options),
                    oxysol_core::solver::has_model(variant),
                    "{variant:?} {options:?}"
                );
            }
        }
    }

    #[test]
    fn solve_query_stops_when_signalled_and_records_moves_when_won() {
        let won = solve_query(
            &Query::deal(1, Variant::Klondike(DrawCount::One), 0),
            &|| false,
        );
        assert_eq!(won.id, 1);
        assert_eq!(won.proof, Proof::Winnable);
        assert!(!won.moves.is_empty());
        assert!(won.nodes > 0);
        assert!(!won.stopped);

        let stopped = solve_query(
            &Query::deal(2, Variant::Pyramid(PyramidRules::Classic), 7),
            &|| true,
        );
        assert_eq!(stopped.id, 2);
        assert_eq!(stopped.proof, Proof::Unknown);
        assert!(stopped.moves.is_empty());
        assert!(stopped.stopped);
    }

    #[test]
    fn heavy_searches_match_the_memory_budget_list() {
        let heavy_defaults: Vec<Variant> = Variant::ALL
            .into_iter()
            .filter(|variant| is_heavy_search(*variant, GameOptions::DEFAULT))
            .collect();
        assert_eq!(
            heavy_defaults,
            vec![
                Variant::Spider(SuitCount::Two),
                Variant::Spider(SuitCount::Four),
                Variant::Pyramid(PyramidRules::Relaxed),
                Variant::Yukon(YukonRules::Australian),
            ]
        );
        let limited_klondike = GameOptions {
            klondike_passes: StockPasses::Three,
            ..GameOptions::DEFAULT
        };
        assert!(is_heavy_search(
            Variant::Klondike(DrawCount::One),
            limited_klondike
        ));
        assert!(is_heavy_search(
            Variant::Klondike(DrawCount::Three),
            limited_klondike
        ));
    }
}
