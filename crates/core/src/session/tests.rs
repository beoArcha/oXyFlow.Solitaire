use super::*;
use crate::card::{Card, CardId, Rank, Suit};
use crate::game::{DrawCount, StockStatus};
use crate::pile::{PileRef, PileSnapshot, TableCard};
use std::sync::atomic::{AtomicBool, Ordering};

const LIMIT: u16 = 6;
const VARIANT: Variant = Variant::Klondike(DrawCount::One);

#[derive(Clone)]
struct Counter {
    count: u16,
}

impl Game for Counter {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if mv != Move::Stock || self.count >= LIMIT {
            return Err(MoveError::Unsupported);
        }
        self.count += 1;
        Ok(())
    }

    fn legal_moves(&self) -> Vec<Move> {
        if self.count < LIMIT {
            vec![Move::Stock]
        } else {
            Vec::new()
        }
    }

    fn hint_candidates(&self, _: HintKnowledge) -> Vec<Move> {
        self.legal_moves()
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        let left = usize::from(LIMIT.saturating_sub(self.count));
        (left > 0).then(|| vec![Move::Stock; left])
    }

    fn is_won(&self) -> bool {
        self.count == LIMIT
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let cards = (0..self.count)
            .map(|id| TableCard {
                card: Card {
                    id: CardId(id),
                    suit: Suit::Spades,
                    rank: Rank::Ace,
                },
                face_up: true,
            })
            .collect();
        vec![PileSnapshot {
            pile: PileRef::Waste,
            cards,
        }]
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }
}

fn counter_deal(_: Variant, seed: u64, _: GameOptions) -> Box<dyn Game> {
    Box::new(Counter {
        count: u16::try_from(seed % 3).unwrap_or(0),
    })
}

static REFUSE_HISTORY: AtomicBool = AtomicBool::new(false);
static REFUSE_REBUILD: AtomicBool = AtomicBool::new(false);

struct SwitchGame {
    inner: Box<dyn Game>,
    refuse: &'static AtomicBool,
}

impl Game for SwitchGame {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        if self.refuse.load(Ordering::SeqCst) {
            return Err(MoveError::Unsupported);
        }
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
            refuse: self.refuse,
        })
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        self.inner.forced_finish()
    }

    fn is_won(&self) -> bool {
        self.inner.is_won()
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        self.inner.piles()
    }

    fn stock_status(&self) -> Option<StockStatus> {
        self.inner.stock_status()
    }
}

fn switching_deal(variant: Variant, seed: u64, options: GameOptions) -> Box<dyn Game> {
    Box::new(SwitchGame {
        inner: counter_deal(variant, seed, options),
        refuse: &REFUSE_HISTORY,
    })
}

fn rebuilding_deal(variant: Variant, seed: u64, options: GameOptions) -> Box<dyn Game> {
    Box::new(SwitchGame {
        inner: counter_deal(variant, seed, options),
        refuse: &REFUSE_REBUILD,
    })
}

fn refused() -> Result<bool, RestoreError> {
    Err(RestoreError::MoveRejected {
        index: 0,
        source: MoveError::Unsupported,
    })
}

#[test]
fn a_refused_replay_is_an_error_from_undo_and_redo_and_changes_nothing() {
    let mut session = Session::with_dealer(VARIANT, 0, GameOptions::DEFAULT, switching_deal);
    play(&mut session, 2);
    let record = session.record();
    let piles = session.game().piles();
    REFUSE_HISTORY.store(true, Ordering::SeqCst);
    assert_eq!(session.undo(), refused());
    assert_eq!(session.record(), record);
    assert_eq!(session.game().piles(), piles);
    assert_eq!(session.moves_made(), 2);

    REFUSE_HISTORY.store(false, Ordering::SeqCst);
    assert_eq!(session.undo(), Ok(true));
    assert_eq!(session.undo(), Ok(true));
    let record = session.record();
    let piles = session.game().piles();
    REFUSE_HISTORY.store(true, Ordering::SeqCst);
    assert_eq!(session.redo(), refused());
    REFUSE_HISTORY.store(false, Ordering::SeqCst);
    assert_eq!(session.record(), record);
    assert_eq!(session.game().piles(), piles);
    assert_eq!(session.moves_made(), 0);
}

