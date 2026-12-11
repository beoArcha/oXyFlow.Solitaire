//! Semantic state-transition events between two UI snapshots of the bridge.

use oxysol_tui::UiSnapshot;

use super::protocol::BridgeEvent;

/// Computes semantic state-transition events between two snapshots.
pub(super) fn diff_events(before: &UiSnapshot, after: &UiSnapshot) -> Vec<BridgeEvent> {
    let mut events = Vec::new();
    if before.screen != after.screen {
        events.push(BridgeEvent::ScreenChanged {
            from: before.screen,
            to: after.screen,
        });
    }
    if before.mode != after.mode {
        events.push(BridgeEvent::ModeChanged {
            from: before.mode.clone(),
            to: after.mode.clone(),
        });
    }
    if before.active_overlay != after.active_overlay {
        events.push(BridgeEvent::OverlayChanged {
            from: before.active_overlay,
            to: after.active_overlay,
        });
    }
    if before.focus != after.focus {
        events.push(BridgeEvent::FocusChanged {
            from: before.focus.clone(),
            to: after.focus.clone(),
        });
    }
    if before.hover != after.hover {
        events.push(BridgeEvent::HoverChanged {
            from: before.hover,
            to: after.hover,
        });
    }
    push_game_events(before, after, &mut events);
    if after.last_error != before.last_error
        && let Some(message) = &after.last_error
    {
        events.push(BridgeEvent::MoveRejected {
            message: message.clone(),
        });
    }
    if after.status_line != before.status_line
        && let Some(message) = &after.status_line
    {
        events.push(BridgeEvent::StatusChanged {
            message: message.clone(),
        });
    }
    events
}

fn push_game_events(before: &UiSnapshot, after: &UiSnapshot, events: &mut Vec<BridgeEvent>) {
    let Some(after_stats) = after.game_stats else {
        return;
    };
    let prev_moves = before.game_stats.map_or(0, |stats| stats.moves);
    let prev_won = before.game_stats.is_some_and(|stats| stats.won);
    if before.game_stats.is_some() && after_stats.moves != prev_moves {
        events.push(BridgeEvent::MoveApplied {
            moves: after_stats.moves,
        });
    }
    if !prev_won && after_stats.won {
        events.push(BridgeEvent::GameWon);
    }
}
