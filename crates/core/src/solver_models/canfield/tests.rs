use super::*;
use crate::game::Game;
use crate::pile::{PileRef, PileSnapshot};
use crate::solver_models::board::Dest;
use crate::solver_models::tests::{advanced, pile, run_of, same_moves, walk_with};
use crate::test_support::normalized;
use std::collections::HashSet;

/// The default rules and every other combination of the two options.
pub(super) const RULES: [GameOptions; 4] = [
    rules(false, false),
    rules(false, true),
    rules(true, false),
    rules(true, true),
];

const fn rules(draw_one: bool, partial_move: bool) -> GameOptions {
    let mut options = GameOptions::DEFAULT;
    options.canfield_draw_one = draw_one;
    options.canfield_partial_move = partial_move;
    options
}

pub(super) fn read(game: &dyn Game, options: GameOptions) -> Position {
    Position::from_piles(&game.piles(), options).unwrap()
}

#[test]
fn direct_steps_are_the_engine_moves_under_every_option() {
    for options in RULES {
        walk_with(Variant::Canfield, options, |game, seed, history| {
            let position = read(game, options);
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let lens = position.columns.lens();
            let model = steps
                .iter()
                .map(|step| {
                    let mut moves = Vec::new();
                    position.clone().play(step, &mut moves);
                    assert_eq!(moves.len(), 1, "{step:?}");
                    normalized(moves[0], &lens, None)
                })
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .filter(|&mv| mv != Move::Stock)
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            let context = format!("{options:?} seed {seed} after {}", history.len());
            same_moves(model, engine, &context);
        });
    }
}

/// How each card that stock moves alone bring to the top of the waste can be played, as the engine
/// plays them: the length of the waste and the target.
fn engine_talon_plays(game: &dyn Game) -> HashSet<(usize, Move)> {
    let waste_len = |game: &dyn Game| crate::test_support::pile_len(&game.piles(), PileRef::Waste);
    let mut plays = HashSet::new();
    let mut lengths = HashSet::new();
    let mut game = game.fork();
    while lengths.insert(waste_len(game.as_ref())) {
        let lens: Vec<usize> = read(game.as_ref(), GameOptions::DEFAULT)
            .columns
            .lens()
            .to_vec();
        let from_waste = |mv: &Move| {
            matches!(
                mv,
                Move::Transfer {
                    from: PileRef::Waste,
                    ..
                }
            )
        };
        let length = waste_len(game.as_ref());
        let moves = game.legal_moves().into_iter().filter(from_waste);
        plays.extend(moves.map(|mv| (length, normalized(mv, &lens, None))));
        if game.apply(Move::Stock).is_err() {
            break;
        }
    }
    plays
}

#[test]
fn talon_steps_reach_every_card_that_the_passes_bring_up() {
    for options in RULES {
        walk_with(Variant::Canfield, options, |game, seed, history| {
            let position = read(game, options);
            let mut steps = StepBuf::new();
            position.ordered(&mut steps);
            let lens = position.columns.lens();
            let mut plays = HashSet::new();
            for step in steps.iter() {
                let Step::Talon { draws, .. } = step else {
                    continue;
                };
                let mut moves = Vec::new();
                position.clone().play(step, &mut moves);
                assert_eq!(moves.len(), usize::from(draws) + 1);
                let play = moves.pop().unwrap();
                let at = advanced(game, &moves);
                let length = crate::test_support::pile_len(&at.piles(), PileRef::Waste);
                plays.insert((length, normalized(play, &lens, None)));
            }
            assert_eq!(
                plays,
                engine_talon_plays(game),
                "{options:?} seed {seed} after {}",
                history.len()
            );
        });
    }
}

/// Every suit but spades is home from the base seven up; `rest` holds the other cards.
fn only_spades_out(rest: Vec<PileSnapshot>) -> Vec<PileSnapshot> {
    let mut piles: Vec<PileSnapshot> = (0..).zip(['C', 'D', 'H']).map(full_foundation).collect();
    piles.extend(rest);
    piles
}

fn full_foundation((at, suit): (u8, char)) -> PileSnapshot {
    let low = "A 2 3 4 5 6"
        .split(' ')
        .map(|rank| format!("{rank}{suit}"))
        .collect::<Vec<_>>()
        .join(" ");
    pile(
        PileRef::Foundation(at),
        "",
        &format!("{} {low}", run_of(suit, 7)),
    )
}