#[test]
fn a_refused_stock_memory_rebuild_is_an_error_and_changes_nothing() {
    let mut session = Session::with_dealer(VARIANT, 0, GameOptions::DEFAULT, rebuilding_deal);
    play(&mut session, 1);
    let record = session.record();
    let knowledge = HintKnowledge::Player { stock_memory: 24 };
    REFUSE_REBUILD.store(true, Ordering::SeqCst);
    assert_eq!(
        session.set_hint_knowledge(knowledge),
        Err(RestoreError::MoveRejected {
            index: 0,
            source: MoveError::Unsupported,
        })
    );
    REFUSE_REBUILD.store(false, Ordering::SeqCst);
    assert_eq!(session.hint_knowledge(), HintKnowledge::DEFAULT);
    assert_eq!(session.record(), record);
}

const WALK_B: Move = Move::Transfer {
    from: PileRef::Waste,
    to: PileRef::Tableau(0),
    count: 1,
};
const WALK_C: Move = Move::Remove {
    first: PileRef::Waste,
    second: None,
};
const WALK_D: Move = Move::Transfer {
    from: PileRef::Waste,
    to: PileRef::Tableau(1),
    count: 1,
};
const WALK_F: Move = Move::Transfer {
    from: PileRef::Waste,
    to: PileRef::Tableau(2),
    count: 1,
};
const WALK_G: Move = Move::Transfer {
    from: PileRef::Waste,
    to: PileRef::Tableau(3),
    count: 1,
};

/// A fake game of four states, `WALK[state]` listing its candidates and the state each one leads
/// to: 1 comes back from 0, and 3 from 0 and 1.
const WALK: [&[(Move, u8)]; 4] = [
    &[(Move::Stock, 1), (WALK_B, 3)],
    &[(WALK_C, 0), (WALK_D, 3)],
    &[],
    &[(WALK_F, 1), (WALK_G, 0)],
];

/// A fake game whose positions repeat in a small cycle, so a hint can lead back.
#[derive(Clone)]
struct Walker {
    at: u8,
}

impl Walker {
    fn steps(&self) -> &'static [(Move, u8)] {
        WALK.get(usize::from(self.at)).copied().unwrap_or_default()
    }
}

impl Game for Walker {
    fn apply(&mut self, mv: Move) -> Result<(), MoveError> {
        let next = self
            .steps()
            .iter()
            .find(|(step, _)| *step == mv)
            .map(|(_, next)| *next);
        match next {
            Some(next) => {
                self.at = next;
                Ok(())
            }
            None => Err(MoveError::Unsupported),
        }
    }

    fn legal_moves(&self) -> Vec<Move> {
        self.steps().iter().map(|&(mv, _)| mv).collect()
    }

    fn hint_candidates(&self, _: HintKnowledge) -> Vec<Move> {
        self.legal_moves()
    }

    fn fork(&self) -> Box<dyn Game> {
        Box::new(self.clone())
    }

    fn is_won(&self) -> bool {
        false
    }

    fn piles(&self) -> Vec<PileSnapshot> {
        let cards = (0..u16::from(self.at))
            .map(|id| TableCard {
                card: Card {
                    id: CardId(id),
                    suit: Suit::Hearts,
                    rank: Rank::Two,
                },
                face_up: true,
            })
            .collect();
        vec![PileSnapshot {
            pile: PileRef::Tableau(0),
            cards,
        }]
    }

    fn stock_status(&self) -> Option<StockStatus> {
        None
    }

    fn forced_finish(&self) -> Option<Vec<Move>> {
        None
    }
}

fn walker_deal(_: Variant, _: u64, _: GameOptions) -> Box<dyn Game> {
    Box::new(Walker { at: 0 })
}

fn walker() -> Session {
    Session::with_dealer(VARIANT, 0, GameOptions::DEFAULT, walker_deal)
}

fn walk(session: &mut Session, moves: &[Move]) {
    for &mv in moves {
        assert_eq!(session.apply(mv), Ok(()), "{mv:?}");
    }
}

#[test]
fn the_hint_skips_a_candidate_that_returns_to_an_earlier_position() {
    let mut session = walker();
    assert_eq!(session.hint(), Some(Move::Stock));
    walk(&mut session, &[Move::Stock]);
    assert_eq!(
        session.hint(),
        Some(WALK_D),
        "WALK_C leads back to the deal"
    );
}

