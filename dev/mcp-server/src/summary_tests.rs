//! What the short text beside a structured result keeps for a client that reads only `content`.

use serde_json::{Value, json};

use crate::summary::answer_text;

#[test]
fn answer_with_text_frame_keeps_ids_and_points_to_get_screen_and_get_state() {
    let answer = json!({
        "ok": true, "frame_id": 3, "error": Value::Null,
        "state": {
            "screen": "made-up-screen", "mode": "items", "active_overlay": Value::Null,
            "focus": { "label": "First entry", "target": "entry_0", "area": "menu" },
            "status_line": "Ready.",
            "last_error": "Cannot move there.",
            "game_stats": { "moves": 1 },
            "actions": [
                { "id": "open", "available": true },
                { "id": "resume", "available": false }
            ],
            "targets": [{ "id": "T1", "x": 1, "y": 2 }, { "id": "close", "x": 3, "y": 4 }]
        },
        "text_frame": "LONG-FRAME",
        "events": [{ "kind": "status_changed", "message": "Ready." }],
        "warnings": []
    });

    assert_eq!(
        answer_text(&answer),
        "frame: 3\nscreen: made-up-screen\nmode: items\nfocus: First entry\nstatus: Ready.\n\
         last error: Cannot move there.\ngame: {\"moves\":1}\nevents: status_changed\n\
         actions: open\ntargets: T1, close\n\
         text frame: in the structured result; get_screen returns it as text content\n\
         more: call get_state for piles, legal_moves and counters"
    );
}

#[test]
fn answer_without_text_frame_or_game_points_only_to_get_screen() {
    let answer = json!({
        "ok": true, "frame_id": 2,
        "state": {
            "screen": "made-up-menu",
            "focus": { "label": Value::Null, "target": "row_0", "area": "menu" },
            "game_stats": Value::Null,
            "actions": [{ "id": "open", "available": true }],
            "targets": [{ "id": "open", "x": 1, "y": 2 }]
        },
        "events": [],
        "warnings": []
    });

    assert_eq!(
        answer_text(&answer),
        "frame: 2\nscreen: made-up-menu\nfocus: row_0\nactions: open\ntargets: open\n\
         more: call get_screen for the text frame"
    );
}

#[test]
fn answer_without_text_frame_with_game_points_to_both_tools() {
    let answer = json!({
        "ok": true, "frame_id": 1,
        "state": {
            "screen": "made-up-board",
            "game_stats": { "moves": 1 }
        },
        "images": [{ "path": "shot.png", "format": "png", "width": 100, "height": 50 }],
        "events": [],
        "warnings": []
    });

    assert_eq!(
        answer_text(&answer),
        "frame: 1\nscreen: made-up-board\ngame: {\"moves\":1}\nimages: shot.png (100 x 50)\n\
         more: call get_screen for the text frame, get_state for piles and legal_moves"
    );
}

#[test]
fn quit_answer_omits_targets_actions_and_follow_up_hints() {
    let answer = json!({
        "ok": true, "frame_id": 4,
        "state": {
            "screen": "made-up-board",
            "game_stats": { "moves": 2 },
            "actions": [{ "id": "open", "available": true }],
            "targets": [{ "id": "T1", "x": 1, "y": 2 }]
        },
        "events": [{ "kind": "quit" }],
        "warnings": []
    });

    assert_eq!(
        answer_text(&answer),
        "frame: 4\nscreen: made-up-board\ngame: {\"moves\":2}\nevents: quit"
    );
}

#[test]
fn error_answer_keeps_full_message_and_failed_action_index() {
    let answer = json!({
        "ok": false, "frame_id": Value::Null, "error": "build failed:\nline two",
        "failed_action_index": 0, "events": [], "warnings": []
    });

    assert_eq!(
        answer_text(&answer),
        "error: build failed:\nline two\nfailed action index: 0"
    );
}

#[test]
fn warnings_keep_linter_codes_messages_and_server_text() {
    let answer = json!({
        "ok": true,
        "warnings": [
            { "code": "MADE_UP", "message": "two cells", "rect": {} },
            "the game is gone"
        ]
    });

    assert_eq!(
        answer_text(&answer),
        "warnings: MADE_UP: two cells, the game is gone"
    );
}

#[test]
fn logs_show_one_labelled_line_per_entry_and_handle_empty_list() {
    let answer = json!({
        "ok": true, "count": 2, "events": [], "warnings": [],
        "logs": [
            { "frame_id": 1, "error": Value::Null, "events": [], "warnings": [] },
            { "frame_id": Value::Null, "error": "refused", "events": [{ "kind": "quit" }],
              "warnings": [{ "code": "MADE_UP" }] }
        ]
    });

    assert_eq!(
        answer_text(&answer),
        "logs: 2\nframe 1: ok\nframe none: error: refused, quit, warning: MADE_UP"
    );
    assert_eq!(answer_text(&json!({ "ok": true, "logs": [] })), "logs: 0");
}

#[test]
fn empty_answer_falls_back_to_ok() {
    assert_eq!(answer_text(&json!({ "ok": true })), "ok");
}
