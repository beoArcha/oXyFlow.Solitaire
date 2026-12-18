use super::hint::HINT_BUDGET;
use super::*;
use crate::game::{DrawCount, FreeCellRules, HintKnowledge, ScorpionRules, Variant};
use crate::pile::PileRef;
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

#[test]
fn full_knowledge_takes_the_solvers_move_when_it_differs_from_the_rule_hint() {
    let variant = Variant::Klondike(DrawCount::One);
    let mut session = Session::new(variant, 3);
    session.set_hint_knowledge(HintKnowledge::Full);
    let solver_move = solver_first(variant, 3, session.options(), &[]);
    assert!(solver_move.is_some());
    assert_ne!(session.rule_hint(), solver_move);
    assert_eq!(session.hint(), solver_move);
    assert!(session.legal_moves().contains(&solver_move.unwrap()));
}

#[test]
fn a_variant_without_a_model_falls_back_to_the_rule_hint() {
    let variant = Variant::Scorpion(ScorpionRules::Classic);
    let mut session = Session::new(variant, 0);
    session.set_hint_knowledge(HintKnowledge::Full);
    assert!(!solver::has_model(variant));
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
    session.set_hint_knowledge(HintKnowledge::Full);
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
fn player_knowledge_with_hidden_cards_keeps_the_rule_hint() {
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
    let rule = session.rule_hint();
    let solver_move = solver_first(variant, 3, session.options(), &[]);
    assert_ne!(rule, solver_move);
    assert_eq!(session.hint(), rule);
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
    session.set_hint_knowledge(HintKnowledge::Full);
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
    let mut session = Session::with_options(variant, 0, options);
    session.set_hint_knowledge(HintKnowledge::Full);
    assert_eq!(
        solver::solve_from_with(variant, 0, session.options(), &[], HINT_BUDGET),
        Verdict::Unknown
    );
    assert_eq!(session.hint(), session.rule_hint());
}
