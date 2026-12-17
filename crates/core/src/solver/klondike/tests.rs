use super::position::{DECK, SUITS};
use super::*;
use crate::game::{DrawCount, Variant};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::SolveBudget;
use crate::solver::face::{rank, suit};
use crate::solver::search::Outcome;
use crate::solver::tests::{NO_HOOKS, pile, run_of, same_moves, walk};
use crate::test_support::normalized;

#[test]
fn direct_steps_are_the_engine_moves() {
    for draw in [DrawCount::One, DrawCount::Three] {
        walk(Variant::Klondike(draw), |game, seed, history| {
            let position = Position::from_piles(draw, &game.piles()).unwrap();
            let mut steps = StepBuf::new();
            position.direct(&mut steps);
            let lens = position.columns.lens();
            let model = steps
                .iter()
                .filter_map(|step| position.engine_move(step))
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            let engine = game
                .legal_moves()
                .into_iter()
                .filter(|&mv| mv != Move::Stock)
                .map(|mv| normalized(mv, &lens, None))
                .collect();
            same_moves(
                model,
                engine,
                &format!("{draw:?} seed {seed} after {}", history.len()),
            );
        });
    }
}

fn blocked_spades() -> Vec<PileSnapshot> {
    let mut piles = vec![
        pile(PileRef::Foundation(0), "", &run_of('C', 1)),
        pile(PileRef::Foundation(1), "", &run_of('D', 1)),
        pile(PileRef::Foundation(2), "", &run_of('H', 1)),
        pile(PileRef::Tableau(0), "AS", "2S"),
        pile(PileRef::Stock, "3S 4S 5S 6S 7S", ""),
    ];
    for (column, card) in ["KS", "QS", "JS", "10S", "9S", "8S"].iter().enumerate() {
        piles.push(pile(
            PileRef::Tableau(u8::try_from(column + 1).unwrap()),
            "",
            card,
        ));
    }
    piles
}

#[test]
fn a_position_with_no_move_that_helps_is_exhausted() {
    for draw in [DrawCount::One, DrawCount::Three] {
        let position = Position::from_piles(draw, &blocked_spades()).unwrap();
        let searched = search(&position, 1_000, NO_HOOKS);
        assert!(
            matches!(searched.outcome, Outcome::Exhausted(_)),
            "{draw:?}"
        );
    }
}

#[test]
fn a_free_column_turns_the_blocked_position_into_a_win() {
    let mut piles = blocked_spades();
    piles.retain(|snapshot| snapshot.pile != PileRef::Tableau(6));
    piles.push(pile(PileRef::Stock, "3S 4S 5S 6S 7S 8S", ""));
    piles.retain(|snapshot| snapshot.pile != PileRef::Stock || snapshot.cards.len() == 6);
    let position = Position::from_piles(DrawCount::One, &piles).unwrap();
    let budget = SolveBudget::default_for(Variant::Klondike(DrawCount::One)).nodes;
    let searched = search(&position, budget, NO_HOOKS);
    assert!(matches!(searched.outcome, Outcome::Won(_)));
}

#[test]
fn aces_and_twos_are_safe_and_a_lone_high_card_is_not() {
    let piles = vec![
        pile(PileRef::Tableau(0), "", "AS"),
        pile(PileRef::Tableau(1), "", "AD"),
    ];
    let mut position = Position::from_piles(DrawCount::One, &piles).unwrap();
    let mut moves = Vec::new();
    position.settle(&mut moves);
    assert_eq!(moves.len(), 2);
    assert_eq!(position.foundations.heights().iter().sum::<u8>(), 2);

    let both = vec![
        pile(PileRef::Foundation(0), "", "AD 2D"),
        pile(PileRef::Foundation(1), "", "AH 2H"),
        pile(PileRef::Tableau(0), "", "3S"),
    ];
    let position = Position::from_piles(DrawCount::One, &both).unwrap();
    assert!(is_safe(&position.foundations, position.columns.cards(0)[0]));
    let one = vec![
        pile(PileRef::Foundation(0), "", "AD 2D"),
        pile(PileRef::Tableau(0), "", "3S"),
    ];
    let position = Position::from_piles(DrawCount::One, &one).unwrap();
    assert!(!is_safe(
        &position.foundations,
        position.columns.cards(0)[0]
    ));
}

#[test]
fn column_order_does_not_change_the_key() {
    let a = vec![
        pile(PileRef::Tableau(0), "9C", "KS QH"),
        pile(PileRef::Tableau(1), "", "5D"),
    ];
    let b = vec![
        pile(PileRef::Tableau(3), "9C", "KS QH"),
        pile(PileRef::Tableau(6), "", "5D"),
    ];
    let key = |piles: &[PileSnapshot]| Position::from_piles(DrawCount::One, piles).unwrap().key();
    assert_eq!(key(&a), key(&b));
    let c = vec![
        pile(PileRef::Tableau(0), "9C", "KS QH"),
        pile(PileRef::Tableau(1), "", "5C"),
    ];
    assert_ne!(key(&a), key(&c));
}

#[test]
fn drawing_matches_the_engine_order() {
    let piles = vec![pile(PileRef::Stock, "AC 2C 3C 4C 5C", "")];
    let mut position = Position::from_piles(DrawCount::Three, &piles).unwrap();
    position.talon.draw_redeal(3);
    assert_eq!(position.talon.waste_top(), Some(2));
    position.talon.draw_redeal(3);
    assert_eq!(position.talon.waste_top(), Some(0));
    position.talon.draw_redeal(3);
    assert!(position.talon.waste_top().is_none());
}

