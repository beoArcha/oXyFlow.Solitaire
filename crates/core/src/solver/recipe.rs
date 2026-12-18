//! Search recipes carried by each variant's [`crate::game::GameRules`] (decision T-88).
//!
//! A [`SolverRecipe`] binds a concrete [`Model`] and search [`Strategy`] into a single function
//! pointer at compile time, so the universal solver dispatches once per search with zero dynamic
//! dispatch in the inner loop.

use crate::game::{GameOptions, StockStatus, Variant};
use crate::moves::Move;
use crate::pile::PileSnapshot;
use crate::solver::search::{
    self, HashSetVisited, Hooks, Model, Outcome, PrunedSearched, Searched, Strategy, VisitedKey,
};

/// Snapshot inputs a solver model reads to construct its root position. `options` is already
/// narrowed to `variant` with [`GameOptions::for_variant`].
pub(in crate::solver) struct Start<'a> {
    pub variant: Variant,
    pub options: GameOptions,
    pub piles: &'a [PileSnapshot],
    pub stock: Option<StockStatus>,
}

/// How a solver [`Model`] reads its root position from an engine snapshot.
pub(in crate::solver) trait FromStart: Model + Sized {
    fn from_start(start: &Start<'_>) -> Option<Self>;
}

/// Pruned search plan whose return type ([`PrunedSearched`]) cannot construct
/// [`Outcome::Exhausted`](crate::solver::search::Outcome::Exhausted), preserving the P8-60
/// completeness boundary at compile time.
pub(in crate::solver) trait PrunedPlan {
    type Model: FromStart;
    fn run(root: &Self::Model, prefix: &[Move], budget: u64, hooks: Hooks<'_>) -> PrunedSearched;
}

/// Heap threshold (10 MiB) above which a solver search is classified as heavy under decision T-70,
/// so at most one heavy search runs at a time.
pub const HEAVY_THRESHOLD_BYTES: usize = 10 * 1024 * 1024;

type SearchFn = fn(&Start<'_>, u64, Hooks<'_>) -> Searched;
type CoversFn = fn(GameOptions) -> bool;
type BudgetFn = fn(u64, GameOptions) -> u64;
type HeavyFn = fn(GameOptions) -> bool;

fn default_only(variant_options: GameOptions) -> bool {
    variant_options.is_default()
}

fn flat_budget(budget: u64, _: GameOptions) -> u64 {
    budget
}

fn never_heavy(_: GameOptions) -> bool {
    false
}

/// Heavy predicate for recipes that can exceed [`HEAVY_THRESHOLD_BYTES`] regardless of options.
pub(in crate::solver) fn always_heavy(_: GameOptions) -> bool {
    true
}

/// Search configuration carried by a variant: its default node budget, which options it covers,
/// whether searches are heavy (decision T-70), and the monomorphized search entry point.
#[derive(Clone, Copy)]
pub struct SolverRecipe {
    budget: u64,
    budget_for: BudgetFn,
    covers: CoversFn,
    heavy: HeavyFn,
    search: SearchFn,
}

fn unknown() -> Searched {
    Searched {
        outcome: Outcome::OutOfBudget,
        nodes: 0,
    }
}

/// Builds `M` from `start` and passes it to `search`, returning `OutOfBudget` at 0 nodes when the
/// snapshot does not fit `M`.
fn run_from_start<M: FromStart>(
    start: &Start<'_>,
    budget: u64,
    hooks: Hooks<'_>,
    search: impl FnOnce(&M, u64, Hooks<'_>) -> Searched,
) -> Searched {
    match M::from_start(start) {
        Some(position) => search(&position, budget, hooks),
        None => unknown(),
    }
}

fn run_complete<M: FromStart>(
    strategy: Strategy,
    start: &Start<'_>,
    budget: u64,
    hooks: Hooks<'_>,
) -> Searched {
    run_from_start::<M>(start, budget, hooks, |position, budget, hooks| {
        search::run(strategy, position, budget, hooks)
    })
}

fn run_depth_first<M: FromStart>(start: &Start<'_>, budget: u64, hooks: Hooks<'_>) -> Searched {
    run_complete::<M>(Strategy::DepthFirst, start, budget, hooks)
}

fn run_best_first<M: FromStart>(start: &Start<'_>, budget: u64, hooks: Hooks<'_>) -> Searched {
    run_complete::<M>(Strategy::BestFirst, start, budget, hooks)
}

fn run_best_first_table<M>(start: &Start<'_>, budget: u64, hooks: Hooks<'_>) -> Searched
where
    M: FromStart,
    M::Key: VisitedKey,
{
    run_from_start::<M>(start, budget, hooks, |position, budget, hooks| {
        search::run_best_first_table(position, budget, hooks)
    })
}

fn run_probe_then_best_first<M: FromStart, const PROBE: u64>(
    start: &Start<'_>,
    budget: u64,
    hooks: Hooks<'_>,
) -> Searched {
    run_from_start::<M>(start, budget, hooks, |position, budget, hooks| {
        search::run_probe_then_best_first(position, PROBE, HashSetVisited, budget, hooks)
    })
}

fn run_pruned_plan<P: PrunedPlan>(start: &Start<'_>, budget: u64, hooks: Hooks<'_>) -> Searched {
    run_from_start::<P::Model>(start, budget, hooks, |position, budget, hooks| {
        search::run_pruned(position, budget, hooks, P::run)
    })
}

impl SolverRecipe {
    /// Complete search (`DepthFirst` or `BestFirst`) over `M` with default node budget `budget`.
    pub(in crate::solver) const fn complete<M: FromStart>(strategy: Strategy, budget: u64) -> Self {
        let search = match strategy {
            Strategy::DepthFirst => run_depth_first::<M>,
            Strategy::BestFirst => run_best_first::<M>,
        };
        Self {
            budget,
            budget_for: flat_budget,
            covers: default_only,
            heavy: never_heavy,
            search,
        }
    }

    /// Complete best-first search over `M` backed by an open-addressed visited table, for
    /// high-budget variants (e.g. Pyramid Relaxed and Australian Patience).
    pub(in crate::solver) const fn best_first_table<M>(budget: u64) -> Self
    where
        M: FromStart,
        M::Key: VisitedKey,
    {
        Self {
            budget,
            budget_for: flat_budget,
            covers: default_only,
            heavy: never_heavy,
            search: run_best_first_table::<M>,
        }
    }

    /// Complete best-first search over `M` preceded by a depth-first probe of `PROBE` positions,
    /// using a reserved `HashSet` for best-first.
    pub(in crate::solver) const fn probe_then_best_first<M: FromStart, const PROBE: u64>(
        budget: u64,
    ) -> Self {
        Self {
            budget,
            budget_for: flat_budget,
            covers: default_only,
            heavy: never_heavy,
            search: run_probe_then_best_first::<M, PROBE>,
        }
    }

    /// Pruned search over `P` with default node budget `budget`. Only the shared root gate in
    /// `search::run_pruned` can prove a position unwinnable; `P::run` returns [`PrunedSearched`].
    pub(in crate::solver) const fn pruned<P: PrunedPlan>(budget: u64) -> Self {
        Self {
            budget,
            budget_for: flat_budget,
            covers: default_only,
            heavy: never_heavy,
            search: run_pruned_plan::<P>,
        }
    }

    /// Sets how the default node budget depends on options already narrowed to the variant.
    pub(in crate::solver) const fn with_budget(mut self, budget_for: BudgetFn) -> Self {
        self.budget_for = budget_for;
        self
    }

    /// Sets the coverage predicate evaluated on options already narrowed to the variant.
    pub(in crate::solver) const fn with_covers(mut self, covers: CoversFn) -> Self {
        self.covers = covers;
        self
    }

    /// Sets whether searches can exceed [`HEAVY_THRESHOLD_BYTES`] for options already narrowed to
    /// the variant (decision T-70).
    pub(in crate::solver) const fn with_heavy(mut self, heavy: HeavyFn) -> Self {
        self.heavy = heavy;
        self
    }

    /// Default node budget for this variant with default options.
    pub const fn budget(&self) -> u64 {
        self.budget
    }

    /// Default node budget for this variant under `variant_options` (already narrowed with
    /// [`GameOptions::for_variant`]).
    pub fn budget_for(&self, variant_options: GameOptions) -> u64 {
        (self.budget_for)(self.budget, variant_options)
    }

    /// Whether this recipe models `variant_options` (already narrowed with
    /// [`GameOptions::for_variant`]).
    pub fn covers(&self, variant_options: GameOptions) -> bool {
        (self.covers)(variant_options)
    }

    /// Whether searching under `variant_options` (already narrowed with
    /// [`GameOptions::for_variant`]) can exceed [`HEAVY_THRESHOLD_BYTES`] of solver heap
    /// (decision T-70).
    pub fn is_heavy(&self, variant_options: GameOptions) -> bool {
        (self.heavy)(variant_options)
    }

    /// Runs the bound model and strategy from `start` within `budget` nodes, returning
    /// `OutOfBudget` at 0 nodes when `start.options` are not covered by this recipe.
    pub(in crate::solver) fn run(
        self,
        start: &Start<'_>,
        budget: u64,
        hooks: Hooks<'_>,
    ) -> Searched {
        if !(self.covers)(start.options) {
            return unknown();
        }
        (self.search)(start, budget, hooks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{DrawCount, FreeCellCells, StockPasses};

    #[test]
    fn default_recipe_rejects_non_default_options_at_zero_nodes() {
        let recipe =
            SolverRecipe::complete::<crate::solver::klondike::Position>(Strategy::BestFirst, 1_000);
        let options = GameOptions {
            freecell_cells: FreeCellCells::Two,
            ..GameOptions::DEFAULT
        };
        assert!(recipe.covers(GameOptions::DEFAULT));
        assert!(!recipe.covers(options));
        let start = Start {
            variant: Variant::Klondike(DrawCount::One),
            options,
            piles: &[],
            stock: None,
        };
        let hooks = Hooks {
            finish: &|_| None,
            stop: &|| false,
        };
        let searched = recipe.run(&start, 1_000, hooks);
        assert!(matches!(searched.outcome, Outcome::OutOfBudget));
        assert_eq!(searched.nodes, 0);
    }

    fn klondike_passes_only(options: GameOptions) -> bool {
        !options.klondike_any_empty
    }

    #[test]
    fn with_covers_overrides_the_default_coverage_predicate() {
        let recipe =
            SolverRecipe::complete::<crate::solver::klondike::Position>(Strategy::BestFirst, 1_000)
                .with_covers(klondike_passes_only);
        assert!(recipe.covers(GameOptions::DEFAULT));
        assert!(recipe.covers(GameOptions {
            klondike_passes: StockPasses::Three,
            ..GameOptions::DEFAULT
        }));
        assert!(!recipe.covers(GameOptions {
            klondike_any_empty: true,
            ..GameOptions::DEFAULT
        }));
    }

    fn custom_budget(base: u64, options: GameOptions) -> u64 {
        if options.klondike_passes == StockPasses::Unlimited {
            base
        } else {
            base * 3
        }
    }

    #[test]
    fn with_budget_overrides_the_option_aware_budget() {
        let recipe =
            SolverRecipe::complete::<crate::solver::klondike::Position>(Strategy::BestFirst, 1_000)
                .with_budget(custom_budget);
        assert_eq!(recipe.budget(), 1_000);
        assert_eq!(recipe.budget_for(GameOptions::DEFAULT), 1_000);
        assert_eq!(
            recipe.budget_for(GameOptions {
                klondike_passes: StockPasses::Three,
                ..GameOptions::DEFAULT
            }),
            3_000
        );
    }
}