#[test]
fn foundations_go_round_the_corner_from_the_base_rank() {
    let piles = only_spades_out(vec![
        pile(PileRef::Foundation(3), "", "7S 8S 9S 10S JS QS"),
        pile(PileRef::Cell(0), "", "6S 5S 4S"),
        pile(PileRef::Tableau(0), "", "KS"),
        pile(PileRef::Tableau(1), "", "AS"),
        pile(PileRef::Tableau(2), "", "2S"),
        pile(PileRef::Tableau(3), "", "3S"),
    ]);
    for options in RULES {
        let mut position = Position::from_piles(&piles, options).unwrap();
        assert!(!position.is_won());
        let mut moves = Vec::new();
        position.settle(&mut moves);
        assert!(position.is_won(), "{options:?}: {moves:?}");
        assert_eq!(moves.len(), 7);
        assert_eq!(position.work_left(), 0);
    }
}

#[test]
fn an_emptied_column_takes_the_top_reserve_card_without_a_move() {
    let piles = only_spades_out(vec![
        pile(PileRef::Foundation(3), "", "7S 8S 9S 10S JS QS"),
        pile(PileRef::Cell(0), "", "3S 4S 6S"),
        pile(PileRef::Tableau(0), "", "KS"),
        pile(PileRef::Tableau(1), "", "5S"),
        pile(PileRef::Tableau(2), "", "2S"),
        pile(PileRef::Tableau(3), "", "AS"),
    ]);
    let mut position = Position::from_piles(&piles, GameOptions::DEFAULT).unwrap();
    let mut moves = Vec::new();
    position.play(Step::Up { from: 0 }, &mut moves);
    assert_eq!(moves.len(), 1);
    assert_eq!(position.reserve().len(), 2);
    assert_eq!(position.columns.len(0), 1);
    let taken = Position::from_piles(&piles, GameOptions::DEFAULT)
        .unwrap()
        .reserve_top();
    assert_eq!(position.columns.top(0), taken);
}

#[test]
fn a_draw_of_three_keeps_a_safe_waste_card_and_a_draw_of_one_plays_it() {
    let piles = only_spades_out(vec![
        pile(PileRef::Foundation(3), "", "7S 8S 9S 10S JS QS KS AS 2S"),
        pile(PileRef::Waste, "", "5S 3S"),
        pile(PileRef::Stock, "6S 4S", ""),
    ]);
    for options in RULES {
        let mut position = Position::from_piles(&piles, options).unwrap();
        let mut moves = Vec::new();
        position.settle(&mut moves);
        assert_eq!(moves.len(), usize::from(options.canfield_draw_one));
    }
}

/// How far a pass has gone is part of the position only while the next draws show other cards than
/// those of a new pass.
#[test]
fn the_key_forgets_the_pass_only_where_the_stock_alone_leads_back() {
    let dealt = crate::game::deal(Variant::Canfield, 0);
    let mut position = read(dealt.as_ref(), GameOptions::DEFAULT);
    let key = position.key();
    position.talon.draw_redeal(position.draw);
    assert_eq!(position.key(), key);
    position.talon.pop_waste();
    let short_waste = position.key();
    position.talon.draw_redeal(position.draw);
    assert_ne!(position.key(), short_waste);
}

#[test]
fn piles_that_are_no_canfield_game_are_not_read() {
    let game = crate::game::deal(Variant::Canfield, 0);
    let reads = |piles: &[PileSnapshot]| Position::from_piles(piles, GameOptions::DEFAULT);
    let piles = game.piles();
    assert!(reads(&piles).is_some());
    assert!(reads(&[]).is_none());
    let mut missing = piles.clone();
    missing[0].cards.pop();
    assert!(reads(&missing).is_none(), "a card is missing");
    let mut twice = missing;
    let copy = twice[0].cards[0];
    twice[0].cards.push(copy);
    assert!(reads(&twice).is_none(), "a card is there twice");
    let mut broken = piles;
    let moved = broken[0].cards.split_off(20);
    broken.last_mut().unwrap().cards.extend(moved);
    assert!(reads(&broken).is_none(), "a column is no built run");
}

#[test]
fn a_reserve_play_onto_a_column_names_the_engine_piles() {
    let piles = only_spades_out(vec![
        pile(PileRef::Foundation(3), "", "7S 8S 9S 10S JS QS KS AS"),
        pile(PileRef::Cell(0), "", "2S 3S 4S 5S 6S"),
    ]);
    let mut position = Position::from_piles(&piles, GameOptions::DEFAULT).unwrap();
    let mut moves = Vec::new();
    let to = Dest::Column(2);
    position.play(Step::Reserve { to }, &mut moves);
    let expected = Move::Transfer {
        from: PileRef::Cell(0),
        to: PileRef::Tableau(2),
        count: 1,
    };
    assert_eq!(moves, [expected]);
}
