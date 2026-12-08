//! What the board tells the player about the moment: what is going on (`Now`), what can be done
//! (`Possible`, with the keys from the key table) and which actions are usable, for the guide
//! panel to highlight. Everything is read from the controller and from the legal moves the engine
//! lists; no rule is decided here.

use oxysol_core::{Move, PileRef, PileSnapshot, Session, Variant};

use super::choices::{Choice, quick};
use super::cursor::max_depth;
use super::guidance_parts::{ALWAYS, plain, run_part, stuck, tail, won};
pub(super) use super::guidance_parts::{Guidance, Part, part};
use super::moves_panel::{LabelRule, Requirement, Surface, board_entry, stock_label_key};
use super::priority;
use super::{BoardScreen, Pick, now};
use crate::action::Action;
use crate::settings::WasteKey;

fn priority_of(action: Action) -> u8 {
    board_entry(action)
        .and_then(|entry| entry.do_priority)
        .unwrap_or(priority::HELP)
}

fn table_part(action: Action) -> Option<Part> {
    let entry = board_entry(action)?;
    let order = entry.do_priority?;
    let LabelRule::Fixed {
        do_row: Some(key), ..
    } = entry.label
    else {
        return None;
    };
    Some(part(action, key, order))
}

fn quick_part(best: Choice) -> Part {
    let key = if best.target.is_some_and(PileRef::is_foundation) {
        "board.action.quick_foundation"
    } else {
        "board.action.quick"
    };
    part(Action::QuickMove, key, priority_of(Action::QuickMove))
}

fn waste_quick_part(best: Choice, mode: WasteKey) -> Option<Part> {
    let display = mode.display()?;
    let key = if best.target.is_some_and(PileRef::is_foundation) {
        display.do_foundation_key
    } else {
        display.do_key
    };
    Some(part(
        Action::WasteQuickMove,
        key,
        priority_of(Action::WasteQuickMove),
    ))
}

fn stock_part(action: Action, variant: Variant) -> Part {
    part(
        action,
        stock_label_key(variant.spec().stock, Surface::Do),
        priority_of(action),
    )
}

fn same_move(left: Move, right: Move) -> bool {
    match (left, right) {
        (
            Move::Remove {
                first: a1,
                second: Some(a2),
            },
            Move::Remove {
                first: b1,
                second: Some(b2),
            },
        ) => (a1 == b1 && a2 == b2) || (a1 == b2 && a2 == b1),
        (
            Move::Remove {
                first: a1,
                second: None,
            },
            Move::Remove {
                first: b1,
                second: None,
            },
        ) => a1 == b1,
        (
            Move::Remove {
                second: Some(_), ..
            },
            Move::Remove { second: None, .. },
        )
        | (
            Move::Remove { second: None, .. },
            Move::Remove {
                second: Some(_), ..
            },
        ) => false,
        (Move::Stock, Move::Stock) => true,
        (
            Move::Transfer {
                from: f1,
                to: t1,
                count: c1,
            },
            Move::Transfer {
                from: f2,
                to: t2,
                count: c2,
            },
        ) => f1 == f2 && t1 == t2 && c1 == c2,
        (Move::Stock, Move::Transfer { .. } | Move::Remove { .. })
        | (Move::Transfer { .. }, Move::Stock | Move::Remove { .. })
        | (Move::Remove { .. }, Move::Stock | Move::Transfer { .. }) => false,
    }
}

impl BoardScreen {
    /// The guidance for the position on the board; `None` without a game and while the board is
    /// covered.
    pub(super) fn guidance(&self) -> Option<Guidance> {
        let mut guidance = self.moment()?;
        if self.winnable_available() {
            guidance.usable.push(Action::Winnable);
        }
        if self.panel_unavailable() {
            guidance.tail.insert(
                0,
                part(Action::Guide, "board.action.guide", priority::GUIDE),
            );
        }
        Some(guidance)
    }

    fn moment(&self) -> Option<Guidance> {
        let session = self.session.as_ref().filter(|_| !self.covered)?;
        let game = session.game();
        if game.is_won() {
            return Some(won());
        }
        let legal = game.legal_moves();
        if legal.is_empty() {
            return Some(stuck(session, self.undo_allowed));
        }
        let piles = game.piles();
        Some(match &self.pick {
            Some(pick) => carrying(session.variant(), &piles, pick, self.quick_move),
            None => self.browsing(&piles, &legal, session),
        })
    }

