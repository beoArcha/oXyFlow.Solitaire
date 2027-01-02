//! Picking, dropping and playing moves: the part of the controller that talks to the engine.

use oxysol_core::{FoundationOrder, Move, MoveError, PileRef, PileSnapshot, Variant};

use super::choices::{Choice, choices_at, quick, waste_quick, waste_to};
use super::moves_reasons::{pick_error, refusal_key, status_key};
use super::status;
use super::{BoardScreen, Pick};
use crate::audio::SoundCue;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::settings::WasteKey;
use crate::storage::counters::MoveSource;

/// Why the cards under the cursor cannot be picked up.
pub(super) enum Refusal {
    Error(MoveError),
    NoTargets,
    Probe(Move),
}

impl BoardScreen {
    pub(super) fn select(&mut self) -> Effect {
        match self.pick.clone() {
            Some(pick) => self.drop_on(&pick, self.cursor.pile),
            None if self.cursor.pile == PileRef::Stock => self.play(Move::Stock),
            None => self.pick_up(),
        }
    }

    pub(super) fn quick_move(&mut self) -> Effect {
        if !self.drawn.aids.quick_move {
            return self.refuse_quick_off();
        }
        let found = match &self.pick {
            Some(pick) => Ok(pick.choices.clone()),
            None => self
                .candidates(self.cursor.pile, self.cursor.depth)
                .map(|(_, found)| found),
        };
        match found.map(|found| quick(&found)) {
            Ok(Some(choice)) => self.play_from(choice.mv, MoveSource::Quick),
            Ok(None) => self.refuse_quick(Refusal::NoTargets),
            Err(refusal) => self.refuse_quick(refusal),
        }
    }

    /// The waste move `e` plays in the current mode when not carrying, or `None` when off or
    /// illegal now.
    pub(super) fn waste_move(&self, legal: &[Move]) -> Option<Choice> {
        if self.pick.is_some() {
            return None;
        }
        match self.drawn.aids.waste_key {
            WasteKey::Off => None,
            WasteKey::SemiAutomatic => waste_to(legal, self.cursor.pile),
            WasteKey::Automatic => waste_quick(legal),
        }
    }

