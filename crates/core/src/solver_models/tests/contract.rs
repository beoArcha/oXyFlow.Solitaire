//! The contract of [`Model`] and of its state codecs, checked the same way for every family:
//!
//! - here: every step packs and unpacks, [`Model::apply`] equals [`Model::replay`], the replayed
//!   moves and those of [`Model::settle`] are legal on the engine and reach the same position, and
//!   [`Model::may_finish`] is confirmed by the engine's `forced_finish`;
//! - `step_codes`: the extreme steps of each family and all 65,536 step codes;
//! - `codecs`: the checks a family runs on its own packed layout.

mod codecs;
mod step_codes;

pub(in crate::solver_models) use codecs::{
    Checking, CodecContract, Faults, Picks, assert_same_search,
};

use super::engine::advanced;
use super::models::{ModelVisitor, with_model, with_model_with};
use super::walk::walk_with;
use crate::game::{
    DrawCount, FreeCellCells, FreeCellRules, Game, GameFamily, GameOptions, StockPasses, SuitCount,
    Variant, deal, deal_with,
};
use crate::moves::Move;
use crate::solver::tests::api::WINNABLE;
use crate::solver::{SolveBudget, Verdict, has_model, solve};
use crate::solver_models::search::{Model, StepBuf};
use std::fmt::Debug;

/// How many steps of a position are played, in each order the model gives.
const STEPS_CHECKED: usize = 10;
/// What [`Model::ranked_steps`] may return beyond its cap.
const STEPS_BEYOND_CAP: usize = 1;
const DEALS_READ: u64 = 50;

/// How often a check that depends on the position was made.
#[derive(Default)]
struct Coverage {
    settled: u32,
    finished: u32,
}

/// Whether some safe move of the family is made at once, and whether its model predicts a forced
/// win. Both must then come up, and never in the other families.
struct Expected {
    settles: bool,
    finishes: bool,
}

const fn expected(variant: Variant) -> Expected {
    let (settles, finishes) = match variant {
        Variant::Klondike(_) | Variant::FreeCell(_) | Variant::Yukon(_) => (true, true),
        Variant::Pyramid(_) | Variant::Canfield | Variant::Nestor => (true, false),
        Variant::Spider(_) | Variant::Scorpion(_) => (false, true),
        Variant::Golf | Variant::TriPeaks | Variant::BelleLucie | Variant::MonteCarlo(_) => {
            (false, false)
        }
    };
    Expected { settles, finishes }
}

/// The codes of the steps of `position`, best first: equal only when the columns are in the same
/// order too, which [`Model::key`] does not tell.
fn step_codes_of<M: Model>(position: &M) -> Vec<Option<u16>> {
    let mut steps = StepBuf::new();
    position.steps(&mut steps);
    steps.iter().map(M::pack_step).collect()
}

#[track_caller]
fn assert_same_position<M: Model>(one: &M, other: &M, same_root: bool, context: &str) {
    if same_root {
        assert!(one.key() == other.key(), "{context}: another key");
    }
    assert!(one.same_state(other), "{context}: another position");
    assert_eq!(one.is_won(), other.is_won(), "{context}");
    assert_eq!(one.is_dead(), other.is_dead(), "{context}");
    assert_eq!(one.score(), other.score(), "{context}");
    assert_eq!(one.may_finish(), other.may_finish(), "{context}");
    assert_eq!(step_codes_of(one), step_codes_of(other), "{context}");
}

/// The checks of one position of a game, `read` from the engine.
struct Soundness<'a, R> {
    variant: Variant,
    options: GameOptions,
    read: &'a R,
    coverage: Coverage,
}

