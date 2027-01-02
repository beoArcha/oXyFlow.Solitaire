//! Making the moves of a pinned deal by hand: with the keys alone, or with clicks alone.

use oxysol::storage::SqliteStorage;
use oxysol_core::{MerciState, Move, PileRef};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::settings::CarryNavigation;
use oxysol_tui::{Modal, Outcome, Storage};
use tempfile::TempDir;

use super::board::{
    assert_now, assert_shown, cards_in, click_pile, focus_pile, folder, moves, now_line, open_deal,
    returning,
};
use super::deals::Deal;
use super::harness::Harness;

/// How a refusal reads when the picked cards have another target, and when they have none.
pub(crate) const REJECTED: &str = "× Illegal move: the cards cannot go there.";
pub(crate) const NOWHERE: &str = "× These cards have nowhere to go.";

/// The moves a win journey makes by hand.
const MOVES_BY_HAND: usize = 3;

/// What the player holds: every journey is made with each of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hand {
    Keys,
    Mouse,
}

impl Hand {
    pub(crate) const BOTH: [Self; 2] = [Self::Keys, Self::Mouse];

    /// Turns the stock, or deals from it.
    pub(crate) fn turn_stock(self, h: &mut Harness) {
        match self {
            Self::Keys => h.type_char('s'),
            Self::Mouse => click_pile(h, PileRef::Stock),
        }
    }

    /// Chooses the top `count` cards of `pile`, which picks them up, or the pile itself, which
    /// drops the carried cards there.
    fn choose(self, h: &mut Harness, pile: PileRef, count: u8) {
        match self {
            Self::Keys => {
                h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(pile));
                for _ in 1..count {
                    h.press(KeyCode::Up);
                }
                h.press(KeyCode::Enter);
            }
            Self::Mouse => {
                let (column, row) = card_cell(h, pile, count);
                h.click(column, row);
                h.advance_secs(1);
            }
        }
    }

    /// Gathers the fans and deals them again.
    pub(crate) fn redeal(self, h: &mut Harness) {
        match self {
            Self::Keys => h.type_char('D'),
            Self::Mouse => {
                h.draw();
                let geometry = h.app.board().placed().expect("the board is drawn");
                let slot = geometry.redeal.expect("the game has a redeal slot");
                h.click(slot.x + slot.width / 2, slot.y + slot.height / 2);
            }
        }
    }

    /// Chooses the one card of `pile` with `above` cards on it. The arrows go inside a fan only
    /// while the merci is free, so before and after it the keys of the run size do.
    fn choose_buried(self, h: &mut Harness, pile: PileRef, above: usize) {
        if self == Self::Mouse {
            let count = u8::try_from(above + 1).expect("a fan is short");
            self.choose(h, pile, count);
            return;
        }
        let game = h.app.board().session().expect("a game runs").game();
        let merci = game.redeal_status().and_then(|status| status.merci);
        let deeper = match merci {
            Some(MerciState::Available) => KeyCode::Up,
            _ => KeyCode::Char('+'),
        };
        h.press_until(KeyCode::Tab, |h| focus_pile(h) == Some(pile));
        for _ in 0..above {
            h.press(deeper);
        }
        h.press(KeyCode::Enter);
    }

    /// Makes the gestures of the move `code`, whether or not the game takes it. The second gesture
    /// is left out when the first one ends the attempt: a card that leaves alone, or a refusal.
    /// A pair with the card on the stock starts at its other card, because choosing the stock with
    /// nothing in hand turns it.
    pub(crate) fn attempt(self, h: &mut Harness, deal: &Deal, code: &str) {
        let mv = deal.read(code);
        let Some(source) = mv.source() else {
            match mv {
                Move::Redeal => self.redeal(h),
                _ => self.turn_stock(h),
            }
            return;
        };
        let count = match mv {
            Move::Transfer { count, .. } => count,
            _ => 1,
        };
        let (source, target) = match (source, mv.target()) {
            (PileRef::Stock, Some(partner)) => (partner, Some(PileRef::Stock)),
            piles => piles,
        };
        if let Move::Extract { index, .. } = mv {
            let above = cards_in(h, source) - usize::from(index) - 1;
            self.choose_buried(h, source, above);
        } else {
            self.choose(h, source, count);
        }
        let carrying = h.app.board().marks().selected.is_some();
        if let Some(target) = target.filter(|_| carrying) {
            self.choose(h, target, 1);
        }
    }

    /// Makes the move `code`, which the game takes.
    pub(crate) fn play(self, h: &mut Harness, deal: &Deal, code: &str) {
        let before = moves(h);
        self.attempt(h, deal, code);
        let line = now_line(h);
        assert_eq!(
            moves(h),
            before + 1,
            "{self:?} {} {code}: {line}",
            deal.name
        );
    }

    /// Tries the move `code`, which the game refuses in the words of `reason`.
    pub(crate) fn refused(self, h: &mut Harness, deal: &Deal, code: &str, reason: &str) {
        let before = moves(h);
        self.attempt(h, deal, code);
        let line = now_line(h);
        assert_eq!(moves(h), before, "{self:?} {} {code}: {line}", deal.name);
        assert!(
            line.contains(reason),
            "{self:?} {} {code}: {line}",
            deal.name
        );
    }
}

