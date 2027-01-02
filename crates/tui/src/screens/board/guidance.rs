//! What the board tells the player about the moment: what is going on (`Now`), what can be done
//! (`Do`, with the keys from the key table) and which actions are usable, for the guide panel to
//! highlight. Everything is read from the controller and from the legal moves the engine lists; no
//! rule is decided here.

use oxysol_core::{Move, PileRef, PileSnapshot, Session, Variant};

use super::choices::{Choice, quick};
use super::cursor::max_depth;
use super::guidance_parts::{ALWAYS, no_win, plain, run_part, stuck, tail, won};
pub(super) use super::guidance_parts::{Guidance, Part, part};
use super::moves::waste_only;
use super::{BoardScreen, Pick, now};
use crate::action::{BoardCommand, BoardInput, Nav};
use crate::board_entries::{
    LabelRule, MOVE_KEY, Requirement, Surface, board_entry, priority, stock_label_key,
};
use crate::settings::{QUICK_ACTION_KEY, QUICK_FOUNDATION_ACTION_KEY, WasteKey};

fn priority_of(action: BoardInput) -> u8 {
    board_entry(action)
        .and_then(|entry| entry.do_priority)
        .unwrap_or(priority::HELP)
}

pub(super) fn table_part(action: BoardInput) -> Option<Part> {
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
        QUICK_FOUNDATION_ACTION_KEY
    } else {
        QUICK_ACTION_KEY
    };
    let quick = BoardInput::Command(BoardCommand::QuickMove);
    part(quick, key, priority_of(quick))
}

fn waste_quick_part(best: Choice, mode: WasteKey) -> Part {
    let display = mode.display();
    let key = if best.target.is_some_and(PileRef::is_foundation) {
        display.do_foundation_key
    } else {
        display.do_key
    };
    let waste = BoardInput::Command(BoardCommand::WasteQuickMove);
    part(waste, key, priority_of(waste))
}

fn stock_part(action: BoardInput, variant: Variant) -> Part {
    part(
        action,
        stock_label_key(variant.spec().stock, Surface::Do),
        priority_of(action),
    )
}

fn same_move(left: Move, right: Move) -> bool {
    match (left, right) {
        (Move::Redeal, Move::Redeal) => true,
        (
            Move::Extract {
                from: f1,
                index: i1,
                to: t1,
            },
            Move::Extract {
                from: f2,
                index: i2,
                to: t2,
            },
        ) => f1 == f2 && i1 == i2 && t1 == t2,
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
        (
            Move::Stock,
            Move::Redeal | Move::Transfer { .. } | Move::Extract { .. } | Move::Remove { .. },
        )
        | (
            Move::Redeal,
            Move::Stock | Move::Transfer { .. } | Move::Extract { .. } | Move::Remove { .. },
        )
        | (
            Move::Transfer { .. },
            Move::Stock | Move::Redeal | Move::Extract { .. } | Move::Remove { .. },
        )
        | (
            Move::Extract { .. },
            Move::Stock | Move::Redeal | Move::Transfer { .. } | Move::Remove { .. },
        )
        | (
            Move::Remove { .. },
            Move::Stock | Move::Redeal | Move::Transfer { .. } | Move::Extract { .. },
        ) => false,
    }
}

impl BoardScreen {
    /// The guidance for the position on the board; `None` without a game and while the board is
    /// covered.
    pub(super) fn guidance(&self) -> Option<Guidance> {
        let mut guidance = self.moment()?;
        if self.best_move_available() {
            guidance
                .usable
                .push(BoardInput::Command(BoardCommand::BestMove));
        }
        if self.winnable_available() {
            guidance
                .usable
                .push(BoardInput::Command(BoardCommand::Winnable));
        }
        if self.panel_unavailable() {
            guidance
                .tail
                .splice(0..0, table_part(BoardInput::Command(BoardCommand::Guide)));
        }
        Some(guidance)
    }

    fn moment(&self) -> Option<Guidance> {
        let session = self.session.as_ref().filter(|_| !self.covered)?;
        let game = session.game();
        if game.is_won() {
            return Some(won());
        }
        if self.no_win {
            return Some(no_win(session, self.undo_allowed));
        }
        let legal = session.legal_moves();
        if legal.is_empty() {
            return Some(stuck(
                session,
                self.undo_allowed,
                self.drawn.aids.no_moves_dialog,
            ));
        }
        let piles = game.piles();
        Some(match &self.pick {
            Some(pick) => carrying(session.variant(), &piles, pick, self.drawn.aids.quick_move),
            None => self.browsing(&piles, legal, session),
        })
    }