impl<M: Model<Step: Debug + Eq>, R: Fn(&dyn Game) -> Option<M>> Soundness<'_, R> {
    fn check(&mut self, game: &dyn Game, place: &str) {
        let position = (self.read)(game).unwrap();
        let mut steps = StepBuf::new();
        position.steps(&mut steps);
        let mut played: Vec<M::Step> = steps.iter().take(STEPS_CHECKED).collect();
        position.ranked_steps(STEPS_CHECKED, &mut steps);
        assert!(steps.len() <= STEPS_CHECKED + STEPS_BEYOND_CAP, "{place}");
        played.extend(
            steps
                .iter()
                .filter(|step| !played.contains(step))
                .collect::<Vec<_>>(),
        );
        for step in played {
            self.check_step(game, &position, step, place);
        }
        self.check_settle(game, &position, place);
        self.check_finish(game, &position, place);
    }

    fn check_step(&self, game: &dyn Game, position: &M, step: M::Step, place: &str) {
        let code = M::pack_step(step).unwrap_or_else(|| panic!("{place}: {step:?} has no code"));
        assert_eq!(M::unpack_step(code), Some(step), "{place}");
        let mut hot = position.clone();
        hot.apply(step);
        let mut cold = position.clone();
        let mut moves = Vec::new();
        cold.replay(step, &mut moves);
        assert_same_position(&hot, &cold, true, place);
        self.assert_engine_reaches(&cold, game, &moves, place);
    }

    fn assert_engine_reaches(&self, position: &M, game: &dyn Game, moves: &[Move], place: &str) {
        let next = advanced(game, moves);
        assert_eq!(position.is_won(), next.is_won(), "{place}: {moves:?}");
        let read = (self.read)(next.as_ref()).unwrap();
        assert_same_position(position, &read, false, place);
    }

    fn check_settle(&mut self, game: &dyn Game, position: &M, place: &str) {
        let mut settled = position.clone();
        let mut moves = Vec::new();
        settled.settle(&mut moves);
        self.assert_engine_reaches(&settled, game, &moves, place);
        self.coverage.settled += u32::from(!moves.is_empty());
        moves.clear();
        settled.settle(&mut moves);
        assert!(moves.is_empty(), "{place}: settled twice");
    }

    fn check_finish(&mut self, game: &dyn Game, position: &M, place: &str) {
        if position.is_won() || !position.may_finish() {
            return;
        }
        let moves = game
            .forced_finish()
            .unwrap_or_else(|| panic!("{place}: no forced finish"));
        assert!(advanced(game, &moves).is_won(), "{place}");
        self.coverage.finished += 1;
    }

    fn check_random_games(&mut self) {
        let variant = self.variant;
        let options = self.options;
        walk_with(variant, options, |game, seed, history| {
            let place = format!("{variant:?} seed {seed} after {} moves", history.len());
            self.check(game, &place);
        });
    }

    fn check_won_games(&mut self) {
        let variant = self.variant;
        for &(_, seed, _) in WINNABLE.iter().filter(|won| won.0 == variant) {
            let Verdict::Winnable { moves } =
                solve(variant, seed, SolveBudget::default_for(variant))
            else {
                panic!("{variant:?} seed {seed} should be winnable");
            };
            let mut game = deal_with(variant, seed, GameOptions::DEFAULT);
            for (at, mv) in moves.into_iter().enumerate() {
                let place = format!("{variant:?} seed {seed} before move {at} of its win");
                self.check(game.as_ref(), &place);
                game.apply(mv).unwrap();
            }
        }
    }
}

struct CheckSoundness(Variant);

impl ModelVisitor for CheckSoundness {
    type Output = ();

    fn visit<M: Model<Step: Debug + Eq>>(self, read: impl Fn(&dyn Game) -> Option<M>) {
        let Self(variant) = self;
        let mut soundness = Soundness {
            variant,
            options: GameOptions::DEFAULT,
            read: &read,
            coverage: Coverage::default(),
        };
        soundness.check_random_games();
        soundness.check_won_games();
        let Coverage { settled, finished } = soundness.coverage;
        let Expected { settles, finishes } = expected(variant);
        assert_eq!(settled > 0, settles, "{variant:?}: {settled} settled");
        assert_eq!(finished > 0, finishes, "{variant:?}: {finished} finished");
    }
}

struct CheckOptionWalk(Variant, GameOptions);

impl ModelVisitor for CheckOptionWalk {
    type Output = ();

    fn visit<M: Model<Step: Debug + Eq>>(self, read: impl Fn(&dyn Game) -> Option<M>) {
        let Self(variant, options) = self;
        let mut soundness = Soundness {
            variant,
            options,
            read: &read,
            coverage: Coverage::default(),
        };
        soundness.check_random_games();
    }
}

#[test]
fn klondike_options_steps_and_settling_agree_with_the_engine() {
    for draw in [DrawCount::One, DrawCount::Three] {
        let variant = Variant::Klondike(draw);
        for passes in [StockPasses::Unlimited, StockPasses::Three, StockPasses::One] {
            for any_empty in [false, true] {
                if passes == StockPasses::Unlimited && !any_empty {
                    continue;
                }
                let options = GameOptions {
                    klondike_passes: passes,
                    klondike_any_empty: any_empty,
                    ..GameOptions::DEFAULT
                };
                with_model_with(variant, options, CheckOptionWalk(variant, options));
            }
        }
    }
}

