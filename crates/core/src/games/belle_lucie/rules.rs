//! Validation and execution of La Belle Lucie moves: single-card transfers from fan tops,
//! gather-and-shuffle redeals, and the optional single buried-card merci extract.

use super::{BelleLucie, CARDS_PER_FAN, FANS, FOUNDATIONS};
use crate::card::Card;
use crate::game::MerciState;
use crate::games::parts::Fans;
use crate::games::{check_pile_transfer, split_transfer};
use crate::moves::{Move, MoveError};
use crate::pile::PileRef;
use crate::rules;

impl BelleLucie {
    pub(super) fn execute(&mut self, mv: Move) -> Result<(), MoveError> {
        match mv {
            Move::Transfer { from, to, count } => self.transfer(from, to, count),
            Move::Redeal => self.redeal(),
            Move::Extract { from, index, to } => self.extract(from, index, to),
            Move::Stock | Move::Remove { .. } => Err(MoveError::Unsupported),
        }
    }

    fn exists(&self, pile: PileRef) -> bool {
        match pile {
            PileRef::Foundation(i) => usize::from(i) < FOUNDATIONS,
            PileRef::Tableau(i) => usize::from(i) < FANS,
            PileRef::Stock | PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => false,
        }
    }

    fn movable_top(&self, pile: PileRef) -> Result<&[Card], MoveError> {
        match pile {
            PileRef::Tableau(i) => self
                .fans
                .top(usize::from(i))
                .ok_or(MoveError::NoSuchPile(pile)),
            PileRef::Foundation(_) => Err(MoveError::Unsupported),
            PileRef::Stock | PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => {
                Err(MoveError::NoSuchPile(pile))
            }
        }
    }

    pub(super) fn check_transfer(
        &self,
        from: PileRef,
        to: PileRef,
        count: u8,
    ) -> Result<(), MoveError> {
        let run = check_pile_transfer(
            from,
            to,
            count,
            |pile| self.exists(pile),
            |pile| self.movable_top(pile),
        )?;
        let [card] = *run else {
            return Err(MoveError::CountOutOfRange { count });
        };
        self.check_target(from, to, card)
    }

    pub(super) fn check_extract(
        &self,
        from: PileRef,
        index: u8,
        to: PileRef,
    ) -> Result<Card, MoveError> {
        match self.merci_state() {
            None => return Err(MoveError::Unsupported),
            Some(MerciState::Locked | MerciState::Used) => return Err(MoveError::MerciUnavailable),
            Some(MerciState::Available) => {}
        }
        if !self.exists(from) {
            return Err(MoveError::NoSuchPile(from));
        }
        if !self.exists(to) {
            return Err(MoveError::NoSuchPile(to));
        }
        let PileRef::Tableau(i) = from else {
            return Err(MoveError::Unsupported);
        };
        let Some(fan) = self.fans.fan(usize::from(i)) else {
            return Err(MoveError::NoSuchPile(from));
        };
        if fan.is_empty() {
            return Err(MoveError::EmptySource(from));
        }
        let card_index = usize::from(index);
        if card_index >= fan.len() {
            return Err(MoveError::CountOutOfRange { count: index });
        }
        if card_index + 1 == fan.len() {
            return Err(MoveError::InvalidSequence);
        }
        let card = fan[card_index];
        self.check_target(from, to, card)?;
        Ok(card)
    }

    fn check_target(&self, from: PileRef, to: PileRef, card: Card) -> Result<(), MoveError> {
        if from == to {
            return Err(MoveError::TargetRejects);
        }
        match to {
            PileRef::Foundation(i) => self
                .foundations
                .accepts(usize::from(i), card)
                .then_some(())
                .ok_or(MoveError::TargetRejects),
            PileRef::Tableau(i) => self
                .fans
                .fan(usize::from(i))
                .and_then(|fan| fan.last())
                .filter(|&&top| rules::fits_same_suit(top, card))
                .map(|_| ())
                .ok_or(MoveError::TargetRejects),
            PileRef::Stock | PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => {
                Err(MoveError::TargetRejects)
            }
        }
    }

    fn open_mut(&mut self, pile: PileRef) -> Option<&mut Vec<Card>> {
        match pile {
            PileRef::Foundation(i) => self.foundations.pile_mut(usize::from(i)),
            PileRef::Tableau(i) => self.fans.fan_mut(usize::from(i)),
            PileRef::Stock | PileRef::Waste | PileRef::Cell(_) | PileRef::Pyramid { .. } => None,
        }
    }

    fn transfer(&mut self, from: PileRef, to: PileRef, count: u8) -> Result<(), MoveError> {
        self.check_transfer(from, to, count)?;
        split_transfer(self, from, to, count, Self::open_mut);
        Ok(())
    }

    fn redeal(&mut self) -> Result<(), MoveError> {
        if !self.redeals.can_redeal() {
            return Err(MoveError::NoRedealsLeft);
        }
        let mut cards = self.fans.gather();
        self.redeals.shuffle_next(&mut cards)?;
        self.fans = Fans::deal_chunked(cards, CARDS_PER_FAN);
        Ok(())
    }

    fn extract(&mut self, from: PileRef, index: u8, to: PileRef) -> Result<(), MoveError> {
        self.check_extract(from, index, to)?;
        let PileRef::Tableau(i) = from else {
            return Err(MoveError::Unsupported);
        };
        let Some(card) = self.fans.take_card(usize::from(i), usize::from(index)) else {
            return Err(MoveError::EmptySource(from));
        };
        if let Some(target) = self.open_mut(to) {
            target.push(card);
        }
        self.merci_used = true;
        Ok(())
    }
}
