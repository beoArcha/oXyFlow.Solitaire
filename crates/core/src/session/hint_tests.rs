use super::hint::HINT_BUDGET;
use super::vote::{VOTE_QUORUM, quorum_winner, tally_vote};
use super::*;
use crate::game::{
    DrawCount, FreeCellRules, HintKnowledge, MonteCarloRules, ScorpionRules, Variant, deal_with,
};
use crate::pile::{PileRef, PileSnapshot};
use crate::solver::{self, Verdict};

fn solver_first(
    variant: Variant,
    seed: u64,
    options: GameOptions,
    played: &[Move],
) -> Option<Move> {
    let Verdict::Winnable { moves } =
        solver::solve_from_with(variant, seed, options, played, HINT_BUDGET)
    else {
        return None;
    };
    moves.first().copied()
}

struct SwappedStockTop {
    inner: Box<dyn Game>,
    alt_top: crate::card::Card,
}

impl Game for SwappedStockTop {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        self.inner.apply(mv)
    }

    fn legal_moves(&self) -> Vec<Move> {
        self.inner.legal_moves()
    }

    fn hint_candidates(&self, knowledge: HintKnowledge) -> Vec<Move> {
        self.inner.hint_candidates(knowledge)
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(Self {
            inner: self.inner.fork(),
            alt_top: self.alt_top,
        })
    }

    fn is_won(&self) -> bool {
        self.inner.is_won()
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let mut piles = self.inner.piles();
        if let Some(waste) = piles.iter_mut().find(|p| p.pile == PileRef::Waste)
            && let Some(top) = waste.cards.last_mut()
        {
            top.card = self.alt_top;
        } else if let Some(stock) = piles.iter_mut().find(|p| p.pile == PileRef::Stock)
            && let (Some(first), Some(last)) =
                (stock.cards.first().copied(), stock.cards.last().copied())
            && !first.face_up
            && !last.face_up
        {
            let len = stock.cards.len();
            stock.cards.swap(0, len - 1);
        }
        piles
    }

    fn stock_status(&self) -> Option<crate::game::StockStatus> {
        self.inner.stock_status()
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.inner.forced_finish()
    }
}

fn swapped_stock_dealer(variant: Variant, seed: u64, options: GameOptions) -> Box<dyn Game> {
    let base = deal_with(variant, 3, options);
    if seed == 0 {
        return base;
    }
    let piles = base.piles();
    let alt_top = piles
        .iter()
        .find(|p| p.pile == PileRef::Stock)
        .and_then(|p| p.cards.first())
        .map(|tc| tc.card)
        .unwrap();
    Box::new(SwappedStockTop {
        inner: base,
        alt_top,
    })
}

#[test]
fn full_knowledge_takes_the_solvers_move_when_it_differs_from_the_rule_hint() {
    let variant = Variant::Klondike(DrawCount::One);
    let mut session = Session::new(variant, 3);
    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    let solver_move = solver_first(variant, 3, session.options(), &[]);
    assert!(solver_move.is_some());
    assert_ne!(session.rule_hint(), solver_move);
    assert_eq!(session.hint(), solver_move);
    assert!(session.legal_moves().contains(&solver_move.unwrap()));
}

#[test]
fn rules_knowledge_returns_the_rule_hint_even_where_the_solver_moves_differ() {
    let variant = Variant::FreeCell(FreeCellRules::Classic);
    let solver_move = solver_first(variant, 1, GameOptions::DEFAULT, &[]);
    assert!(solver_move.is_some());

    let mut rules = Session::new(variant, 1);
    rules.set_hint_knowledge(HintKnowledge::Rules).unwrap();
    assert_eq!(rules.hint_knowledge(), HintKnowledge::Rules);
    assert_ne!(rules.rule_hint(), solver_move);
    assert_eq!(rules.hint(), rules.rule_hint());
    assert_ne!(rules.hint(), solver_move);

    let player = Session::new(variant, 1);
    assert_eq!(player.hint(), solver_move);
    let mut full = Session::new(variant, 1);
    full.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert_eq!(full.hint(), solver_move);
}

