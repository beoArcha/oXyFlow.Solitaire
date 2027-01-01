//! The steps a model searches are the legal moves of the engine, for every variant with a model and
//! every combination of its rule options. A model that misses a move could call a deal that can be
//! won "unwinnable", and nothing else would notice.
//!
//! The variants and options come from the definitions of the games, so a new one is compared as soon
//! as it exists. The moves that a model leaves out on purpose are listed in [`left_out_by`], and a
//! listed reason that never comes up fails the check too.
//!
//! Two things are outside this comparison: [`Model::settle`], which plays safe moves at once and so
//! skips the other moves of that position, and [`Model::ranked_steps`], whose search never proves a
//! deal unwinnable.

use super::models::{ModelVisitor, with_model_with};
use super::walk::{same_moves, walk_with};
use crate::card::{Card, Rank};
use crate::game::{Game, GameFamily, GameOptions, OptionDef, Variant, deal_with};
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot, TableCard};
use crate::rules::fits_same_suit;
use crate::solver::tests::api::WINNABLE;
use crate::solver::{SolveBudget, Verdict, has_model, solve};
use crate::solver_models::search::{Model, StepBuf};
use crate::test_support::pile_len;
use std::cell::OnceCell;
use std::collections::HashSet;
use std::fmt::{Debug, Display};

/// The plays after stock moves are compared in every so many positions of a game: a whole pass of the
/// stock at each of them would take most of the time, and the next positions differ little.
const PASS_STRIDE: usize = 4;

/// A move, and the stock moves played right before it.
type Played = (usize, Move);

/// How far below a safe card of Klondike the lowest card of its own color may be that is not home:
/// that one can go home itself.
const KLONDIKE_COLOR_LAG: u8 = 2;

/// Why a model may leave a legal move out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Reason {
    /// A stock move alone only prepares the play of a card it brings up. The model searches the two
    /// together, and the check asks for the plays after every number of stock moves instead.
    StockBelongsToThePlay,
    /// The model plays the same cards to another empty pile that is just like this one.
    TwinOfAnEmptyPile,
    /// A whole column without face-down cards onto an empty one only swaps two columns that are
    /// alike.
    SwapsTwoColumns,
    /// No card can need this one as a base any more, so it never has to come back from home.
    SafeAtHome,
    /// The cards lie on the only card they can be built on, and only they can be built on it, so an
    /// empty column gains nothing. Not while a stock card may still fall between them.
    SplitsARun,
}

/// The moves that the models of `family` leave out on purpose. Monte Carlo also fixes the order of
/// removals that do not hinder each other, but only after a step of its own: its tests compare that.
const fn left_out_by(family: GameFamily) -> &'static [Reason] {
    match family {
        GameFamily::Klondike | GameFamily::Yukon => &[
            Reason::StockBelongsToThePlay,
            Reason::TwinOfAnEmptyPile,
            Reason::SwapsTwoColumns,
            Reason::SafeAtHome,
        ],
        GameFamily::Canfield => &[
            Reason::StockBelongsToThePlay,
            Reason::TwinOfAnEmptyPile,
            Reason::SwapsTwoColumns,
        ],
        GameFamily::FreeCell | GameFamily::Spider => {
            &[Reason::TwinOfAnEmptyPile, Reason::SwapsTwoColumns]
        }
        GameFamily::Scorpion => &[
            Reason::TwinOfAnEmptyPile,
            Reason::SwapsTwoColumns,
            Reason::SplitsARun,
        ],
        GameFamily::MonteCarlo
        | GameFamily::Pyramid
        | GameFamily::Golf
        | GameFamily::TriPeaks
        | GameFamily::BelleLucie => &[],
    }
}

/// Where a move was compared: the table, and what the model plays there.
struct Place<'a> {
    variant: Variant,
    piles: &'a [PileSnapshot],
    given: &'a HashSet<Played>,
}

