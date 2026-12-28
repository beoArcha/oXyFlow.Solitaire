//! The counters of the stock: how often the waste was recycled into the stock, which pass of a limited number
//! the game is in, how many row deals are left. Read from [`StockStatus`]; games without a stock return `None`.

use oxysol_core::{MerciState, Move, PileRef, RedealStatus, Session, StockKind, StockStatus};

use super::moves_reasons::pile_len;
use crate::i18n::tf;

/// The text of the stock counter for `status`; `stock_len` tells an empty stock from one that
/// still has cards, because "no passes left" only matters once the last pass is used up.
pub(super) fn stock_text_of(status: &StockStatus, stock_len: usize) -> String {
    if let Some(deals) = status.deals_left {
        return tf("board.counter.deals_left", &[("count", &deals.to_string())]);
    }
    let Some(left) = status.recycles_left else {
        return tf(
            "board.counter.recycled",
            &[("count", &status.recycles.to_string())],
        );
    };
    let pass = (status.recycles + 1).to_string();
    let total = (status.recycles + left + 1).to_string();
    let params = [("pass", pass.as_str()), ("total", total.as_str())];
    match (left, stock_len) {
        (0, 0) => tf("board.counter.no_passes", &params),
        (0, _) => tf("board.counter.last_pass", &params),
        _ => tf("board.counter.pass", &params),
    }
}

/// The stock counter of a running game, `None` for a game without a stock or a one-pass grid
/// refill stock where a pass counter has no meaning.
pub(super) fn stock_text(session: &Session) -> Option<String> {
    if session.variant().spec().stock == StockKind::RefillGrid {
        return None;
    }
    let status = session.game().stock_status()?;
    Some(stock_text_of(&status, pile_len(session, PileRef::Stock)))
}

/// The redeal counter of a running game (plus optional merci state), `None` without redeals.
pub(super) fn redeal_text(session: &Session) -> Option<String> {
    let status = session.game().redeal_status()?;
    Some(redeal_text_of(&status))
}

/// Formatted redeal counter and optional merci state for `status`.
pub(super) fn redeal_text_of(status: &RedealStatus) -> String {
    let base = tf(
        "board.counter.redeals_left",
        &[("count", &status.redeals_left.to_string())],
    );
    let Some(merci) = status.merci else {
        return base;
    };
    let merci_key = match merci {
        MerciState::Locked => "board.counter.merci_locked",
        MerciState::Available => "board.counter.merci_available",
        MerciState::Used => "board.counter.merci_used",
    };
    format!("{base} · {}", crate::i18n::t(merci_key))
}

/// Whether an empty stock can be turned over again: the engine lists [`Move::Stock`] as legal then,
/// and only then (the waste has cards and a pass is left). A one-pass grid refill never recycles
/// its stock, even when closing remaining gaps is still legal.
pub(super) fn can_recycle(session: &Session) -> bool {
    session.variant().spec().stock != StockKind::RefillGrid
        && pile_len(session, PileRef::Stock) == 0
        && session.legal_moves().contains(&Move::Stock)
}