#[test]
fn unwinnable_full_knowledge_deal_falls_back_to_the_rule_hint() {
    let variant = Variant::Scorpion(ScorpionRules::Classic);
    let mut session = Session::new(variant, 0);
    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert!(solver::has_model(variant));
    let rule = session.rule_hint();
    assert!(rule.is_some());
    assert_eq!(session.hint(), rule);
}

#[test]
fn a_repeating_solver_move_falls_back_to_the_rule_hint() {
    let variant = Variant::FreeCell(FreeCellRules::EightOff);
    let to_tableau = Move::Transfer {
        from: PileRef::Cell(0),
        to: PileRef::Tableau(6),
        count: 1,
    };
    let back_to_cell = Move::Transfer {
        from: PileRef::Tableau(6),
        to: PileRef::Cell(0),
        count: 1,
    };
    let mut session = Session::new(variant, 0);
    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    let deal_piles = session.game().piles();
    assert_eq!(session.apply(to_tableau), Ok(()));
    let played = session.played().to_vec();
    assert_eq!(
        solver_first(variant, 0, session.options(), &played),
        Some(back_to_cell)
    );
    let mut probe = session.game().fork();
    assert_eq!(probe.apply(back_to_cell), Ok(()));
    assert_eq!(probe.piles(), deal_piles);
    let rule = session.rule_hint();
    assert!(rule.is_some());
    assert_ne!(rule, Some(back_to_cell));
    assert_eq!(session.hint(), rule);
}

#[test]
fn player_knowledge_with_hidden_cards_samples_and_full_may_differ() {
    let variant = Variant::Klondike(DrawCount::One);
    let session = Session::new(variant, 3);
    assert_eq!(session.hint_knowledge(), HintKnowledge::DEFAULT);
    assert!(
        session
            .game()
            .piles()
            .iter()
            .any(|pile| pile.cards.iter().any(|card| !card.face_up))
    );
    let hint = session.hint();
    assert!(hint.is_some());
    assert!(session.legal_moves().contains(&hint.unwrap()));
}

#[test]
fn player_knowledge_does_not_leak_hidden_cards_or_undone_stock_draws() {
    let variant = Variant::Klondike(DrawCount::One);
    let mut first = Session::with_dealer(variant, 0, GameOptions::DEFAULT, swapped_stock_dealer);
    let mut second = Session::with_dealer(variant, 999, GameOptions::DEFAULT, swapped_stock_dealer);
    let initial_hint = first.hint();
    assert_eq!(initial_hint, second.hint());
    assert_eq!(
        first.current_stock_memory().unwrap().stock_slots().count(),
        0
    );
    assert_eq!(
        second.current_stock_memory().unwrap().stock_slots().count(),
        0
    );

    assert_eq!(first.apply(Move::Stock), Ok(()));
    assert_eq!(second.apply(Move::Stock), Ok(()));
    assert_ne!(
        first
            .game()
            .piles()
            .iter()
            .find(|p| p.pile == PileRef::Waste),
        second
            .game()
            .piles()
            .iter()
            .find(|p| p.pile == PileRef::Waste)
    );
    assert!(first.undo().unwrap());
    assert!(second.undo().unwrap());
    assert_eq!(
        first.current_stock_memory().unwrap().stock_slots().count(),
        0
    );
    assert_eq!(
        second.current_stock_memory().unwrap().stock_slots().count(),
        0
    );
    assert_eq!(first.hint(), initial_hint);
    assert_eq!(second.hint(), initial_hint);
}