    /// Quick-moves the exposed top card of the waste pile without moving the cursor.
    pub(super) fn waste_quick_move(&mut self) -> Effect {
        if !self.drawn.aids.quick_move {
            return self.refuse_quick_off();
        }
        if !self.drawn.aids.waste_key.plays() {
            self.set_message(status::WASTE_QUICK_OFF);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        let Some(session) = self.session.as_ref() else {
            return Effect::None;
        };
        if session.game().is_won() {
            self.set_message(status::SOLVED);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        if self.pick.is_some() {
            self.set_message(status::NOT_POSSIBLE);
            self.cue(SoundCue::Illegal);
            return Effect::None;
        }
        let legal = session.legal_moves();
        if let Some(choice) = self.waste_move(legal) {
            return self.play_from(choice.mv, MoveSource::Quick);
        }
        let has_waste = session
            .game()
            .piles()
            .iter()
            .any(|snapshot| snapshot.pile == PileRef::Waste && !snapshot.cards.is_empty());
        match self.drawn.aids.waste_key {
            WasteKey::Off => Effect::None,
            WasteKey::SemiAutomatic => {
                self.set_message(if has_waste {
                    status::WASTE_TARGET_REJECTS
                } else {
                    status::NO_WASTE_CARD
                });
                self.cue(SoundCue::Illegal);
                Effect::None
            }
            WasteKey::Automatic if !has_waste => {
                self.set_message(status::NO_WASTE_CARD);
                self.cue(SoundCue::Illegal);
                Effect::None
            }
            WasteKey::Automatic => self.refuse_quick(Refusal::NoTargets),
        }
    }

    fn refuse_quick_off(&mut self) -> Effect {
        self.set_message(status::QUICK_OFF);
        self.cue(SoundCue::Illegal);
        Effect::None
    }

    fn pick_up(&mut self) -> Effect {
        let extract_index = self.extract_index_at(self.cursor.pile, self.cursor.depth);
        match self.candidates(self.cursor.pile, self.cursor.depth) {
            Ok((count, found)) => self.start_pick(self.cursor.pile, count, extract_index, found),
            Err(refusal) => self.refuse(refusal),
        }
    }

    pub(super) fn extract_index_at(&self, pile: PileRef, depth: usize) -> Option<u8> {
        let session = self.session.as_ref()?;
        if !session.variant().has_redeal() || depth < 2 {
            return None;
        }
        let piles = session.game().piles();
        let len = piles
            .iter()
            .find(|snapshot| snapshot.pile == pile)?
            .cards
            .len();
        if depth > len {
            return None;
        }
        u8::try_from(len - depth).ok()
    }

    fn start_pick(
        &mut self,
        source: PileRef,
        count: u8,
        extract_index: Option<u8>,
        found: Vec<Choice>,
    ) -> Effect {
        let variant = self.session.as_ref().map(|session| session.variant());
        if let Some(immediate) = variant.and_then(|variant| immediate_move(variant, &found)) {
            return self.play(immediate);
        }
        self.pick = Some(Pick {
            source,
            count,
            extract_index,
            choices: found,
        });
        self.cue(SoundCue::CardPick);
        Effect::None
    }

    fn drop_on(&mut self, pick: &Pick, target: PileRef) -> Effect {
        if target == pick.source {
            self.pick = None;
            self.status = None;
            return Effect::None;
        }
        if let Some(lone) = self.lone_removal(target) {
            return self.play(lone);
        }
        let known = pick
            .choices
            .iter()
            .find(|choice| choice.target == Some(target));
        let variant = self.session.as_ref().map(|session| session.variant());
        match (known, variant) {
            (Some(choice), _) => self.play(choice.mv),
            (None, Some(variant)) => self.play(attempt(variant, pick, target)),
            (None, None) => Effect::None,
        }
    }

    /// The move that plays the top card of `pile` without asking for a target: a king that leaves
    /// alone goes even while another card is picked, with one key press or click.
    fn lone_removal(&self, pile: PileRef) -> Option<Move> {
        let session = self.session.as_ref()?;
        let legal = session.legal_moves();
        immediate_move(session.variant(), &choices_at(legal, pile, 1, None))
    }

    pub(super) fn candidates(
        &self,
        pile: PileRef,
        depth: usize,
    ) -> Result<(u8, Vec<Choice>), Refusal> {
        let session = self
            .session
            .as_ref()
            .ok_or(Refusal::Error(MoveError::NoSuchPile(pile)))?;
        let piles = session.game().piles();
        let snapshot = piles
            .iter()
            .find(|snapshot| snapshot.pile == pile)
            .ok_or(Refusal::Error(MoveError::NoSuchPile(pile)))?;
        let len = snapshot.cards.len();
        if len == 0 {
            return Err(Refusal::Error(MoveError::EmptySource(pile)));
        }
        let depth = depth.clamp(1, len);
        let face_up = snapshot
            .cards
            .get(len - depth)
            .is_some_and(|card| card.face_up);
        if !face_up {
            return Err(Refusal::Error(MoveError::FaceDown));
        }
        let extract_index = self.extract_index_at(pile, depth);
        if let Some(index) = extract_index {
            let probe = Move::Extract {
                from: pile,
                index,
                to: pile,
            };
            if let Err(error @ (MoveError::Unsupported | MoveError::MerciUnavailable)) =
                session.probe(probe)
            {
                return Err(Refusal::Error(error));
            }
        }
        let count = if extract_index.is_some() {
            1
        } else {
            u8::try_from(depth).unwrap_or(u8::MAX)
        };
        let found = choices_at(session.legal_moves(), pile, count, extract_index);
        if !found.is_empty() {
            return Ok((count, found));
        }
        Err(if session.variant().spec().pair_removal {
            Refusal::Probe(Move::Remove {
                first: pile,
                second: None,
            })
        } else {
            Refusal::NoTargets
        })
    }

    fn refuse_quick(&mut self, refusal: Refusal) -> Effect {
        match refusal {
            Refusal::Probe(mv) => {
                let before = self.moves_made();
                let effect = self.play_from(mv, MoveSource::Quick);
                if self.moves_made() == before {
                    self.count_failed_quick();
                }
                effect
            }
            Refusal::NoTargets => {
                self.count_failed_quick();
                self.refuse(Refusal::NoTargets)
            }
            Refusal::Error(error) => self.refuse(Refusal::Error(error)),
        }
    }

    fn refuse(&mut self, refusal: Refusal) -> Effect {
        match refusal {
            Refusal::Error(error) => self.reject(&error),
            Refusal::NoTargets => match self.pick_error() {
                Some(error) => self.reject(&error),
                None => {
                    self.set_message(status::NO_TARGETS);
                    self.cue(SoundCue::Illegal);
                }
            },
            Refusal::Probe(mv) => return self.play(mv),
        }
        Effect::None
    }

    fn pick_error(&self) -> Option<MoveError> {
        let session = self.session.as_ref()?;
        pick_error(session, self.cursor.pile, self.cursor.depth)
    }

    fn reject(&mut self, error: &MoveError) {
        self.reject_with(status_key(error));
    }

    /// Shows the sentence `key` of a refused move, or "solved" once the game is won.
    fn reject_with(&mut self, key: &'static str) {
        let playing = self.session.is_some() && !self.is_won();
        self.set_message(if playing { key } else { status::SOLVED });
        self.cue(SoundCue::Illegal);
    }

    pub(super) fn play(&mut self, mv: Move) -> Effect {
        self.play_from(mv, MoveSource::Manual)
    }

    #[cfg(test)]
    pub(crate) fn apply_test_move(&mut self, mv: Move) -> Result<(), MoveError> {
        let session = self.session.as_mut().ok_or(MoveError::Unsupported)?;
        let before_piles = session.game().piles();
        let before = face_down(&before_piles);
        session.apply(mv)?;
        let flipped = face_down(&session.game().piles()) < before;
        self.count_move(MoveSource::Manual);
        let _ = self.after_move(mv, flipped, MoveSource::Manual, &before_piles);
        Ok(())
    }

    pub(super) fn play_from(&mut self, mv: Move, source: MoveSource) -> Effect {
        let Some(session) = self.session.as_mut() else {
            return Effect::None;
        };
        let before_piles = session.game().piles();
        let before = face_down(&before_piles);
        let variant = session.variant();
        let options = session.options();
        match session.apply(mv) {
            Ok(()) => {
                let flipped = face_down(&session.game().piles()) < before;
                self.count_move(source);
                self.after_move(mv, flipped, source, &before_piles)
            }
            Err(error) => {
                self.reject_with(refusal_key(variant, options, mv, &error));
                Effect::None
            }
        }
    }

    fn after_move(
        &mut self,
        mv: Move,
        flipped: bool,
        source: MoveSource,
        before_piles: &[PileSnapshot],
    ) -> Effect {
        if matches!(mv, Move::Stock | Move::Redeal) {
            self.cue(SoundCue::StockDeal);
        } else {
            self.cue(SoundCue::CardPlace);
            if flipped {
                self.cue(SoundCue::CardFlip);
            }
        }
        let effect = self.settle();
        if matches!(mv, Move::Remove { .. }) {
            if source == MoveSource::Manual {
                self.focus_after_pyramid_removal(mv);
            } else {
                self.focus_valid_pyramid();
            }
        }
        let note = self.session.as_ref().map_or_else(
            || status::StatusNote::Message(status::MOVED),
            |session| {
                super::now::move_note(
                    session.variant(),
                    before_piles,
                    mv,
                    super::now::MoveKind::Moved,
                )
            },
        );
        self.announce_change_note(&effect, note);
        effect
    }

    /// Runs after every change of the session: clears what the change made stale, keeps the
    /// cursor on a pile that still exists, saves, and reports a win or a dead end.
    pub(super) fn settle(&mut self) -> Effect {
        self.pick = None;
        self.hint = None;
        self.hint_cycle.clear();
        self.hint_index = 0;
        self.no_win = false;
        self.status = None;
        self.pointer.last = None;
        self.pointer.played = None;
        self.cursor.depth = 1;
        self.keep_cursor_valid();
        self.persist();
        self.forced = self
            .session
            .as_ref()
            .and_then(|session| session.forced_finish());
        self.declined = false;
        if self.is_won() {
            self.leave_panel();
            return Effect::Open(DialogRequest::Win);
        }
        if let Some(session) = self.session.as_ref()
            && session.legal_moves().is_empty()
            && self.drawn.aids.no_moves_dialog
        {
            return Effect::Open(DialogRequest::NoMoves {
                can_undo: self.undo_allowed && session.can_undo(),
            });
        }
        Effect::None
    }

    /// Called after every change of the session; the application saves the game when it sees
    /// the flag (see [`BoardScreen::take_dirty`]).
    fn persist(&mut self) {
        self.dirty = true;
    }
}

/// Whether `variant` has only the waste as a destination, so a legal move to it plays at once
/// without asking the player to pick a target.
pub(super) fn waste_only(variant: Variant) -> bool {
    variant.spec().foundation == FoundationOrder::None
}

/// The move in `found` that plays at once without asking for a target: a lone removal in pair
/// games, or a card going straight to the waste in Golf and TriPeaks.
fn immediate_move(variant: Variant, found: &[Choice]) -> Option<Move> {
    let to_waste = waste_only(variant);
    found
        .iter()
        .find(|choice| {
            choice.target.is_none() || (to_waste && choice.target == Some(PileRef::Waste))
        })
        .map(|choice| choice.mv)
}

fn face_down(piles: &[PileSnapshot]) -> usize {
    piles
        .iter()
        .filter(|snapshot| snapshot.pile != PileRef::Stock)
        .flat_map(|snapshot| &snapshot.cards)
        .filter(|card| !card.face_up)
        .count()
}

fn attempt(variant: Variant, pick: &Pick, target: PileRef) -> Move {
    if let Some(index) = pick.extract_index {
        Move::Extract {
            from: pick.source,
            index,
            to: target,
        }
    } else if variant.spec().pair_removal {
        Move::Remove {
            first: pick.source,
            second: Some(target),
        }
    } else {
        Move::Transfer {
            from: pick.source,
            to: target,
            count: pick.count,
        }
    }
}
