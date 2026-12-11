//! `solve_from` against searches that force and prune nothing, on positions reached by legal play
//! from real deals: near the end of a winning line followed by random moves, and where a random
//! game has few moves left. Klondike and the Yukon family use the naive search of `naive.rs`; the
//! other games are searched on the engine itself. Spider with two and four suits never answers
//! "unwinnable", and no position without a win is reached for draw-1 Klondike here (the random
//! small positions of `klondike/exhaustive_tests.rs` cover those).

use super::api::WINNABLE;
use super::{Naive, NaiveRules};
use crate::game::{DrawCount, Game, GameOptions, Variant, YukonRules, deal};
use crate::games::freecell::FreeCell;
use crate::games::golf::Golf;
use crate::games::pyramid::Pyramid;
use crate::games::spider::Spider;
use crate::games::tripeaks::TriPeaks;
use crate::moves::Move;
use crate::pile::PileRef;
use crate::rng::SplitMix64;
use crate::solver::face::{Face, fits_alternating};
use crate::solver::tests::cards;
use crate::solver::{SolveBudget, Verdict, has_model, replays_to_win, solve, solve_from};
use std::collections::{BinaryHeap, HashSet};

/// How many moves of the winning line are left out before the random moves.
const TAILS: [usize; 4] = [3, 8, 14, 22];
const MOST_RANDOM_MOVES: u64 = 8;
const POSITIONS_PER_DEAL: u64 = 24;
/// Positions the exhaustive search may keep before it gives a position up.
const EXHAUSTIVE_LIMIT: usize = 600;
const SOLVER_NODES: u64 = 20_000;
const RANDOM_DEALS: u64 = 60;
const MOST_MOVES_OF_A_RANDOM_GAME: usize = 200;
const FEW_MOVES: usize = 2;
/// Every variant must have this many positions with a win that were compared.
const LEAST_WINNABLE: u32 = 5;
/// All variants together must have this many positions without a win that were compared.
const LEAST_UNWINNABLE: u32 = 150;

type PileCards = Vec<(u16, bool)>;
/// The piles that keep their place in order, then the cells, foundations and columns that are
/// interchangeable, each kind sorted on its own, and the recycles left.
type Key = ([Vec<PileCards>; 4], Option<u32>);

/// The engine's position. Cells, foundations and columns are interchangeable, except the columns
/// of a Spider stock, which deals onto them in order.
fn key(game: &dyn Game) -> Key {
    let stock = game.stock_status();
    let columns_alike = !stock.is_some_and(|status| status.deals_left > Some(0));
    let mut kinds: [Vec<PileCards>; 4] = Default::default();
    for pile in game.piles() {
        let kind = match pile.pile {
            PileRef::Cell(_) => 1,
            PileRef::Foundation(_) => 2,
            PileRef::Tableau(_) if columns_alike => 3,
            PileRef::Tableau(_) | PileRef::Stock | PileRef::Waste | PileRef::Pyramid { .. } => 0,
        };
        let cards = pile.cards.iter().map(|c| (c.card.id.0, c.face_up));
        kinds[kind].push(cards.collect());
    }
    for alike in kinds.iter_mut().skip(1) {
        alike.sort_unstable();
    }
    (kinds, stock.and_then(|status| status.recycles_left))
}

fn cards_on_table(game: &dyn Game) -> usize {
    game.piles()
        .iter()
        .filter(|pile| !matches!(pile.pile, PileRef::Foundation(_) | PileRef::Waste))
        .map(|pile| pile.cards.len())
        .sum()
}

/// Every legal move of the engine, the positions with the fewest cards on the table first. `None`
/// when more than [`EXHAUSTIVE_LIMIT`] positions would be needed.
fn engine_can_win<G: Game + Clone>(mut start: G, played: &[Move]) -> Option<bool> {
    for &mv in played {
        start.apply(mv).unwrap();
    }
    if start.is_won() {
        return Some(true);
    }
    let mut seen = HashSet::from([key(&start)]);
    let mut kept = vec![start];
    let mut open = BinaryHeap::from([(usize::MAX, 0)]);
    while let Some((_, at)) = open.pop() {
        for mv in kept[at].legal_moves() {
            let mut next = kept[at].clone();
            next.apply(mv).unwrap();
            if next.is_won() {
                return Some(true);
            }
            if seen.insert(key(&next)) {
                open.push((usize::MAX - cards_on_table(&next), kept.len()));
                kept.push(next);
            }
        }
        if seen.len() > EXHAUSTIVE_LIMIT {
            return None;
        }
    }
    Some(false)
}

fn naive_can_win(variant: Variant, seed: u64, played: &[Move], rules: NaiveRules) -> Option<bool> {
    let mut game = deal(variant, seed);
    for &mv in played {
        game.apply(mv).unwrap();
    }
    Naive::from_piles(&game.piles()).can_win(rules, EXHAUSTIVE_LIMIT)
}

fn yukon_can_win(rules: YukonRules, seed: u64, played: &[Move]) -> Option<bool> {
    let deck = cards(&(0..52).collect::<Vec<Face>>());
    let fits = |top: Face, card: Face| {
        rules
            .build()
            .fits(deck[usize::from(top)], deck[usize::from(card)])
    };
    let naive = NaiveRules {
        fits: &fits,
        draw: 1,
        redeals: false,
    };
    naive_can_win(Variant::Yukon(rules), seed, played, naive)
}