#[test]
fn the_hint_is_none_when_every_candidate_repeats() {
    let mut session = walker();
    walk(&mut session, &[Move::Stock, WALK_D]);
    assert_eq!(session.hint(), None);
}

#[test]
fn an_undone_position_may_be_offered_again() {
    let mut session = walker();
    walk(&mut session, &[Move::Stock, WALK_D]);
    assert_eq!(session.hint(), None);
    assert!(session.undo().unwrap());
    assert_eq!(session.hint(), Some(WALK_D));
    assert!(session.undo().unwrap());
    assert_eq!(session.hint(), Some(Move::Stock));
}

#[test]
fn a_dropped_redo_tail_may_be_offered_again() {
    let mut session = walker();
    walk(&mut session, &[Move::Stock, WALK_D]);
    assert!(session.undo().unwrap());
    walk(&mut session, &[WALK_C]);
    assert_eq!(
        session.hint(),
        Some(WALK_B),
        "the dropped state 3 is new again"
    );
}

#[test]
fn a_restored_session_gives_the_same_hint_and_the_hint_changes_nothing() {
    let mut session = walker();
    walk(&mut session, &[Move::Stock, WALK_D]);
    assert!(session.undo().unwrap());
    let record = session.record();
    let piles = session.game().piles();
    let hint = session.hint();
    assert_eq!(session.record(), record);
    assert_eq!(session.game().piles(), piles);
    assert_eq!(session.hint(), hint);
    let restored = Session::restore_with(record, walker_deal);
    let Ok(restored) = restored else {
        panic!("a walker record must restore");
    };
    assert_eq!(restored.hint(), hint);
}

#[test]
fn a_full_stock_round_does_not_lead_to_another_round() {
    let mut session = Session::new(VARIANT, 2);
    let draws = session
        .game()
        .piles()
        .iter()
        .find(|pile| pile.pile == PileRef::Stock)
        .map_or(0, |pile| pile.cards.len());
    for _ in 0..draws {
        assert_eq!(session.apply(Move::Stock), Ok(()));
    }
    assert_ne!(session.hint(), Some(Move::Stock), "a play is better");
    assert_eq!(session.apply(Move::Stock), Ok(()), "the recycle");
    assert_eq!(
        session.game().hint_candidates(HintKnowledge::DEFAULT),
        vec![Move::Stock]
    );
    assert_eq!(
        session.hint(),
        None,
        "another round would return to the deal"
    );
}

fn session(seed: u64) -> Session {
    Session::with_dealer(VARIANT, seed, GameOptions::DEFAULT, counter_deal)
}

fn count(session: &Session) -> usize {
    session.game().piles()[0].cards.len()
}

fn record(moves: usize, cursor: usize) -> SessionRecord {
    SessionRecord {
        variant: VARIANT,
        seed: 0,
        options: GameOptions::DEFAULT,
        moves: vec![Move::Stock; moves],
        cursor,
    }
}

fn play(session: &mut Session, moves: usize) {
    for _ in 0..moves {
        assert_eq!(session.apply(Move::Stock), Ok(()));
    }
}

#[test]
fn new_session_is_the_deal_with_empty_history() {
    let session = session(4);
    assert_eq!(count(&session), 1);
    assert_eq!(session.variant(), VARIANT);
    assert_eq!(session.seed(), 4);
    let record = session.record();
    assert!(record.moves.is_empty());
    assert_eq!(record.cursor, 0);
}

#[test]
fn undo_and_redo_walk_the_history() {
    let mut session = session(0);
    play(&mut session, 3);
    assert_eq!(count(&session), 3);
    assert!(session.undo().unwrap());
    assert!(session.undo().unwrap());
    assert_eq!(count(&session), 1);
    assert!(session.redo().unwrap());
    assert_eq!(count(&session), 2);
    assert_eq!(session.record().cursor, 2);
    assert_eq!(session.record().moves.len(), 3);
}