/// Two deals with the same grid and another stock: the hint of the player's view is the same, and
/// where gaps close by themselves each hint moves on without a look at the cards that come.
#[test]
fn monte_carlo_hints_of_the_players_view_do_not_look_into_the_stock() {
    for rules in [MonteCarloRules::Classic, MonteCarloRules::Thirteens] {
        for monte_carlo_auto_close in [false, true] {
            let options = GameOptions {
                monte_carlo_auto_close,
                ..GameOptions::DEFAULT
            };
            let variant = Variant::MonteCarlo(rules);
            let [own, other] = [0, 999]
                .map(|seed| Session::with_dealer(variant, seed, options, swapped_stock_dealer));
            assert_ne!(own.game().piles(), other.game().piles());
            assert!(own.hint().is_some());
            assert_eq!(own.hint(), other.hint(), "{variant:?} {options:?}");
        }
    }
}

#[test]
fn full_knowledge_hints_of_the_monte_carlo_family_follow_the_solver() {
    for (variant, seed) in [
        (Variant::MonteCarlo(MonteCarloRules::Classic), 1),
        (Variant::MonteCarlo(MonteCarloRules::Thirteens), 18),
        (Variant::Nestor, 1),
    ] {
        let mut session = Session::new(variant, seed);
        session.set_hint_knowledge(HintKnowledge::Full).unwrap();
        while !session.game().is_won() {
            let mv = session.hint().unwrap();
            let solved = solver_first(variant, seed, session.options(), session.played());
            assert_eq!(Some(mv), solved, "{variant:?}");
            assert_eq!(session.apply(mv), Ok(()));
        }
    }
}

#[test]
fn player_knowledge_is_deterministic_for_the_same_visible_state() {
    let variant = Variant::Klondike(DrawCount::Three);
    let mut a = Session::new(variant, 7);
    let mut b = Session::new(variant, 7);
    assert_eq!(a.apply(Move::Stock), Ok(()));
    assert_eq!(b.apply(Move::Stock), Ok(()));
    assert_eq!(a.hint(), b.hint());
    let restored = Session::restore(a.record()).unwrap();
    assert_eq!(restored.hint(), a.hint());
}

#[test]
fn player_knowledge_variant_without_model_and_uncovered_option_fall_back_to_rules() {
    let scorpion = Variant::Scorpion(ScorpionRules::Classic);
    let mut s = Session::new(scorpion, 0);
    s.set_hint_knowledge(HintKnowledge::DEFAULT).unwrap();
    assert_eq!(s.hint(), s.rule_hint());

    let tripeaks = Variant::TriPeaks;
    let options = GameOptions {
        tripeaks_no_wrap: true,
        ..GameOptions::DEFAULT
    };
    let mut tp = Session::with_options(tripeaks, 0, options);
    tp.set_hint_knowledge(HintKnowledge::DEFAULT).unwrap();
    assert_eq!(tp.hint(), tp.rule_hint());
}

#[test]
fn vote_ties_below_quorum_and_empty_votes_return_none() {
    let mv_a = Move::Stock;
    let mv_b = Move::Transfer {
        from: PileRef::Waste,
        to: PileRef::Tableau(0),
        count: 1,
    };
    let mut votes = Vec::new();
    assert_eq!(quorum_winner(&votes, VOTE_QUORUM), None);

    tally_vote(&mut votes, mv_a);
    tally_vote(&mut votes, mv_a);
    assert_eq!(quorum_winner(&votes, VOTE_QUORUM), None);

    tally_vote(&mut votes, mv_a);
    assert_eq!(quorum_winner(&votes, VOTE_QUORUM), Some((mv_a, 3)));

    tally_vote(&mut votes, mv_b);
    tally_vote(&mut votes, mv_b);
    tally_vote(&mut votes, mv_b);
    assert_eq!(quorum_winner(&votes, VOTE_QUORUM), None);
}

#[test]
fn rule_hint_under_player_does_not_compute_or_store_a_solver_hint() {
    let variant = Variant::Klondike(DrawCount::One);
    let session = Session::new(variant, 3);
    assert_eq!(session.hint_knowledge(), HintKnowledge::DEFAULT);
    assert!(session.rule_hint().is_some());
    assert!(session.answers.hint.get().is_none());
    assert!(session.answers.rule_hint.get().is_some());
}

