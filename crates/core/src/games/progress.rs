//! Hint profiles. Every game ranks its moves by its own rules; a profile says whether the
//! hint first looks ahead for the legal moves that improve the table the most. The profile of each
//! game is the one that won the most deals played by hints only, and the result is
//! a ranked list of candidates that the session filters by position.

use crate::game::Game;
use crate::games::append_unique;
use crate::moves::Move;
use crate::pile::{PileRef, PileSnapshot, TableCard};

/// A card on a foundation.
const HOME: i32 = 100;
/// A face-down card still to turn over.
const HIDDEN: i32 = 25;
/// An empty tableau column.
const EMPTY_COLUMN: i32 = 6;
/// An empty free cell, or a reserve place whose card is in play.
const FREE_CELL: i32 = 3;
/// A face-up card resting on the next higher rank.
const LINKED: i32 = 4;
/// A linked card that also follows the suit of the card beneath it.
const SAME_SUIT: i32 = 2;
/// Most positions one hint looks at, both depths together, so a hint stays near a millisecond; the
/// interface asks for it once per position and keeps the answer.
const LOOK_BUDGET: usize = 400;

/// Stock cards a hint with player knowledge remembers by default.
const DEFAULT_STOCK_MEMORY: u8 = 3;

/// How far the table is towards a win; higher is better.
pub(crate) fn score(piles: &[PileSnapshot]) -> i32 {
    piles.iter().map(pile_score).sum()
}

fn pile_score(snapshot: &PileSnapshot) -> i32 {
    let count = i32::try_from(snapshot.cards.len()).unwrap_or(i32::MAX / HOME);
    match snapshot.pile {
        PileRef::Foundation(_) => count * HOME,
        PileRef::Cell(_) if snapshot.cards.is_empty() => FREE_CELL,
        PileRef::Tableau(_) if snapshot.cards.is_empty() => EMPTY_COLUMN,
        PileRef::Tableau(_) => column_score(&snapshot.cards),
        _ => 0,
    }
}

fn column_score(cards: &[TableCard]) -> i32 {
    let hidden = cards.iter().filter(|card| !card.face_up).count();
    let hidden = i32::try_from(hidden).unwrap_or(i32::MAX / HIDDEN);
    let links: i32 = cards.windows(2).map(link_score).sum();
    links - hidden * HIDDEN
}

fn link_score(pair: &[TableCard]) -> i32 {
    let [under, over] = pair else {
        return 0;
    };
    if !under.face_up || !over.face_up || over.card.rank.index() + 1 != under.card.rank.index() {
        return 0;
    }
    if over.card.suit == under.card.suit {
        LINKED + SAME_SUIT
    } else {
        LINKED
    }
}

/// How a game picks its hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HintProfile {
    /// Only the game's own ranked rules.
    Rules,
    /// The move with the largest strict gain one move ahead, else the rules.
    #[allow(
        dead_code,
        reason = "one of the three profiles; no game measures best with it yet"
    )]
    Step,
    /// As `Step`, and when no move gains, the move that sets up the largest gain two moves deep,
    /// else the rules.
    Lookahead,
}

/// What a hint may know about the cards the player cannot see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintKnowledge {
    /// Every card, face-down cards and the stock order included.
    Full,
    /// Only what the player can see: the look ahead never goes past a move that turns a card
    /// over or draws from the stock. `stock_memory` is how many stock cards already seen the
    /// player remembers; the solver sampling reads it through the session's stock memory.
    Player { stock_memory: u8 },
    /// Only what the player can see, as with `Player`, and the game's own ranked rules with their
    /// look ahead: it never goes past a move that turns a card over or draws from the stock, and
    /// the solver and its sampling are never asked.
    Rules,
}

impl HintKnowledge {
    /// The most stock cards a hint may remember: the full Klondike stock; a shorter stock
    /// caps what is remembered.
    pub const MAX_STOCK_MEMORY: u8 = 24;
    /// The fewest stock cards a hint may remember.
    pub const MIN_STOCK_MEMORY: u8 = 1;
    /// The knowledge of a hint in play: the player's, remembering three stock cards.
    pub const DEFAULT: HintKnowledge = HintKnowledge::Player {
        stock_memory: DEFAULT_STOCK_MEMORY,
    };
}