#[test]
fn undo_at_start_and_redo_at_end_do_nothing() {
    let mut session = session(0);
    assert!(!session.undo().unwrap());
    assert!(!session.redo().unwrap());
    play(&mut session, 1);
    assert!(!session.redo().unwrap());
    assert!(session.undo().unwrap());
    assert!(!session.undo().unwrap());
    assert_eq!(count(&session), 0);
}

#[test]
fn can_undo_and_can_redo_follow_the_cursor() {
    let mut session = session(0);
    assert!(!session.can_undo());
    assert!(!session.can_redo());
    play(&mut session, 2);
    assert!(session.can_undo());
    assert!(!session.can_redo());
    assert!(session.undo().unwrap());
    assert!(session.can_undo());
    assert!(session.can_redo());
    assert!(session.undo().unwrap());
    assert!(!session.can_undo());
    assert!(session.can_redo());
    assert!(session.redo().unwrap());
    assert!(session.redo().unwrap());
    assert!(!session.can_redo());
    session.restart();
    assert!(!session.can_undo());
    assert!(!session.can_redo());
}

#[test]
fn moves_made_counts_applied_moves_and_follows_undo_and_redo() {
    let mut session = session(0);
    assert_eq!(session.moves_made(), 0);
    play(&mut session, 3);
    assert_eq!(session.moves_made(), 3);
    assert!(session.undo().unwrap());
    assert_eq!(session.moves_made(), 2);
    assert!(session.redo().unwrap());
    assert_eq!(session.moves_made(), 3);
    session.restart();
    assert_eq!(session.moves_made(), 0);
}

#[test]
fn a_restored_session_reports_its_history() {
    let restored = Session::restore_with(record(3, 1), counter_deal);
    assert!(
        restored
            .as_ref()
            .is_ok_and(|s| s.can_undo() && s.can_redo())
    );
    let at_end = Session::restore_with(record(3, 3), counter_deal);
    assert!(at_end.as_ref().is_ok_and(|s| s.can_undo() && !s.can_redo()));
}

#[test]
fn a_new_move_truncates_the_redo_tail() {
    let mut session = session(0);
    play(&mut session, 3);
    assert!(session.undo().unwrap());
    assert!(session.undo().unwrap());
    play(&mut session, 1);
    let record = session.record();
    assert_eq!(record.moves.len(), 2);
    assert_eq!(record.cursor, 2);
    assert!(!session.redo().unwrap());
    assert_eq!(count(&session), 2);
}

#[test]
fn a_rejected_move_keeps_game_and_history() {
    let mut session = session(0);
    play(&mut session, 2);
    assert!(session.undo().unwrap());
    let before = session.record();
    let other = Move::Remove {
        first: PileRef::Waste,
        second: None,
    };
    assert_eq!(session.apply(other), Err(MoveError::Unsupported));
    assert_eq!(session.record(), before);
    assert!(session.redo().unwrap());
    assert_eq!(count(&session), 2);
}

#[test]
fn probe_answers_without_changing_position_history_or_counters() {
    let mut session = session(0);
    play(&mut session, 3);
    assert!(session.undo().unwrap());
    let before = session.record();
    let piles = session.game().piles();
    assert_eq!(session.probe(Move::Stock), Ok(()));
    assert_eq!(
        session.probe(Move::Remove {
            first: PileRef::Waste,
            second: None,
        }),
        Err(MoveError::Unsupported)
    );
    assert_eq!(session.record(), before);
    assert_eq!(session.game().piles(), piles);
    assert_eq!(count(&session), 2);
    assert_eq!(session.moves_made(), 2);
    assert!(session.can_undo());
    assert!(session.can_redo());
    assert!(session.redo().unwrap());
    assert_eq!(count(&session), 3);
}

#[test]
fn probe_gives_the_same_refusal_as_apply_at_the_limit() {
    let mut session = session(0);
    play(&mut session, usize::from(LIMIT));
    let before = session.record();
    assert_eq!(session.probe(Move::Stock), Err(MoveError::Unsupported));
    assert_eq!(session.apply(Move::Stock), Err(MoveError::Unsupported));
    assert_eq!(session.record(), before);
    assert_eq!(count(&session), usize::from(LIMIT));
}