fn exhaustive_can_win(variant: Variant, seed: u64, played: &[Move]) -> Option<bool> {
    let options = GameOptions::DEFAULT;
    match variant {
        Variant::Klondike(draw) => {
            let naive = NaiveRules {
                fits: &fits_alternating,
                draw: match draw {
                    DrawCount::One => 1,
                    DrawCount::Three => 3,
                },
                redeals: true,
            };
            naive_can_win(variant, seed, played, naive)
        }
        Variant::Yukon(rules) => yukon_can_win(rules, seed, played),
        Variant::FreeCell(rules) => {
            engine_can_win(FreeCell::deal_with(rules, seed, options), played)
        }
        Variant::Spider(suits) => engine_can_win(Spider::deal_with(suits, seed, options), played),
        Variant::Pyramid(rules) => engine_can_win(Pyramid::deal(rules, seed), played),
        Variant::Golf => engine_can_win(Golf::deal_with(seed, options), played),
        Variant::TriPeaks => engine_can_win(TriPeaks::deal_with(seed, options), played),
        Variant::Scorpion(_) => None,
    }
}

fn random_move(rng: &mut SplitMix64, moves: &[Move]) -> Move {
    let bound = u64::try_from(moves.len()).unwrap();
    moves[usize::try_from(rng.below(bound)).unwrap()]
}

/// The winning line without its last few moves, then a few random legal moves.
fn late_position(variant: Variant, seed: u64, line: &[Move], branch: u64) -> Vec<Move> {
    let mut rng = SplitMix64::new(branch);
    let tail = TAILS[usize::try_from(branch).unwrap() % TAILS.len()];
    let mut played = line[..line.len().saturating_sub(tail)].to_vec();
    let mut game = deal(variant, seed);
    for &mv in &played {
        game.apply(mv).unwrap();
    }
    for _ in 0..rng.below(MOST_RANDOM_MOVES + 1) {
        let moves = game.legal_moves();
        if moves.is_empty() {
            break;
        }
        let mv = random_move(&mut rng, &moves);
        game.apply(mv).unwrap();
        played.push(mv);
    }
    played
}

/// Asserts that the answers agree and returns whether the position has a win, when both searches
/// finish. `Unknown` claims nothing.
fn compare(variant: Variant, seed: u64, played: &[Move]) -> Option<bool> {
    let can_win = exhaustive_can_win(variant, seed, played)?;
    let context = format!("{variant:?} seed {seed} after {played:?}");
    match solve_from(variant, seed, played, SolveBudget::nodes(SOLVER_NODES)) {
        Verdict::Winnable { moves } => {
            assert!(can_win, "the exhaustive search missed a win: {context}");
            assert!(
                replays_to_win(variant, seed, played.iter().chain(&moves)),
                "{context}"
            );
        }
        Verdict::Unwinnable => assert!(!can_win, "a win was called impossible: {context}"),
        Verdict::Unknown => return None,
    }
    Some(can_win)
}

/// How many compared positions had a win and how many had none.
#[derive(Default)]
struct Tally {
    winnable: u32,
    unwinnable: u32,
}

impl Tally {
    fn add(&mut self, compared: Option<bool>) {
        match compared {
            Some(true) => self.winnable += 1,
            Some(false) => self.unwinnable += 1,
            None => {}
        }
    }
}

fn near_the_end_of_won_games(variant: Variant, tally: &mut Tally) {
    for &(_, seed, _) in WINNABLE.iter().filter(|deal| deal.0 == variant) {
        let Verdict::Winnable { moves } = solve(variant, seed, SolveBudget::default_for(variant))
        else {
            panic!("{variant:?} seed {seed} should be winnable");
        };
        for branch in 0..POSITIONS_PER_DEAL {
            tally.add(compare(
                variant,
                seed,
                &late_position(variant, seed, &moves, branch),
            ));
        }
    }
}

/// Random games, compared at the first position with few legal moves once the stock cannot be
/// recycled: there a win is often gone.
fn cramped_positions_of_random_games(variant: Variant, tally: &mut Tally) {
    for seed in 0..RANDOM_DEALS {
        let mut game = deal(variant, seed);
        let mut rng = SplitMix64::new(seed);
        let mut played = Vec::new();
        for _ in 0..MOST_MOVES_OF_A_RANDOM_GAME {
            let moves = game.legal_moves();
            if moves.is_empty() {
                break;
            }
            let recycles = game.stock_status().and_then(|status| status.recycles_left);
            if moves.len() <= FEW_MOVES && recycles.unwrap_or(0) == 0 && !played.is_empty() {
                tally.add(compare(variant, seed, &played));
                break;
            }
            let mv = random_move(&mut rng, &moves);
            game.apply(mv).unwrap();
            played.push(mv);
        }
    }
}

#[test]
fn late_positions_are_judged_as_an_exhaustive_search_judges_them() {
    let mut unwinnable = 0;
    for variant in Variant::ALL.into_iter().filter(|&v| has_model(v)) {
        let mut tally = Tally::default();
        near_the_end_of_won_games(variant, &mut tally);
        cramped_positions_of_random_games(variant, &mut tally);
        assert!(
            tally.winnable >= LEAST_WINNABLE,
            "{variant:?}: {}",
            tally.winnable
        );
        unwinnable += tally.unwinnable;
    }
    assert!(unwinnable >= LEAST_UNWINNABLE, "{unwinnable}");
}
