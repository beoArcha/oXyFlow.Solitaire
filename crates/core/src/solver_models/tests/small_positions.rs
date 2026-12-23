//! Random positions near the end of a game, small enough for the naive search.

use crate::card::{Card, CardId, Rank, Suit};
use crate::games::snapshot;
use crate::pile::{PileRef, PileSnapshot};
use crate::rng::SplitMix64;
use crate::solver_models::face::{Face, RANKS, rank, suit};

/// The most high cards that are out in most suits.
const MOST_HIGH_CARDS_OUT: u8 = 2;

pub(in crate::solver_models) fn cards(faces: &[Face]) -> Vec<Card> {
    let card = |&face: &Face| Card {
        id: CardId(u16::from(face)),
        suit: Suit::ALL[usize::from(suit(face))],
        rank: Rank::ALL[usize::from(rank(face))],
    };
    faces.iter().map(card).collect()
}

pub(in crate::solver_models) fn foundations(heights: [u8; 4]) -> Vec<PileSnapshot> {
    (0..4_u8)
        .zip(heights)
        .map(|(s, height)| {
            let home: Vec<Face> = (0..height).map(|r| s * RANKS + r).collect();
            snapshot(PileRef::Foundation(s), &[], &cards(&home))
        })
        .collect()
}

/// A table with a few cards of uneven foundations left out, shuffled into two columns and, with
/// `has_stock`, the talon. Up to `longest_face_up` cards on top of a column are face up.
pub(in crate::solver_models) fn random_position(
    seed: u64,
    has_stock: bool,
    longest_face_up: impl Fn(&[Face]) -> usize,
) -> Vec<PileSnapshot> {
    let mut rng = SplitMix64::new(seed);
    let mut below =
        |bound: usize| usize::try_from(rng.below(u64::try_from(bound).unwrap())).unwrap();
    let mut heights = [RANKS - MOST_HIGH_CARDS_OUT; 4];
    heights[below(4)] -= u8::try_from(1 + below(3)).unwrap();
    let mut out: Vec<Face> = (0..4_u8)
        .flat_map(|s| (heights[usize::from(s)]..RANKS).map(move |r| s * RANKS + r))
        .collect();
    for i in (1..out.len()).rev() {
        out.swap(i, below(i + 1));
    }
    let (mut stock, mut waste, mut columns) = (vec![], vec![], [vec![], vec![]]);
    let share = 3 + below(10);
    for card in out {
        match below(share) {
            0 if has_stock => stock.push(card),
            1 if has_stock => waste.push(card),
            at => columns[at % 2].push(card),
        }
    }
    let mut piles = foundations(heights);
    piles.push(snapshot(PileRef::Stock, &cards(&stock), &[]));
    piles.push(snapshot(PileRef::Waste, &[], &cards(&waste)));
    for (i, column) in (0..).zip(columns).filter(|(_, column)| !column.is_empty()) {
        let up = 1 + below(longest_face_up(&column));
        let (down, up) = column.split_at(column.len() - up);
        piles.push(snapshot(PileRef::Tableau(i), &cards(down), &cards(up)));
    }
    piles
}
