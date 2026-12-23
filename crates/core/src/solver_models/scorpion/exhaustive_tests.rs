//! Exhaustive oracle verification of the Scorpion-family model against an independent naive copy
//! of the Scorpion, Wasp and Three Blind Mice rules (verified against the real engine).

use super::Position;
use super::tests::FAMILY;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{ScorpionRules, Variant};
use crate::games::snapshot;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::rules::{BuildRule, EmptyColumn, suit_index};
use crate::solver_models::face::{self, Face, KING, RANKS, rank, suit};
use crate::solver_models::search::{Strategy, run};
use crate::solver_models::tests::{NO_HOOKS, Table, Tally, can_win, cards, check_table_rules};

const RANDOM_POSITIONS: u64 = 400;
const WASP_POSITIONS: u64 = 1_000;
const ORACLE_LIMIT: usize = 800;
const MODEL_BUDGET: u64 = 200_000;
const LEAST: Tally = Tally {
    won: 20,
    lost: 20,
    dead: 0,
};
const LEAST_WASP: Tally = Tally {
    won: 20,
    lost: 10,
    dead: 0,
};

#[derive(Clone)]
struct NaiveScorpion {
    rules: ScorpionRules,
    columns: Vec<(Vec<Face>, Vec<Face>)>,
    stock: Vec<Face>,
    reserves: Vec<Option<Face>>,
    collected_mask: u8,
}

impl NaiveScorpion {
    fn from_piles(rules: ScorpionRules, piles: &[PileSnapshot]) -> Self {
        let plan = rules.deal_plan();
        let columns = (0..plan.down.len())
            .map(|col| {
                let raw = face::cards_of(piles, PileRef::Tableau(col as u8));
                let hidden = raw.iter().take_while(|c| !c.face_up).count();
                let down = raw[..hidden].iter().map(|c| face::face(c.card)).collect();
                let up = raw[hidden..].iter().map(|c| face::face(c.card)).collect();
                (down, up)
            })
            .collect();
        let stock = if rules.has_stock() {
            face::cards_of(piles, PileRef::Stock)
                .iter()
                .map(|c| face::face(c.card))
                .collect()
        } else {
            Vec::new()
        };
        let reserves = (0..plan.reserves)
            .map(|slot| {
                face::cards_of(piles, PileRef::Cell(slot as u8))
                    .first()
                    .map(|c| face::face(c.card))
            })
            .collect();
        let mut collected_mask = 0_u8;
        for slot in 0..4_u8 {
            let cards = face::cards_of(piles, PileRef::Foundation(slot));
            if cards.len() == usize::from(RANKS) {
                collected_mask |= 1 << suit_index(cards[0].card.suit);
            }
        }
        Self {
            rules,
            columns,
            stock,
            reserves,
            collected_mask,
        }
    }

    fn accepts(&self, to: usize, card: Face) -> bool {
        match self.columns[to].1.last() {
            Some(&top) => face::fits(BuildRule::DownSameSuit, top, card),
            None => match self.rules.empty_column() {
                EmptyColumn::KingOnly => rank(card) == KING,
                EmptyColumn::Any => true,
            },
        }
    }

    fn collect(&mut self, col: usize) {
        let (down, up) = &mut self.columns[col];
        if up.len() < usize::from(RANKS) {
            return;
        }
        let start = up.len() - usize::from(RANKS);
        let run = &up[start..];
        let complete = rank(run[0]) == KING
            && run
                .windows(2)
                .all(|pair| face::fits(BuildRule::DownSameSuit, pair[0], pair[1]));
        if complete {
            let s = suit(run[0]);
            up.truncate(start);
            if up.is_empty()
                && let Some(card) = down.pop()
            {
                up.push(card);
            }
            self.collected_mask |= 1 << s;
        }
    }

    fn flip(&mut self, col: usize) {
        let (down, up) = &mut self.columns[col];
        if up.is_empty()
            && let Some(card) = down.pop()
        {
            up.push(card);
        }
    }
}

type NaiveKey = (
    Vec<(Vec<Face>, Vec<Face>)>,
    Vec<(Vec<Face>, Vec<Face>)>,
    Vec<Face>,
    Vec<Option<Face>>,
    u8,
);

impl Table for NaiveScorpion {
    type Key = NaiveKey;

    fn is_won(&self) -> bool {
        self.collected_mask == 0b1111
    }

    fn successors(&self) -> impl Iterator<Item = Self> {
        let mut next = Vec::new();
        if self.rules.has_stock() && !self.stock.is_empty() {
            let mut dealt = self.clone();
            let count = 3.min(dealt.columns.len());
            for col in 0..count {
                if let Some(card) = dealt.stock.pop() {
                    dealt.columns[col].1.push(card);
                }
            }
            for col in 0..count {
                dealt.collect(col);
            }
            next.push(dealt);
        }
        for slot in 0..self.reserves.len() {
            let Some(card) = self.reserves[slot] else {
                continue;
            };
            for to in 0..self.columns.len() {
                if self.accepts(to, card) {
                    let mut child = self.clone();
                    child.reserves[slot] = None;
                    child.columns[to].1.push(card);
                    child.collect(to);
                    next.push(child);
                }
            }
        }
        for from in 0..self.columns.len() {
            let up_len = self.columns[from].1.len();
            for at in 0..up_len {
                let bottom = self.columns[from].1[at];
                for to in 0..self.columns.len() {
                    if to != from && self.accepts(to, bottom) {
                        let mut child = self.clone();
                        let moved = child.columns[from].1.split_off(at);
                        child.columns[to].1.extend(moved);
                        child.flip(from);
                        child.collect(to);
                        next.push(child);
                    }
                }
            }
        }
        next.into_iter()
    }

