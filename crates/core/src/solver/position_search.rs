//! The search of one position, given as the engine shows it: the piles and the stock counters. It
//! knows no seed and verifies nothing; that is up to the caller.

use crate::game::{GameOptions, StockStatus, Variant};
use crate::pile::PileSnapshot;
use crate::solver::{SolveBudget, Verdict, never_stop};
use crate::solver_models::recipe::{Start, unknown_search};
use crate::solver_models::search::{Hooks, Outcome, Searched};

/// Solves the position described by `piles` and `stock_status` for `variant` under `options`,
/// within `budget`. Answers `Verdict::Unknown` when `variant` has no model, does not cover
/// `options`, or `piles` does not fit the variant.
pub fn solve_from_piles(
    variant: Variant,
    options: GameOptions,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    budget: SolveBudget,
) -> Verdict {
    let hooks = Hooks {
        finish: &|_| None,
        stop: &never_stop,
    };
    let searched = search_from_piles(variant, options, piles, stock_status, budget, hooks);
    match searched.outcome {
        Outcome::Won(moves) => Verdict::Winnable { moves },
        Outcome::Exhausted(_) => Verdict::Unwinnable,
        Outcome::OutOfBudget | Outcome::Stopped => Verdict::Unknown,
    }
}

/// The unverified search from `piles`; no work and `OutOfBudget` when the variant has no model,
/// does not cover `options`, or the piles are not understood.
pub(super) fn search_from_piles(
    variant: Variant,
    options: GameOptions,
    piles: &[PileSnapshot],
    stock_status: Option<StockStatus>,
    budget: SolveBudget,
    hooks: Hooks,
) -> Searched {
    let Some(recipe) = variant.rules().solver() else {
        return unknown_search();
    };
    let start = Start {
        variant,
        options: options.for_variant(variant),
        piles,
        stock: stock_status,
    };
    recipe.run(&start, budget.nodes, hooks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{Card, CardId, Rank, Suit};
    use crate::game::{DrawCount, ScorpionRules, SuitCount, deal};
    use crate::games::snapshot;
    use crate::pile::{PileRef, TableCard};
    use crate::test_support::cards;

    #[test]
    fn solve_from_piles_solves_a_winnable_deal() {
        let variant = Variant::Klondike(DrawCount::One);
        let mut game = deal(variant, 3);
        let Verdict::Winnable { moves } = solve_from_piles(
            variant,
            GameOptions::DEFAULT,
            &game.piles(),
            game.stock_status(),
            SolveBudget::nodes(40_000),
        ) else {
            panic!("expected winnable verdict");
        };
        assert!(!moves.is_empty());
        assert!(moves.iter().all(|&mv| game.apply(mv).is_ok()));
        assert!(game.is_won());
    }

    #[test]
    fn solve_from_piles_proves_a_dead_position_unwinnable() {
        let face_up = |suit, rank| TableCard {
            card: Card {
                id: CardId(0),
                suit,
                rank,
            },
            face_up: true,
        };
        let piles = vec![
            PileSnapshot {
                pile: PileRef::Stock,
                cards: vec![TableCard {
                    card: Card {
                        id: CardId(1),
                        suit: Suit::Spades,
                        rank: Rank::Ace,
                    },
                    face_up: false,
                }],
            },
            PileSnapshot {
                pile: PileRef::Waste,
                cards: vec![face_up(Suit::Clubs, Rank::King)],
            },
            PileSnapshot {
                pile: PileRef::Tableau(0),
                cards: vec![face_up(Suit::Hearts, Rank::Five)],
            },
        ];
        assert_eq!(
            solve_from_piles(
                Variant::Golf,
                GameOptions::DEFAULT,
                &piles,
                None,
                SolveBudget::nodes(1_000),
            ),
            Verdict::Unwinnable
        );
    }

    #[test]
    fn a_dead_spider_position_is_proved_lost_at_its_first_node() {
        let piles = [
            snapshot(
                PileRef::Stock,
                &cards("AS 2S 3S 4S 5S 6S 7S 8S 9S 10S"),
                &[],
            ),
            snapshot(PileRef::Tableau(0), &[], &cards("KS")),
            snapshot(PileRef::Tableau(1), &[], &cards("QS")),
        ];
        for suits in [SuitCount::Two, SuitCount::Four] {
            let hooks = Hooks {
                finish: &|_| None,
                stop: &never_stop,
            };
            let searched = search_from_piles(
                Variant::Spider(suits),
                GameOptions::DEFAULT,
                &piles,
                None,
                SolveBudget::nodes(10_000),
                hooks,
            );
            assert!(
                matches!(searched.outcome, Outcome::Exhausted(_)),
                "{suits:?}"
            );
            assert_eq!(searched.nodes, 1, "{suits:?}");
        }
    }

    #[test]
    fn solve_from_piles_returns_unknown_for_bad_piles() {
        let stock_for_mice = vec![PileSnapshot {
            pile: PileRef::Stock,
            cards: vec![TableCard {
                card: Card {
                    id: CardId(0),
                    suit: Suit::Spades,
                    rank: Rank::Ace,
                },
                face_up: false,
            }],
        }];
        assert_eq!(
            solve_from_piles(
                Variant::Scorpion(ScorpionRules::ThreeBlindMice),
                GameOptions::DEFAULT,
                &stock_for_mice,
                None,
                SolveBudget::nodes(1_000),
            ),
            Verdict::Unknown
        );
        let oversized_stock = vec![PileSnapshot {
            pile: PileRef::Stock,
            cards: vec![
                TableCard {
                    card: Card {
                        id: CardId(0),
                        suit: Suit::Spades,
                        rank: Rank::Ace,
                    },
                    face_up: false,
                };
                25
            ],
        }];
        assert_eq!(
            solve_from_piles(
                Variant::Klondike(DrawCount::One),
                GameOptions::DEFAULT,
                &oversized_stock,
                None,
                SolveBudget::nodes(1_000),
            ),
            Verdict::Unknown
        );
    }
}