impl Default for HintKnowledge {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The hint candidates of `game` under `profile` and `knowledge`, best first and without
/// duplicates; `rules` is the game's own ranked list.
pub(crate) fn candidates<G: Game + Clone>(
    game: &G,
    profile: HintProfile,
    knowledge: HintKnowledge,
    rules: impl FnOnce() -> Vec<Move>,
) -> Vec<Move> {
    let mut ranked = match profile {
        HintProfile::Rules => Vec::new(),
        HintProfile::Step => ranked_steps(game, false, knowledge),
        HintProfile::Lookahead => ranked_steps(game, true, knowledge),
    };
    append_unique(&mut ranked, rules());
    stock_last(&mut ranked);
    ranked
}

fn stock_last(ranked: &mut Vec<Move>) {
    if let Some(index) = ranked.iter().position(|&mv| mv == Move::Stock) {
        let stock = ranked.remove(index);
        ranked.push(stock);
    }
}

/// Face-down cards on the table and cards in the stock: a move that lowers either shows the
/// player a card they did not know.
fn unseen(piles: &[PileSnapshot]) -> usize {
    piles
        .iter()
        .map(|snapshot| match snapshot.pile {
            PileRef::Stock => snapshot.cards.len(),
            _ => snapshot.cards.iter().filter(|card| !card.face_up).count(),
        })
        .sum()
}

/// Whether `next` is the same table as `current` with the tableau columns in any order: the
/// same non-tableau piles and the same multiset of tableau columns.
fn same_table_up_to_columns(current: &[PileSnapshot], next: &[PileSnapshot]) -> bool {
    if current.len() != next.len() {
        return false;
    }
    let mut taken = vec![false; next.len()];
    for pile in current {
        let found = next.iter().zip(&mut taken).position(|(candidate, used)| {
            !*used
                && (candidate.pile == pile.pile
                    || (candidate.pile.is_tableau() && pile.pile.is_tableau()))
                && candidate.cards == pile.cards
        });
        let Some(index) = found else {
            return false;
        };
        taken[index] = true;
    }
    true
}

/// The look-ahead candidates: the legal moves with a strict gain in [`score`], the largest gain
/// first; then, when nothing gains and `setups` is on, the moves that set up the largest gain two
/// moves deep (a free cell used, a run split to reach a card). A first move that leaves the table
/// unchanged up to the order of the tableau columns is dropped before either ranking, so its
/// follow-up is never peeked at. The first of equals keeps the order of [`Game::legal_moves`].
fn ranked_steps<G: Game + Clone>(game: &G, setups: bool, knowledge: HintKnowledge) -> Vec<Move> {
    let piles = game.piles();
    let base = score(&piles);
    let hidden = unseen(&piles);
    let firsts: Vec<(Move, G)> = successors(game)
        .filter(|(_, next)| !same_table_up_to_columns(&piles, &next.piles()))
        .collect();
    let mut budget = LOOK_BUDGET.saturating_sub(firsts.len());
    let looked: Vec<(i32, bool, Move, G)> = firsts
        .into_iter()
        .map(|(mv, next)| {
            let next_piles = next.piles();
            let gain = score(&next_piles) - base;
            (gain, unseen(&next_piles) < hidden, mv, next)
        })
        .collect();
    let gains: Vec<(i32, Move)> = looked
        .iter()
        .filter(|step| step.0 > 0)
        .map(|step| (step.0, step.2))
        .collect();
    if !gains.is_empty() || !setups {
        return ranked_by_gain(gains);
    }
    let setups = looked
        .into_iter()
        .filter(|(_, reveals, _, _)| knowledge == HintKnowledge::Full || !reveals)
        .filter_map(|(gain, _, mv, next)| {
            if budget == 0 {
                return None;
            }
            let reach = best_gain(&next, &mut budget).map_or(gain, |follow| gain + follow);
            (reach > 0).then_some((reach, mv))
        })
        .collect();
    ranked_by_gain(setups)
}

/// `scored` by score, the highest first; a stable sort keeps the original order between equals.
fn ranked_by_gain(mut scored: Vec<(i32, Move)>) -> Vec<Move> {
    scored.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
    scored.into_iter().map(|(_, mv)| mv).collect()
}

fn successors<G: Game + Clone>(game: &G) -> impl Iterator<Item = (Move, G)> + '_ {
    game.legal_moves().into_iter().filter_map(|mv| {
        let mut next = game.clone();
        next.apply(mv).ok().map(|()| (mv, next))
    })
}

fn best_gain<G: Game + Clone>(game: &G, budget: &mut usize) -> Option<i32> {
    let base = score(&game.piles());
    let mut best = None;
    for (_, next) in successors(game) {
        if *budget == 0 {
            break;
        }
        *budget -= 1;
        let gain = score(&next.piles()) - base;
        if gain > 0 && best.is_none_or(|top| gain > top) {
            best = Some(gain);
        }
    }
    best
}

#[cfg(test)]
mod tests;