    fn now_text(&self, variant: Variant, piles: &[PileSnapshot]) -> String {
        let hint = self.hint.filter(|_| self.hint_note);
        match hint {
            Some(mv) => now::hint(variant, piles, mv),
            None => now::browsing(variant, piles, self.cursor.pile, self.cursor.depth),
        }
    }

    fn browsing(&self, piles: &[PileSnapshot], legal: &[Move], session: &Session) -> Guidance {
        let cursor = self.cursor;
        let snapshot = piles.iter().find(|snapshot| snapshot.pile == cursor.pile);
        let on_stock = cursor.pile == PileRef::Stock;
        let on_waste = cursor.pile == PileRef::Waste;
        let stock_ready = legal.contains(&Move::Stock);
        let direct = self.candidates(cursor.pile, cursor.depth).ok();
        let found = direct.as_ref().filter(|_| !on_stock);
        let best = direct.as_ref().and_then(|(_, found)| quick(found));
        let waste_best = self.waste_move(legal);
        let variant = session.variant();
        let runs = Requirement::Runs.satisfied(variant)
            && snapshot.is_some_and(|snapshot| max_depth(snapshot) > 1);
        let hint = session.game().hint().is_some();

        let mut possible = Vec::new();
        let mut usable = Vec::new();
        if found.is_some() {
            possible.push(part(
                Action::Select,
                "board.action.pick_up",
                priority_of(Action::Select),
            ));
            usable.push(Action::Select);
        } else if on_stock && stock_ready {
            possible.push(stock_part(Action::Select, variant));
            usable.push(Action::Select);
        }
        let active_quick = best.filter(|_| self.quick_move);
        if let Some(best) = active_quick {
            possible.push(quick_part(best));
            usable.push(Action::QuickMove);
        }
        if let Some(waste_best) = waste_best.filter(|_| Requirement::WasteMoves.satisfied(variant))
        {
            let duplicate = on_waste
                || active_quick.is_some_and(|quick_best| same_move(quick_best.mv, waste_best.mv));
            if !duplicate && let Some(segment) = waste_quick_part(waste_best, self.waste_key) {
                possible.push(segment);
            }
            usable.push(Action::WasteQuickMove);
        }
        if Requirement::Stock.satisfied(variant) && stock_ready && !on_stock {
            possible.push(stock_part(Action::Stock, variant));
        }
        usable.extend(stock_ready.then_some(Action::Stock));
        possible.push(plain("board.action.move", priority_of(Action::Up)));
        if hint {
            possible.extend(table_part(Action::Hint));
            usable.push(Action::Hint);
        }
        if self.winnable_available() {
            possible.extend(table_part(Action::Winnable));
        }
        self.push_finish(&mut possible, &mut usable);
        if self.undo_allowed && session.can_undo() {
            possible.extend(table_part(Action::Undo));
            usable.push(Action::Undo);
        }
        if runs {
            possible.push(run_part(priority_of(Action::RunMore)));
        }
        usable.extend(runs.then_some(Action::RunMore));
        usable.extend(runs.then_some(Action::RunLess));
        if self.undo_allowed && session.can_redo() {
            possible.extend(table_part(Action::Redo));
            usable.push(Action::Redo);
        }
        possible.extend(table_part(Action::Rules));
        usable.extend(ALWAYS);
        Guidance {
            now: self.now_text(variant, piles),
            shorter: Vec::new(),
            possible,
            tail: tail(true),
            usable,
        }
    }
}

fn carrying(variant: Variant, piles: &[PileSnapshot], pick: &Pick, quick_move: bool) -> Guidance {
    let targets = pick
        .choices
        .iter()
        .filter(|choice| choice.target.is_some())
        .count();
    let mut possible = vec![part(
        Action::Select,
        "board.action.drop",
        priority_of(Action::Select),
    )];
    possible.extend(table_part(Action::Back));
    possible.push(plain("board.action.choose_target", priority::CHOOSE_TARGET));
    let mut usable = vec![Action::Select, Action::Back];
    if let Some(best) = quick(&pick.choices).filter(|_| quick_move) {
        possible.push(quick_part(best));
        usable.push(Action::QuickMove);
    }
    usable.extend(ALWAYS);
    Guidance {
        now: now::carrying(variant, piles, pick.source, pick.count, targets),
        shorter: now::carrying_shorter(variant, piles, pick.source, pick.count, targets),
        possible,
        tail: tail(false),
        usable,
    }
}