    fn now_text(&self, variant: Variant, piles: &[PileSnapshot]) -> (String, Vec<String>) {
        let hint = self.hint.filter(|_| self.hint_note);
        match hint {
            Some(mv) => (
                now::hint(variant, piles, mv),
                now::hint_shorter(variant, piles, mv),
            ),
            None => (
                now::browsing(variant, piles, self.cursor.pile, self.cursor.depth),
                Vec::new(),
            ),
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
        let hint = session.rule_hint().is_some();

        let mut possible = Vec::new();
        let mut usable = Vec::new();
        let select = BoardInput::Nav(Nav::Select);
        if found.is_some() {
            possible.push(part(select, pick_key(variant), priority_of(select)));
            usable.push(select);
        } else if on_stock && stock_ready {
            possible.push(stock_part(select, variant));
            usable.push(select);
        }
        let active_quick = best.filter(|_| self.drawn.aids.quick_move);
        if let Some(best) = active_quick {
            possible.push(quick_part(best));
            usable.push(BoardInput::Command(BoardCommand::QuickMove));
        }
        if let Some(waste_best) = waste_best.filter(|_| Requirement::WasteMoves.satisfied(variant))
        {
            let duplicate = on_waste
                || active_quick.is_some_and(|quick_best| same_move(quick_best.mv, waste_best.mv));
            if !duplicate {
                possible.push(waste_quick_part(waste_best, self.drawn.aids.waste_key));
            }
            usable.push(BoardInput::Command(BoardCommand::WasteQuickMove));
        }
        let stock = BoardInput::Command(BoardCommand::Stock);
        if Requirement::Stock.satisfied(variant) && stock_ready && !on_stock {
            possible.push(stock_part(stock, variant));
        }
        usable.extend(stock_ready.then_some(stock));
        let redeal = BoardInput::Command(BoardCommand::Redeal);
        let redeal_ready = legal.contains(&Move::Redeal);
        if Requirement::Redeal.satisfied(variant) && redeal_ready {
            possible.extend(table_part(redeal));
            usable.push(redeal);
        }
        possible.push(plain(MOVE_KEY, priority_of(BoardInput::Nav(Nav::Up))));
        let hint_cmd = BoardInput::Command(BoardCommand::Hint);
        if hint {
            possible.extend(table_part(hint_cmd));
            usable.push(hint_cmd);
        }
        if self.best_move_available() {
            possible.extend(table_part(BoardInput::Command(BoardCommand::BestMove)));
        }
        if self.winnable_available() {
            possible.extend(table_part(BoardInput::Command(BoardCommand::Winnable)));
        }
        self.push_finish(&mut possible, &mut usable);
        let undo_cmd = BoardInput::Command(BoardCommand::Undo);
        if self.undo_allowed && session.can_undo() {
            possible.extend(table_part(undo_cmd));
            usable.push(undo_cmd);
        }
        let run_more = BoardInput::Command(BoardCommand::RunMore);
        if runs {
            possible.push(run_part(priority_of(run_more)));
        }
        usable.extend(runs.then_some(run_more));
        usable.extend(runs.then_some(BoardInput::Command(BoardCommand::RunLess)));
        let redo_cmd = BoardInput::Command(BoardCommand::Redo);
        if self.undo_allowed && session.can_redo() {
            possible.extend(table_part(redo_cmd));
            usable.push(redo_cmd);
        }
        possible.extend(table_part(BoardInput::Nav(Nav::Rules)));
        usable.extend(ALWAYS);
        let (now, shorter) = self.now_text(variant, piles);
        Guidance {
            now,
            shorter,
            possible,
            tail: tail(true),
            usable,
        }
    }
}

/// The `Do:` text of Enter on a card: Pyramid picks a card for a pair, Golf and TriPeaks play
/// straight to the waste, and the other games pick up.
fn pick_key(variant: Variant) -> &'static str {
    if variant.spec().pair_removal {
        "board.action.pick"
    } else if waste_only(variant) {
        "board.action.to_waste"
    } else {
        "board.action.pick_up"
    }
}

/// The `Do:` text of Enter while carrying: Pyramid removes the pair, the other games drop.
fn drop_key(variant: Variant) -> &'static str {
    if variant.spec().pair_removal {
        "board.action.remove"
    } else {
        "board.action.drop"
    }
}

fn carrying(variant: Variant, piles: &[PileSnapshot], pick: &Pick, quick_move: bool) -> Guidance {
    let targets = pick
        .choices
        .iter()
        .filter(|choice| choice.target.is_some())
        .count();
    let select = BoardInput::Nav(Nav::Select);
    let back = BoardInput::Nav(Nav::Back);
    let mut possible = vec![part(select, drop_key(variant), priority_of(select))];
    possible.extend(table_part(back));
    possible.push(plain("board.action.choose_target", priority::CHOOSE_TARGET));
    let mut usable = vec![select, back];
    if let Some(best) = quick(&pick.choices).filter(|_| quick_move) {
        possible.push(quick_part(best));
        usable.push(BoardInput::Command(BoardCommand::QuickMove));
    }
    usable.extend(ALWAYS);
    let (now, shorter) = match pick.extract_index {
        Some(index) => {
            let len = piles
                .iter()
                .find(|s| s.pile == pick.source)
                .map_or(0, |s| s.cards.len());
            let depth = len.saturating_sub(usize::from(index)).max(1);
            let card_text = now::browsing(variant, piles, pick.source, depth);
            let targets_text = crate::announce::targets_text(targets);
            let full = format!("{card_text} ({targets_text})");
            (full, vec![card_text])
        }
        None => (
            now::carrying(variant, piles, pick.source, pick.count, targets),
            now::carrying_shorter(variant, piles, pick.source, pick.count, targets),
        ),
    };
    Guidance {
        now,
        shorter,
        possible,
        tail: tail(false),
        usable,
    }
}