impl Place<'_> {
    fn cards(&self, pile: PileRef) -> &[TableCard] {
        let found = self.piles.iter().find(|snapshot| snapshot.pile == pile);
        found.map_or(&[], |snapshot| &snapshot.cards)
    }

    fn is_empty(&self, pile: PileRef) -> bool {
        self.cards(pile).is_empty()
    }

    /// Whether the stock will still deal a card of its own onto `pile`, so that it is like no other.
    fn awaits_a_stock_card(&self, pile: PileRef) -> bool {
        let PileRef::Tableau(column) = pile else {
            return false;
        };
        let deals_onto_columns = matches!(
            self.variant.family(),
            GameFamily::Spider | GameFamily::Scorpion
        );
        deals_onto_columns && usize::from(column) < pile_len(self.piles, PileRef::Stock)
    }

    fn are_alike(&self, one: PileRef, other: PileRef) -> bool {
        std::mem::discriminant(&one) == std::mem::discriminant(&other)
            && !self.awaits_a_stock_card(one)
            && !self.awaits_a_stock_card(other)
    }

    /// Whether the model makes `played` with another empty pile as its target, one that `accepts`.
    fn has_twin(&self, (draws, mv): Played, accepts: impl Fn(PileRef, PileRef) -> bool) -> bool {
        let Move::Transfer { from, to, count } = mv else {
            return false;
        };
        let twin = |to| (draws, Move::Transfer { from, to, count });
        self.is_empty(to)
            && self.piles.iter().any(|other| {
                other.cards.is_empty()
                    && accepts(to, other.pile)
                    && self.given.contains(&twin(other.pile))
            })
    }

    fn swaps_two_columns(&self, mv: Move, accepts: impl Fn(PileRef, PileRef) -> bool) -> bool {
        let Move::Transfer { from, to, count } = mv else {
            return false;
        };
        let column = self.cards(from);
        matches!(from, PileRef::Tableau(_))
            && self.is_empty(to)
            && accepts(from, to)
            && column.len() == usize::from(count)
            && column.iter().all(|card| card.face_up)
    }

    fn splits_a_run(&self, mv: Move) -> bool {
        let Move::Transfer { from, to, count } = mv else {
            return false;
        };
        let column = self.cards(from);
        let start = column.len() - usize::from(count);
        self.is_empty(to)
            && self.is_empty(PileRef::Stock)
            && start > 0
            && column[start - 1].face_up
            && fits_same_suit(column[start - 1].card, column[start].card)
    }

    fn is_home(&self, card: Card) -> bool {
        self.piles.iter().any(|snapshot| {
            matches!(snapshot.pile, PileRef::Foundation(_))
                && snapshot.cards.iter().any(|home| home.card == card)
        })
    }

    /// The cards that lie outside the foundations.
    fn cards_out(&self) -> impl Iterator<Item = Card> {
        let out = |snapshot: &&PileSnapshot| !matches!(snapshot.pile, PileRef::Foundation(_));
        let piles = self.piles.iter().filter(out);
        piles.flat_map(|snapshot| snapshot.cards.iter().map(|card| card.card))
    }

    fn is_safe_at_home(&self, mv: Move) -> bool {
        let Move::Transfer {
            from: from @ PileRef::Foundation(_),
            ..
        } = mv
        else {
            return false;
        };
        let Some(top) = self.cards(from).last() else {
            return false;
        };
        match self.variant {
            Variant::Klondike(_) => self.is_safe_in_klondike(top.card),
            Variant::Yukon(rules) => {
                self.hosts_nobody(top.card, |base, card| rules.build().fits(base, card))
            }
            _ => false,
        }
    }

    /// An ace or a two; or a card for which every lower card of the other color is home, and every
    /// card of its own color more than two ranks below it.
    fn is_safe_in_klondike(&self, card: Card) -> bool {
        let below = |out: Card| card.rank.index().saturating_sub(out.rank.index());
        let may_need = |out: Card| {
            let same_color = out.suit.color() == card.suit.color();
            below(out) > if same_color { KLONDIKE_COLOR_LAG } else { 0 }
        };
        card.rank <= Rank::Two || !self.cards_out().any(may_need)
    }

    /// Every card that could lie on `card` is home, and every card that could lie on those.
    fn hosts_nobody(&self, card: Card, fits: impl Fn(Card, Card) -> bool) -> bool {
        let deck = || self.piles.iter().flat_map(|snapshot| &snapshot.cards);
        let mut guests = deck().filter(|guest| fits(card, guest.card));
        !self.cards_out().any(|out| fits(card, out))
            && guests.all(|guest| {
                self.is_home(guest.card) && !self.cards_out().any(|out| fits(guest.card, out))
            })
    }

    fn explains(&self, reason: Reason, played: Played) -> bool {
        let alike = |one, other| self.are_alike(one, other);
        match reason {
            Reason::StockBelongsToThePlay => played.1 == Move::Stock,
            Reason::TwinOfAnEmptyPile => self.has_twin(played, alike),
            Reason::SwapsTwoColumns => self.swaps_two_columns(played.1, alike),
            Reason::SafeAtHome => self.is_safe_at_home(played.1),
            Reason::SplitsARun => self.splits_a_run(played.1),
        }
    }

    /// Not a reason but a defect of the Spider model that is still open: it takes its columns for
    /// alike although the stock will deal a different card onto each. Delete this when it is fixed.
    fn is_open_difference(&self, played: Played) -> bool {
        let any = |_, _| true;
        self.variant.family() == GameFamily::Spider
            && !self.is_empty(PileRef::Stock)
            && (self.has_twin(played, any) || self.swaps_two_columns(played.1, any))
    }
}