    fn key_and_cards_left(&self) -> (NaiveKey, usize) {
        let fixed = self.stock.len().min(self.columns.len());
        let head = self.columns[..fixed].to_vec();
        let mut tail = self.columns[fixed..].to_vec();
        tail.sort();
        let mut reserves = self.reserves.clone();
        reserves.sort();
        let cards_left = self
            .columns
            .iter()
            .map(|(d, u)| d.len() + u.len())
            .sum::<usize>()
            + self.stock.len()
            + self.reserves.iter().flatten().count();
        (
            (
                head,
                tail,
                self.stock.clone(),
                reserves,
                self.collected_mask,
            ),
            cards_left,
        )
    }
}

fn completed_suit_pile(slot: u8, suit: Suit) -> PileSnapshot {
    let cards: Vec<Card> = (0..RANKS)
        .rev()
        .map(|r| Card {
            id: CardId(u16::from(suit_index(suit) * RANKS + r)),
            suit,
            rank: Rank::ALL[usize::from(r)],
        })
        .collect();
    snapshot(PileRef::Foundation(slot), &[], &cards)
}

/// Builds a small position with two or three suits already collected, keeping the search space
/// small enough for the exhaustive naive oracle. Wasp uses two suits across seven non-empty
/// columns so deadlocked positions occur alongside winnable ones.
fn small_position(rules: ScorpionRules, seed: u64) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut below = |bound: usize| usize::try_from(rng.below(bound as u64)).unwrap();
    let two_suits = rules == ScorpionRules::Wasp;
    let mut piles = vec![
        completed_suit_pile(0, Suit::Clubs),
        completed_suit_pile(1, Suit::Diamonds),
    ];
    let mut pool: Vec<Face> = (0..RANKS)
        .map(|r| suit_index(Suit::Spades) * RANKS + r)
        .collect();
    if two_suits {
        pool.extend((0..RANKS).map(|r| suit_index(Suit::Hearts) * RANKS + r));
    } else {
        piles.push(completed_suit_pile(2, Suit::Hearts));
    }
    for i in (1..pool.len()).rev() {
        pool.swap(i, below(i + 1));
    }
    let mut rest = pool.into_iter();
    if rules.has_stock() && below(2) == 0 {
        let stock_n = 1 + below(3);
        let stock: Vec<Face> = rest.by_ref().take(stock_n).collect();
        piles.push(snapshot(PileRef::Stock, &cards(&stock), &[]));
    }
    if rules.deal_plan().reserves > 0 {
        for slot in 0..2_u8 {
            if below(2) == 0
                && let Some(card) = rest.next()
            {
                piles.push(snapshot(PileRef::Cell(slot), &[], &cards(&[card])));
            }
        }
    }
    let active = if two_suits { 7 } else { 3 + below(2) };
    let mut cols: Vec<Vec<Face>> = vec![Vec::new(); active];
    for (i, card) in rest.enumerate() {
        let col = if two_suits && i < active {
            i
        } else {
            below(active)
        };
        cols[col].push(card);
    }
    for (index, col) in cols.into_iter().enumerate() {
        if col.is_empty() {
            continue;
        }
        let max_down = (col.len() - 1).min(2);
        let down_n = below(max_down + 1);
        let (down, up) = col.split_at(down_n);
        piles.push(snapshot(
            PileRef::Tableau(index as u8),
            &cards(down),
            &cards(up),
        ));
    }
    piles
}

fn agrees_with_naive_oracle(rules: ScorpionRules) {
    let positions = if rules == ScorpionRules::Wasp {
        WASP_POSITIONS
    } else {
        RANDOM_POSITIONS
    };
    let least = if rules == ScorpionRules::Wasp {
        LEAST_WASP
    } else {
        LEAST
    };
    let mut tally = Tally::default();
    for seed in 0..positions {
        let piles = small_position(rules, seed);
        let Some(truth) = can_win(NaiveScorpion::from_piles(rules, &piles), ORACLE_LIMIT) else {
            continue;
        };
        let position = Position::from_piles(rules, &piles).unwrap();
        let outcome = run(Strategy::BestFirst, &position, MODEL_BUDGET, NO_HOOKS).outcome;
        tally.judge_model(&format!("{rules:?} {seed}"), truth, &position, &outcome);
    }
    tally.assert_at_least(least, &format!("{rules:?}"));
}

#[test]
fn the_naive_scorpion_rules_are_the_engine_rules() {
    for rules in FAMILY {
        check_table_rules(Variant::Scorpion(rules), |piles| {
            NaiveScorpion::from_piles(rules, piles)
        });
    }
}

#[test]
fn the_model_agrees_with_the_naive_oracle_on_random_small_classic_positions() {
    agrees_with_naive_oracle(ScorpionRules::Classic);
}

#[test]
fn the_model_agrees_with_the_naive_oracle_on_random_small_wasp_positions() {
    agrees_with_naive_oracle(ScorpionRules::Wasp);
}

#[test]
fn the_model_agrees_with_the_naive_oracle_on_random_small_mice_positions() {
    agrees_with_naive_oracle(ScorpionRules::ThreeBlindMice);
}
