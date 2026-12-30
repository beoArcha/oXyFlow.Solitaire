//! `solve_from` judged by the oracle, on positions reached by legal play from real deals: near the
//! end of a winning line followed by random moves, and where a random game has few moves left.
//! Klondike and the Yukon family use the naive rules of `naive.rs`, the other games the engine
//! itself. Spider with two and four suits never answers "unwinnable", and no position without a win
//! is reached for draw-1 Klondike here (the random small positions of
//! `klondike/exhaustive_tests.rs` cover those).

use super::models::{ModelVisitor, with_model};
use super::{Naive, NaiveRules, Tally, advanced, can_win, cards};
use crate::game::{DrawCount, Game, GameFamily, GameOptions, Variant, YukonRules, deal, deal_with};
use crate::moves::Move;
use crate::pile::PileSnapshot;
use crate::rng::SplitMix64;
use crate::solver::tests::api::WINNABLE;
use crate::solver::{SolveBudget, Verdict, has_model, solve, solve_from};
use crate::solver_models::face::{Face, fits_alternating};
use crate::solver_models::monte_carlo::reference_tests::can_win_on_engine;
use crate::solver_models::search::Model;
use std::fmt::Debug;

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
const LEAST_PER_VARIANT: Tally = Tally {
    won: 5,
    lost: 0,
    dead: 0,
};

fn yukon_can_win(rules: YukonRules, piles: &[PileSnapshot]) -> Option<bool> {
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
    Naive::from_piles(piles).can_win(naive, EXHAUSTIVE_LIMIT)
}

fn truth(variant: Variant, game: &dyn Game) -> Option<bool> {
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
            Naive::from_piles(&game.piles()).can_win(naive, EXHAUSTIVE_LIMIT)
        }
        Variant::Yukon(rules) => yukon_can_win(rules, &game.piles()),
        Variant::FreeCell(_)
        | Variant::Spider(_)
        | Variant::Pyramid(_)
        | Variant::Scorpion(_)
        | Variant::Golf
        | Variant::TriPeaks
        | Variant::Canfield
        | Variant::Nestor => can_win(game.fork(), EXHAUSTIVE_LIMIT),
        Variant::MonteCarlo(rules) => can_win_on_engine(rules, game, EXHAUSTIVE_LIMIT),
        Variant::BelleLucie => None,
    }
}

/// Whether the dead test of the model gives a game up.
struct IsDead<'a>(&'a dyn Game);

impl ModelVisitor for IsDead<'_> {
    type Output = bool;

    fn visit<M: Model<Step: Debug + Eq>>(self, read: impl Fn(&dyn Game) -> Option<M>) -> bool {
        read(self.0).unwrap().is_dead()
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

/// Judges the position after `played`, unless one of the two searches would be too large.
fn judge(variant: Variant, seed: u64, played: &[Move], tally: &mut Tally) {
    let game = advanced(
        deal_with(variant, seed, GameOptions::DEFAULT).as_ref(),
        played,
    );
    let Some(truth) = truth(variant, game.as_ref()) else {
        return;
    };
    let context = format!("{variant:?} seed {seed} after {played:?}");
    let verdict = solve_from(variant, seed, played, SolveBudget::nodes(SOLVER_NODES));
    if let Verdict::Winnable { moves } = &verdict {
        assert!(advanced(game.as_ref(), moves).is_won(), "{context}");
    }
    let is_dead = with_model(variant, IsDead(game.as_ref()));
    tally.judge(&context, truth, is_dead, &verdict);
}

fn near_the_end_of_won_games(variant: Variant, tally: &mut Tally) {
    for &(_, seed, _) in WINNABLE.iter().filter(|deal| deal.0 == variant) {
        let Verdict::Winnable { moves } = solve(variant, seed, SolveBudget::default_for(variant))
        else {
            panic!("{variant:?} seed {seed} should be winnable");
        };
        for branch in 0..POSITIONS_PER_DEAL {
            let played = late_position(variant, seed, &moves, branch);
            judge(variant, seed, &played, tally);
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
                judge(variant, seed, &played, tally);
                break;
            }
            let mv = random_move(&mut rng, &moves);
            game.apply(mv).unwrap();
            played.push(mv);
        }
    }
}

/// Random games, judged at the first position that the dead test of the model gives up.
fn given_up_positions_of_random_games(variant: Variant, tally: &mut Tally) {
    for seed in 0..RANDOM_DEALS {
        let mut game = deal_with(variant, seed, GameOptions::DEFAULT);
        let mut rng = SplitMix64::new(seed);
        let mut played = Vec::new();
        while played.len() < MOST_MOVES_OF_A_RANDOM_GAME {
            if with_model(variant, IsDead(game.as_ref())) {
                judge(variant, seed, &played, tally);
                break;
            }
            let moves = game.legal_moves();
            if moves.is_empty() {
                break;
            }
            let mv = random_move(&mut rng, &moves);
            game.apply(mv).unwrap();
            played.push(mv);
        }
    }
}

/// Compares the late positions of every variant of `family`. Together they must hold at least
/// `lost` positions without a win, and `dead` ones that the dead test of the model gives up; 0 when
/// it has none, or when no random game reaches one (Spider, see `spider/exhaustive_tests.rs`).
fn check_family(family: GameFamily, lost: u32, dead: u32) {
    let mut all = Tally::default();
    let of_family = |&variant: &Variant| variant.family() == family && has_model(variant);
    for variant in Variant::ALL.into_iter().filter(of_family) {
        let mut tally = Tally::default();
        near_the_end_of_won_games(variant, &mut tally);
        cramped_positions_of_random_games(variant, &mut tally);
        if dead > 0 {
            given_up_positions_of_random_games(variant, &mut tally);
        }
        tally.assert_at_least(LEAST_PER_VARIANT, &format!("{variant:?}"));
        all.add(tally);
    }
    let won = LEAST_PER_VARIANT.won;
    all.assert_at_least(Tally { won, lost, dead }, &format!("{family:?}"));
}

#[test]
fn late_klondike_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Klondike, 2, 0);
}

#[test]
fn late_spider_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Spider, 3, 0);
}

#[test]
fn late_freecell_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::FreeCell, 70, 0);
}

#[test]
fn late_pyramid_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Pyramid, 40, 20);
}

#[test]
fn late_yukon_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Yukon, 70, 0);
}

#[test]
fn late_golf_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Golf, 35, 30);
}

#[test]
fn late_tripeaks_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::TriPeaks, 30, 25);
}

#[test]
fn late_canfield_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Canfield, 0, 0);
}

#[test]
fn late_scorpion_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::Scorpion, 20, 0);
}

#[test]
fn late_monte_carlo_positions_are_judged_as_the_oracle_judges_them() {
    check_family(GameFamily::MonteCarlo, 30, 30);
}