/// A deal and the moves that win it under the default rules.
type Win = (u64, Vec<Move>);

/// What came up while the models of one family were compared.
#[derive(Default)]
struct Seen {
    reasons: HashSet<Reason>,
    open_differences: usize,
}

struct SameMoves<'a> {
    variant: Variant,
    options: GameOptions,
    /// Solved only after the random games, so that a missing move is reported as such and not as a
    /// win the solver no longer finds.
    wins: &'a OnceCell<Vec<Win>>,
    seen: &'a mut Seen,
}

impl SameMoves<'_> {
    fn joins_stock_moves(&self) -> bool {
        left_out_by(self.variant.family()).contains(&Reason::StockBelongsToThePlay)
    }

    /// The moves the steps of `position` begin with.
    fn model_moves<M: Model>(&self, position: &M) -> HashSet<Played> {
        let mut steps = StepBuf::new();
        position.steps(&mut steps);
        let played = steps.iter().map(|step| {
            let mut moves = Vec::new();
            position.clone().replay(step, &mut moves);
            let is_stock = |mv: &&Move| **mv == Move::Stock;
            let draws = if self.joins_stock_moves() {
                moves.iter().take_while(is_stock).count()
            } else {
                0
            };
            (draws, moves[draws])
        });
        played.collect()
    }

    fn compare<M: Model>(
        &mut self,
        game: &dyn Game,
        position: &M,
        after_stock_moves: bool,
        context: &dyn Display,
    ) {
        let mut given = self.model_moves(position);
        let mut expected = direct_moves(game);
        if after_stock_moves {
            expected.extend(plays_after_stock_moves(game));
        } else {
            given.retain(|&(draws, _)| draws == 0);
        }
        let place = Place {
            variant: self.variant,
            piles: &game.piles(),
            given: &given,
        };
        expected.retain(|&played| given.contains(&played) || !self.may_miss(&place, played));
        same_moves(given.iter().copied().collect(), expected, context);
    }

    fn may_miss(&mut self, place: &Place, played: Played) -> bool {
        let mut reasons = left_out_by(self.variant.family()).iter().copied();
        if let Some(reason) = reasons.find(|&reason| place.explains(reason, played)) {
            self.seen.reasons.insert(reason);
            return true;
        }
        let is_open = place.is_open_difference(played);
        self.seen.open_differences += usize::from(is_open);
        is_open
    }
}

fn direct_moves(game: &dyn Game) -> Vec<Played> {
    game.legal_moves().into_iter().map(|mv| (0, mv)).collect()
}

