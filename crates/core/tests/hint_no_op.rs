//! No hint may change nothing (P8-29): every candidate of the rule hint, applied to a fork of
//! the game, must lead to a table that differs from the current one even when the order of the
//! tableau columns is ignored.

use oxysol_core::{HintKnowledge, Move, PileRef, PileSnapshot, Session, Variant};

const SEED_FIRST: u64 = 0;
const SEED_LAST: u64 = 19;
const STEP_CAP: usize = 2_000;

type CardKey = Vec<(u16, bool)>;
type TableKey = (Vec<CardKey>, Vec<(PileRef, CardKey)>);

fn card_key(pile: &PileSnapshot) -> CardKey {
    pile.cards
        .iter()
        .map(|table_card| (table_card.card.id.0, table_card.face_up))
        .collect()
}

fn table_key(piles: &[PileSnapshot]) -> TableKey {
    let mut columns: Vec<CardKey> = piles
        .iter()
        .filter(|pile| pile.pile.is_tableau())
        .map(card_key)
        .collect();
    columns.sort();
    let others: Vec<(PileRef, CardKey)> = piles
        .iter()
        .filter(|pile| !pile.pile.is_tableau())
        .map(|pile| (pile.pile, card_key(pile)))
        .collect();
    (columns, others)
}

fn leads_to_same_table(session: &Session, mv: Move, current: &TableKey) -> bool {
    let mut next = session.game().fork();
    next.apply(mv)
        .is_ok_and(|()| &table_key(&next.piles()) == current)
}

fn assert_no_no_op_candidate(
    session: &Session,
    variant: Variant,
    seed: u64,
    step: usize,
    knowledge: HintKnowledge,
) {
    let current = table_key(&session.game().piles());
    for mv in session.game().hint_candidates(knowledge) {
        assert!(
            !leads_to_same_table(session, mv, &current),
            "{variant:?} seed {seed} step {step}: hint candidate {mv:?} changes nothing"
        );
    }
}

fn play_seed(variant: Variant, seed: u64) {
    let mut session = Session::new(variant, seed);
    for step in 0..STEP_CAP {
        if session.game().is_won() {
            break;
        }
        assert_no_no_op_candidate(&session, variant, seed, step, session.hint_knowledge());
        let Some(mv) = session.rule_hint() else {
            break;
        };
        assert_eq!(
            session.apply(mv),
            Ok(()),
            "{variant:?} seed {seed} step {step}: {mv:?}"
        );
    }
}

#[test]
fn no_rule_hint_candidate_changes_nothing() {
    for variant in Variant::ALL {
        for seed in SEED_FIRST..=SEED_LAST {
            play_seed(variant, seed);
        }
    }
}