#[test]
fn spider_deal_empty_steps_and_finish_agree_with_the_engine() {
    let options = GameOptions {
        spider_deal_empty: true,
        ..GameOptions::DEFAULT
    };
    for suits in [SuitCount::One, SuitCount::Two, SuitCount::Four] {
        let variant = Variant::Spider(suits);
        with_model_with(variant, options, CheckOptionWalk(variant, options));
    }
}

#[test]
fn golf_options_steps_agree_with_the_engine() {
    let variant = Variant::Golf;
    for (golf_wrap, golf_king_stops) in [(true, false), (false, true), (true, true)] {
        let options = GameOptions {
            golf_wrap,
            golf_king_stops,
            ..GameOptions::DEFAULT
        };
        with_model_with(variant, options, CheckOptionWalk(variant, options));
    }
}

#[test]
fn freecell_cells_steps_agree_with_the_engine() {
    for rules in [FreeCellRules::Classic, FreeCellRules::BakersGame] {
        let variant = Variant::FreeCell(rules);
        for cells in [FreeCellCells::One, FreeCellCells::Two, FreeCellCells::Three] {
            let options = GameOptions {
                freecell_cells: cells,
                ..GameOptions::DEFAULT
            };
            with_model_with(variant, options, CheckOptionWalk(variant, options));
        }
    }
}

#[test]
fn canfield_options_steps_and_settling_agree_with_the_engine() {
    let variant = Variant::Canfield;
    for (canfield_draw_one, canfield_partial_move) in [(true, false), (false, true), (true, true)] {
        let options = GameOptions {
            canfield_draw_one,
            canfield_partial_move,
            ..GameOptions::DEFAULT
        };
        with_model_with(variant, options, CheckOptionWalk(variant, options));
    }
}

fn check_family(family: GameFamily) {
    let of_family = |&variant: &Variant| variant.family() == family && has_model(variant);
    let variants: Vec<Variant> = Variant::ALL.into_iter().filter(of_family).collect();
    assert!(!variants.is_empty(), "{family:?}");
    for variant in variants {
        with_model(variant, CheckSoundness(variant));
    }
}

#[test]
fn klondike_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::Klondike);
}

#[test]
fn spider_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::Spider);
}

#[test]
fn freecell_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::FreeCell);
}

#[test]
fn pyramid_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::Pyramid);
}

#[test]
fn yukon_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::Yukon);
}

#[test]
fn golf_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::Golf);
}

#[test]
fn tripeaks_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::TriPeaks);
}

#[test]
fn scorpion_steps_settling_and_finish_agree_with_the_engine() {
    check_family(GameFamily::Scorpion);
}

#[test]
fn canfield_steps_and_settling_agree_with_the_engine() {
    check_family(GameFamily::Canfield);
}

#[test]
fn nestor_steps_and_settling_agree_with_the_engine() {
    with_model(Variant::Nestor, CheckSoundness(Variant::Nestor));
}

struct CanRead(Variant);

impl ModelVisitor for CanRead {
    type Output = ();

    fn visit<M: Model<Step: Debug + Eq>>(self, read: impl Fn(&dyn Game) -> Option<M>) {
        for seed in 0..DEALS_READ {
            let game = deal(self.0, seed);
            assert!(read(game.as_ref()).is_some(), "{:?} seed {seed}", self.0);
        }
    }
}

#[test]
fn every_model_reads_every_dealt_game() {
    for variant in Variant::ALL.into_iter().filter(|&v| has_model(v)) {
        with_model(variant, CanRead(variant));
    }
}

#[test]
fn monte_carlo_options_steps_and_settling_agree_with_the_engine() {
    let options = GameOptions {
        monte_carlo_auto_close: true,
        nestor_reserve_row: true,
        ..GameOptions::DEFAULT
    };
    for variant in Variant::ALL
        .into_iter()
        .filter(|variant| variant.family() == GameFamily::MonteCarlo)
    {
        let options = options.for_variant(variant);
        with_model_with(variant, options, CheckOptionWalk(variant, options));
    }
}