/// The plays of every card that stock moves alone bring to the top of the waste. A length of the
/// waste that comes back means a table that was there before.
fn plays_after_stock_moves(game: &dyn Game) -> Vec<Played> {
    let waste_len = |game: &dyn Game| pile_len(&game.piles(), PileRef::Waste);
    let from_waste =
        |mv: &Move| matches!(mv, Move::Transfer { from, .. } if *from == PileRef::Waste);
    let mut played = Vec::new();
    let mut lengths = HashSet::from([waste_len(game)]);
    let mut game = game.fork();
    for draws in 1.. {
        if game.apply(Move::Stock).is_err() || !lengths.insert(waste_len(game.as_ref())) {
            break;
        }
        let plays = game.legal_moves().into_iter().filter(from_waste);
        played.extend(plays.map(|mv| (draws, mv)));
    }
    played
}

impl ModelVisitor for SameMoves<'_> {
    type Output = ();

    /// Compares along random games, and along the known wins for the late tables that random games
    /// do not reach. A win ends early where the options forbid its next move.
    fn visit<M: Model<Step: Debug + Eq>>(mut self, read: impl Fn(&dyn Game) -> Option<M>) {
        let (variant, options, wins) = (self.variant, self.options, self.wins);
        let joins_stock_moves = self.joins_stock_moves();
        let mut check = |game: &dyn Game, seed: u64, history: &[Move]| {
            let position = read(game).unwrap();
            let context = format_args!("{variant:?} {options:?} seed {seed} after {history:?}");
            let after_stock_moves = joins_stock_moves && history.len().is_multiple_of(PASS_STRIDE);
            self.compare(game, &position, after_stock_moves, &context);
        };
        walk_with(variant, options, &mut check);
        for (seed, moves) in wins.get_or_init(|| known_wins(variant)) {
            let mut game = deal_with(variant, *seed, options);
            for (at, &mv) in moves.iter().enumerate() {
                check(game.as_ref(), *seed, &moves[..at]);
                if game.apply(mv).is_err() {
                    break;
                }
            }
        }
    }
}

fn known_wins(variant: Variant) -> Vec<Win> {
    let known = WINNABLE.iter().filter(|won| won.0 == variant);
    let solved = known.map(|&(_, seed, _)| {
        let verdict = solve(variant, seed, SolveBudget::default_for(variant));
        let Verdict::Winnable { moves } = verdict else {
            panic!("{variant:?} seed {seed} should be winnable");
        };
        (seed, moves)
    });
    solved.collect()
}

/// Every combination of the values of every rule option of `variant`.
fn rule_sets(variant: Variant) -> Vec<GameOptions> {
    let with_each_value = |sets: Vec<GameOptions>, option: &OptionDef| {
        let values = 0..option.values.as_strs().len();
        let pairs = values.flat_map(|value| sets.iter().map(move |&set| (set, value)));
        let changed = pairs.map(|(mut set, value)| {
            assert!(option.apply(&mut set, value), "{}", option.name);
            set
        });
        changed.collect()
    };
    let options = variant.rules().options();
    options
        .iter()
        .fold(vec![GameOptions::DEFAULT], with_each_value)
}

fn check_family(family: GameFamily) {
    let mut seen = Seen::default();
    let variants = Variant::DEFINED.into_iter();
    for variant in variants.filter(|&v| v.family() == family && has_model(v)) {
        let wins = OnceCell::new();
        for options in rule_sets(variant) {
            let check = SameMoves {
                variant,
                options,
                wins: &wins,
                seen: &mut seen,
            };
            with_model_with(variant, options, check);
        }
    }
    for reason in left_out_by(family) {
        assert!(seen.reasons.contains(reason), "{family:?} never {reason:?}");
    }
    let has_open_difference = family == GameFamily::Spider;
    assert_eq!(seen.open_differences > 0, has_open_difference, "{family:?}");
}

#[test]
fn every_model_gives_the_moves_of_the_engine_under_every_option() {
    std::thread::scope(|scope| {
        for family in GameFamily::DEFINED {
            scope.spawn(move || check_family(family));
        }
    });
}
