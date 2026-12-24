//! Every pinned deal still leads where [`support::deals`](crate::support::deals) says, so a journey
//! that fails has found something in the interface and not a changed deal.

use oxysol_core::{HintAnswer, SolveBudget, Verdict, solve_from_with};

use crate::support::deals::{Deal, Ending, all};

/// Asserts that `ending` is the one ending that holds for the game after the line of `deal`.
fn assert_ending(deal: &Deal) {
    let name = deal.name;
    let session = deal.play_under(deal.options);
    let legal = session.legal_moves().len();
    assert_eq!(
        session.game().is_won(),
        deal.ending == Ending::Won,
        "{name}: won"
    );
    match deal.ending {
        Ending::Won => {}
        Ending::Open => assert!(legal > 0, "{name} has no legal move"),
        Ending::CertainWin => assert!(session.forced_finish().is_some(), "{name} is not certain"),
        Ending::NoMoves => assert_eq!(legal, 0, "{name} has legal moves"),
        Ending::NoWin => {
            assert!(legal > 0, "{name} has no legal move");
            assert_eq!(session.hint_answer(), HintAnswer::NoWinPossible, "{name}");
            let budget = SolveBudget::default_for_with(deal.variant, deal.options);
            let verdict = solve_from_with(
                deal.variant,
                deal.seed,
                deal.options,
                session.played(),
                budget,
            );
            assert_eq!(verdict, Verdict::Unwinnable, "{name}");
        }
    }
}

#[test]
fn every_pinned_deal_ends_as_described() {
    for deal in all() {
        assert_ending(deal);
    }
}

#[test]
fn every_pinned_deal_takes_and_refuses_the_moves_it_names() {
    for deal in all() {
        let session = deal.play_under(deal.options);
        for code in deal.accepts {
            let answer = session.probe(deal.read(code));
            assert_eq!(answer, Ok(()), "{}: {code}", deal.name);
        }
        for (code, reason) in deal.refuses {
            let answer = session.probe(deal.read(code));
            assert_eq!(answer.as_ref(), Err(reason), "{}: {code}", deal.name);
        }
    }
}

#[test]
fn a_rule_option_alone_decides_the_moves_of_its_pinned_deals() {
    for deal in all() {
        let Some((options, reason)) = &deal.other_rules else {
            continue;
        };
        assert!(!deal.accepts.is_empty(), "{} names no move", deal.name);
        let session = deal.play_under(*options);
        for code in deal.accepts {
            let answer = session.probe(deal.read(code));
            assert_eq!(answer.as_ref(), Err(reason), "{}: {code}", deal.name);
        }
    }
}