#[test]
fn stock_memory_in_klondike_survives_recycle_and_undo_through_session() {
    let variant = Variant::Klondike(DrawCount::One);
    let mut session = Session::new(variant, 0);
    for limit in [1_u8, 3, HintKnowledge::MAX_STOCK_MEMORY] {
        session
            .set_hint_knowledge(HintKnowledge::Player {
                stock_memory: limit,
            })
            .unwrap();
        assert_eq!(
            session
                .current_stock_memory()
                .unwrap()
                .stock_slots()
                .count(),
            0
        );
    }
    session
        .set_hint_knowledge(HintKnowledge::Player { stock_memory: 3 })
        .unwrap();
    let stock_len = session
        .game()
        .piles()
        .iter()
        .find(|p| p.pile == PileRef::Stock)
        .unwrap()
        .cards
        .len();
    for _ in 0..stock_len {
        assert_eq!(session.apply(Move::Stock), Ok(()));
    }
    assert_eq!(session.apply(Move::Stock), Ok(()));
    assert_eq!(
        session
            .current_stock_memory()
            .unwrap()
            .stock_slots()
            .count(),
        3
    );
    assert!(session.undo().unwrap());
    assert_eq!(
        session
            .current_stock_memory()
            .unwrap()
            .stock_slots()
            .count(),
        0
    );
    assert!(session.redo().unwrap());
    assert_eq!(
        session
            .current_stock_memory()
            .unwrap()
            .stock_slots()
            .count(),
        3
    );

    session
        .set_hint_knowledge(HintKnowledge::Player { stock_memory: 24 })
        .unwrap();
    assert_eq!(
        session
            .current_stock_memory()
            .unwrap()
            .stock_slots()
            .count(),
        stock_len
    );
    session
        .set_hint_knowledge(HintKnowledge::Player { stock_memory: 1 })
        .unwrap();
    assert_eq!(
        session
            .current_stock_memory()
            .unwrap()
            .stock_slots()
            .count(),
        1
    );
}

#[test]
fn player_knowledge_in_freecell_uses_the_solver_because_nothing_is_hidden() {
    let variant = Variant::FreeCell(FreeCellRules::Classic);
    let session = Session::new(variant, 1);
    assert_eq!(session.hint_knowledge(), HintKnowledge::DEFAULT);
    assert!(
        session
            .game()
            .piles()
            .iter()
            .all(|pile| pile.pile != PileRef::Stock && pile.cards.iter().all(|card| card.face_up))
    );
    let solver_move = solver_first(variant, 1, session.options(), &[]);
    assert!(solver_move.is_some());
    assert_ne!(session.rule_hint(), solver_move);
    assert_eq!(session.hint(), solver_move);
}

#[test]
fn rule_hint_does_not_compute_or_store_a_solver_hint() {
    let variant = Variant::Klondike(DrawCount::One);
    let mut session = Session::new(variant, 3);
    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert!(session.rule_hint().is_some());
    assert!(session.answers.hint.get().is_none());
    assert!(session.answers.rule_hint.get().is_some());
}

#[test]
fn uncovered_options_fall_back_to_the_rule_hint() {
    let variant = Variant::TriPeaks;
    let options = GameOptions {
        tripeaks_no_wrap: true,
        ..GameOptions::DEFAULT
    };
    let seed = (0..200u64)
        .find(|&s| {
            solver::solve_from_with(variant, s, options, &[], HINT_BUDGET) == Verdict::Unknown
        })
        .expect("a TriPeaks no-wrap deal exceeds HINT_BUDGET");
    let mut session = Session::with_options(variant, seed, options);
    session.set_hint_knowledge(HintKnowledge::Full).unwrap();
    assert_eq!(
        solver::solve_from_with(variant, seed, session.options(), &[], HINT_BUDGET),
        Verdict::Unknown
    );
    assert_eq!(session.hint(), session.rule_hint());
}