#[test]
fn a_card_is_safe_exactly_when_the_other_foundations_are_high_enough() {
    let mut position = Position::from_piles(DrawCount::One, &[]).unwrap();
    for card in 0..DECK {
        let needed = rank(card);
        if needed <= 1 {
            for s in 0..SUITS {
                position.foundations.set_height(s, 0);
            }
            assert!(is_safe(&position.foundations, card), "{card}");
            continue;
        }
        let own = usize::from(suit(card));
        let partner = [3, 2, 1, 0][own];
        let least: [u8; SUITS] = std::array::from_fn(|s| match s {
            s if s == own => 0,
            s if s == partner => needed - 2,
            _ => needed,
        });
        for (s, &h) in least.iter().enumerate() {
            position.foundations.set_height(s, h);
        }
        assert!(is_safe(&position.foundations, card), "{card} {least:?}");
        for s in (0..SUITS).filter(|&s| least[s] > 0) {
            for (i, &h) in least.iter().enumerate() {
                position.foundations.set_height(i, h);
            }
            position.foundations.set_height(s, least[s] - 1);
            assert!(
                !is_safe(&position.foundations, card),
                "{card} {:?}",
                position.foundations.heights()
            );
        }
    }
}

#[test]
fn a_draw_one_key_takes_the_talon_as_a_set_and_a_draw_three_key_as_an_order() {
    let key = |draw, stock: &str, waste: &str| {
        let piles = [
            pile(PileRef::Stock, stock, ""),
            pile(PileRef::Waste, "", waste),
            pile(PileRef::Tableau(0), "", "KS"),
        ];
        Position::from_piles(draw, &piles).unwrap().key()
    };
    let (one, three) = (DrawCount::One, DrawCount::Three);
    assert_eq!(key(one, "5C 4C", "3C"), key(one, "5C", "3C 4C"));
    assert_ne!(key(three, "5C 4C", "3C"), key(three, "5C", "3C 4C"));
    for draw in [one, three] {
        assert_ne!(key(draw, "5C 4C", "3C"), key(draw, "5C 4C", ""), "{draw:?}");
        assert_ne!(
            key(draw, "5C 4C", "3C"),
            key(draw, "5C 4C", "3D"),
            "{draw:?}"
        );
    }
}

#[test]
fn draw_three_talon_plays_offer_no_step_twice() {
    let talon_cards = ["QC", "10D", "8C", "6D", "4C", "2D", "QS", "10H", "8S", "KS"];
    for (waste_len, expected_steps) in [(3_usize, 4), (1, 7), (2, 7)] {
        let waste = talon_cards[..waste_len].join(" ");
        let stock: Vec<&str> = talon_cards[waste_len..].iter().copied().rev().collect();
        let piles = [
            pile(PileRef::Stock, &stock.join(" "), ""),
            pile(PileRef::Waste, "", &waste),
            pile(PileRef::Tableau(0), "", "KD"),
            pile(PileRef::Tableau(1), "", "JC"),
            pile(PileRef::Tableau(2), "", "9D"),
            pile(PileRef::Tableau(3), "", "7C"),
            pile(PileRef::Tableau(4), "", "5D"),
            pile(PileRef::Tableau(5), "", "3C"),
        ];
        let position = Position::from_piles(DrawCount::Three, &piles).unwrap();
        let mut steps = StepBuf::new();
        position.ordered(&mut steps);
        let mut seen = std::collections::HashSet::new();
        let mut talon_steps = 0;
        for step in steps.iter() {
            if let Step::Talon { draws, to } = step {
                talon_steps += 1;
                let mut copy = position.talon.clone();
                for _ in 0..draws {
                    copy.draw_redeal(position.draw);
                }
                let played = copy.waste_top().unwrap();
                let dest = match to {
                    Dest::Foundation => None,
                    Dest::Column(c) => Some(c),
                };
                assert!(
                    seen.insert((played, dest)),
                    "duplicate talon step {step:?} for waste_len={waste_len}"
                );
            }
        }
        assert_eq!(talon_steps, expected_steps, "waste_len={waste_len}");
    }
}

#[test]
fn depth_first_pass_shares_budget_with_best_first() {
    use crate::game::deal;
    use crate::solver::search::run_probe_then_best_first;

    let piles = deal(Variant::Klondike(DrawCount::One), 1).piles();
    let position = Position::from_piles(DrawCount::One, &piles).unwrap();
    let dfs_cap = 5_u64;

    let capped = run_probe_then_best_first(&position, dfs_cap, HashSetVisited, dfs_cap, NO_HOOKS);
    assert!(matches!(capped.outcome, Outcome::OutOfBudget));
    assert_eq!(capped.nodes, dfs_cap);

    let won = run_probe_then_best_first(&position, dfs_cap, HashSetVisited, 20_000, NO_HOOKS);
    let Outcome::Won(moves) = won.outcome else {
        panic!("seed 1 should win after the depth-first pass");
    };
    assert!(won.nodes > dfs_cap);

    let short =
        run_probe_then_best_first(&position, dfs_cap, HashSetVisited, won.nodes - 1, NO_HOOKS);
    assert!(matches!(short.outcome, Outcome::OutOfBudget));
    assert_eq!(short.nodes, won.nodes - 1);

    let mut game = deal(Variant::Klondike(DrawCount::One), 1);
    assert!(moves.iter().all(|&mv| game.apply(mv).is_ok()) && game.is_won());
}