#[test]
fn restart_returns_to_the_same_deal() {
    let mut session = session(5);
    let dealt = session.game().piles();
    play(&mut session, 2);
    session.restart();
    assert_eq!(session.game().piles(), dealt);
    assert_eq!(session.seed(), 5);
    assert!(session.record().moves.is_empty());
    assert!(!session.undo().unwrap());
    assert!(!session.redo().unwrap());
}

#[test]
fn restore_reproduces_game_and_history() {
    let mut original = session(1);
    play(&mut original, 4);
    assert!(original.undo().unwrap());
    let restored = Session::restore_with(original.record(), counter_deal);
    let Ok(mut restored) = restored else {
        panic!("a valid record must restore");
    };
    assert_eq!(restored.record(), original.record());
    assert_eq!(restored.game().piles(), original.game().piles());
    assert!(restored.redo().unwrap());
    assert_eq!(count(&restored), 5);
}

#[test]
fn restore_rejects_a_cursor_beyond_the_log() {
    let error = Session::restore_with(record(2, 3), counter_deal).err();
    assert_eq!(
        error,
        Some(RestoreError::CursorBeyondMoves { cursor: 3, len: 2 })
    );
}

#[test]
fn restore_rejects_a_bad_move_and_keeps_its_cause() {
    let error = Session::restore_with(record(7, 7), counter_deal).err();
    let expected = RestoreError::MoveRejected {
        index: 6,
        source: MoveError::Unsupported,
    };
    assert_eq!(error, Some(expected));
    let source = std::error::Error::source(&RestoreError::MoveRejected {
        index: 0,
        source: MoveError::Unsupported,
    });
    assert!(source.is_some());
}

#[test]
fn restore_validates_the_redo_tail_too() {
    let error = Session::restore_with(record(7, 2), counter_deal).err();
    assert!(matches!(
        error,
        Some(RestoreError::MoveRejected { index: 6, .. })
    ));
}

#[test]
fn record_json_is_stable() {
    let record = SessionRecord {
        variant: Variant::Klondike(DrawCount::Three),
        seed: 7,
        options: GameOptions::DEFAULT,
        moves: vec![Move::Stock],
        cursor: 1,
    };
    let json = r#"{"variant":{"klondike":"three"},"seed":7,"moves":["stock"],"cursor":1}"#;
    assert_eq!(serde_json::to_string(&record).unwrap(), json);
    assert_eq!(serde_json::from_str::<SessionRecord>(json).unwrap(), record);
}

#[test]
fn session_keeps_options_through_undo_restart_and_restore() {
    let options = GameOptions {
        klondike_passes: crate::game::StockPasses::One,
        klondike_any_empty: true,
        golf_wrap: true,
        ..GameOptions::DEFAULT
    };
    let mut session = Session::with_options(VARIANT, 9, options);
    assert_eq!(session.options(), options.for_variant(VARIANT));
    assert_eq!(session.apply(Move::Stock), Ok(()));
    assert_eq!(
        session.game().stock_status().and_then(|s| s.recycles_left),
        Some(0)
    );
    assert!(session.undo().unwrap());
    assert_eq!(
        session.game().stock_status().and_then(|s| s.recycles_left),
        Some(0)
    );
    let restored = Session::restore(session.record()).expect("options record restores");
    assert_eq!(restored.options(), options.for_variant(VARIANT));
    assert_eq!(
        restored.game().stock_status().and_then(|s| s.recycles_left),
        Some(0)
    );
    session.restart();
    assert_eq!(session.options(), options.for_variant(VARIANT));
    assert_eq!(
        session.game().stock_status().and_then(|s| s.recycles_left),
        Some(0)
    );
}

#[test]
fn the_public_constructors_use_the_real_games() {
    let mut session = Session::new(VARIANT, 9);
    assert_eq!(session.apply(Move::Stock), Ok(()));
    let restored = Session::restore(session.record());
    assert!(restored.is_ok());
}

#[test]
fn forced_finish_delegates_and_playing_it_records_every_move() {
    let mut session = session(0);
    let moves = session.forced_finish().expect("a finish");
    assert_eq!(moves.len(), usize::from(LIMIT));
    for mv in moves {
        assert_eq!(session.apply(mv), Ok(()));
    }
    assert!(session.game().is_won());
    assert_eq!(session.moves_made(), usize::from(LIMIT));
    assert_eq!(session.forced_finish(), None);
}