fn expected_answer(hint: Option<Move>) -> HintAnswer {
    match hint {
        Some(mv) => HintAnswer::Move(mv),
        None => HintAnswer::NoMove,
    }
}

#[test]
fn hint_answer_matches_hint_for_moves_and_nothing_and_never_reports_no_win_yet() {
    let klondike = Variant::Klondike(DrawCount::One);
    let mut full = Session::new(klondike, 3);
    full.set_hint_knowledge(HintKnowledge::Full).unwrap();
    let full_hint = full.hint();
    assert!(full_hint.is_some());
    assert_eq!(full.hint_answer(), expected_answer(full_hint));

    let player = Session::new(klondike, 3);
    let player_hint = player.hint();
    assert!(player_hint.is_some());
    assert_eq!(player.hint_answer(), expected_answer(player_hint));

    let mut rules = Session::new(Variant::FreeCell(FreeCellRules::Classic), 1);
    rules.set_hint_knowledge(HintKnowledge::Rules).unwrap();
    let rules_hint = rules.hint();
    assert!(rules_hint.is_some());
    assert_eq!(rules.hint_answer(), expected_answer(rules_hint));

    let mut exhausted = Session::new(klondike, 2);
    let draws = exhausted
        .game()
        .piles()
        .iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .map_or(0, |pile| pile.cards.len());
    for _ in 0..=draws {
        assert_eq!(exhausted.apply(Move::Stock), Ok(()));
    }
    assert_eq!(exhausted.hint(), None);
    assert_eq!(exhausted.hint_answer(), HintAnswer::NoMove);
    assert_ne!(exhausted.hint_answer(), HintAnswer::NoWinPossible);
}

#[test]
fn hints_starts_with_hint_has_no_duplicates_and_skips_repeating_moves() {
    let klondike = Variant::Klondike(DrawCount::One);
    for seed in 0..8 {
        let mut session = Session::new(klondike, seed);
        for _ in 0..10 {
            let list = session.hints();
            assert_eq!(list.first().copied(), session.hint());
            for (i, &mv) in list.iter().enumerate() {
                assert!(!list[..i].contains(&mv), "duplicate {mv:?}");
                assert!(session.legal_moves().contains(&mv), "illegal {mv:?}");
                let mut probe = session.game().fork();
                assert_eq!(probe.apply(mv), Ok(()));
                let key = super::position::position_key(&probe.piles());
                let seen = session
                    .positions
                    .get(..=session.cursor)
                    .unwrap_or_default()
                    .contains(&key);
                assert!(!seen, "repeating move {mv:?}");
            }
            let Some(&first) = list.first() else {
                break;
            };
            assert_eq!(session.apply(first), Ok(()));
        }
    }
}

#[test]
fn hints_is_empty_when_hint_is_none() {
    let klondike = Variant::Klondike(DrawCount::One);
    let mut exhausted = Session::new(klondike, 2);
    let draws = exhausted
        .game()
        .piles()
        .iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .map_or(0, |pile| pile.cards.len());
    for _ in 0..=draws {
        assert_eq!(exhausted.apply(Move::Stock), Ok(()));
    }
    assert_eq!(exhausted.hint(), None);
    assert!(exhausted.hints().is_empty());
}

#[test]
fn hints_starting_with_keeps_first_without_duplicates_or_repeating_moves() {
    let klondike = Variant::Klondike(DrawCount::One);
    let session = Session::new(klondike, 5);
    let first = session.hint().unwrap();
    let list = session.hints_starting_with(first);
    assert_eq!(list.first().copied(), Some(first));
    for (i, &mv) in list.iter().enumerate() {
        assert!(!list[..i].contains(&mv), "duplicate {mv:?}");
    }
    let alt = Move::Stock;
    let alt_list = session.hints_starting_with(alt);
    assert_eq!(alt_list.first().copied(), Some(alt));
    assert_eq!(alt_list.iter().filter(|&&mv| mv == alt).count(), 1);
    assert!(alt_list.contains(&first));
}