/// A cell where the card that leads the top `count` cards of `pile` shows, or the empty slot.
fn card_cell(h: &mut Harness, pile: PileRef, count: u8) -> (u16, u16) {
    h.draw();
    let geometry = h.app.board().placed().expect("the board is drawn");
    let placed = geometry.pile(pile).expect("the game has the pile");
    let index = placed.cards.len().checked_sub(usize::from(count));
    let rect = index.map_or(placed.slot, |index| placed.cards[index]);
    rect.positions()
        .map(|cell| (cell.x, cell.y))
        .find(|&(column, row)| {
            geometry
                .hit(column, row)
                .is_some_and(|hit| hit.pile == pile && hit.card == index)
        })
        .expect("the card shows")
}

/// Asserts that the position of `deal` takes each move, by keys and by clicks, and that the cursor
/// then stands on what the move brought there.
pub(crate) fn assert_takes(deal: &Deal, expected: &[(&str, &str)]) {
    for hand in Hand::BOTH {
        for (code, under_cursor) in expected {
            let folder = folder();
            let mut h = open_deal(folder.path(), deal, returning(|_| {}), usize::MAX);
            hand.play(&mut h, deal, code);
            assert_now(&mut h, &format!("Now: {under_cursor}"));
        }
    }
}

/// Asserts that the position of `deal` refuses each move with its reason, by keys and by clicks.
pub(crate) fn assert_refuses(deal: &Deal, expected: &[(&str, &str)]) {
    for hand in Hand::BOTH {
        for (code, reason) in expected {
            let folder = folder();
            let mut h = open_deal(
                folder.path(),
                deal,
                returning(|settings| settings.carry_navigation = CarryNavigation::EveryPile),
                usize::MAX,
            );
            hand.refused(&mut h, deal, code, reason);
        }
    }
}

/// Makes the last moves of the won game `deal` by hand, checks the win dialog and the history, and
/// closes the dialog.
pub(crate) fn win(folder: &TempDir, deal: &Deal, hand: Hand) -> Harness {
    let codes: Vec<&str> = deal.line.split_whitespace().collect();
    let by_hand = codes.len() - MOVES_BY_HAND;
    let mut h = open_deal(folder.path(), deal, returning(|_| {}), by_hand);
    for code in &codes[by_hand..] {
        assert!(h.modal().is_none(), "{} before {code}", deal.name);
        hand.play(&mut h, deal, code);
    }
    assert!(matches!(h.modal(), Some(Modal::Win(_))), "{}", deal.name);
    assert_shown(&mut h, "The game is solved.");
    assert_shown(&mut h, &format!("Moves: {}", codes.len()));
    let history = SqliteStorage::open_file(h.db_file())
        .expect("the harness database opens a second time")
        .history()
        .expect("the history is read");
    assert_eq!(history.len(), 1, "{}", deal.name);
    assert_eq!(history[0].variant, deal.variant);
    assert_eq!(history[0].outcome, Some(Outcome::Won));
    h.press_until(KeyCode::Esc, |h| h.modal().is_none());
    assert_now(&mut h, "Now: Game won");
    h
}

/// The cards the board shows face up, row by row: what stands in the upper left corner of every
/// card, and an empty text for an empty place. Side panels would add their own corners.
pub(crate) fn corners(h: &mut Harness) -> Vec<Vec<String>> {
    let labels = |line: &String| -> Vec<String> {
        let mut parts = line.split(['┌', '╔']);
        parts.next();
        parts
            .map(|part| part.split(['─', '═', '┐', '·']).next().unwrap_or_default())
            .map(|label| label.trim_end().to_owned())
            .collect()
    };
    let rows = h.lines().iter().map(labels).collect::<Vec<_>>();
    rows.into_iter().filter(|row| !row.is_empty()).collect()
}

/// How many cards the board shows face up.
pub(crate) fn cards_face_up(h: &mut Harness) -> usize {
    let is_card = |label: &&String| label.ends_with(['♠', '♥', '♦', '♣']);
    corners(h).iter().flatten().filter(is_card).count()
}

/// Asserts that the stock says it holds `count` cards.
pub(crate) fn assert_stock_shows(h: &mut Harness, count: usize) {
    let text = h.text();
    let labels = [format!("─x{count}┘"), format!("═x{count}╝")];
    assert!(
        labels.iter().any(|label| text.contains(label)),
        "{count} in the stock:\n{text}"
    );
}

/// How often the screen shows `needle`.
pub(crate) fn times_shown(h: &mut Harness, needle: &str) -> usize {
    h.text().matches(needle).count()
}
