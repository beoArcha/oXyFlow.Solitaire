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

#[test]
fn win_state_is_named_with_frame_and_done_flag() {
    let animating = json!({
        "ok": true,
        "frame_id": 2,
        "state": {
            "screen": "board",
            "active_overlay": "win",
            "win": { "id": "snowman_bow", "frame": 3, "frames": 19, "done": false }
        },
        "events": [],
        "warnings": []
    });
    assert!(
        answer_text(&animating).contains("win: snowman_bow (frame 3/19)"),
        "{}",
        answer_text(&animating)
    );

    let finished = json!({
        "ok": true,
        "frame_id": 3,
        "state": {
            "screen": "board",
            "active_overlay": "win",
            "win": { "id": "snowman_bow", "frame": 18, "frames": 19, "done": true }
        },
        "events": [],
        "warnings": []
    });
    assert!(
        answer_text(&finished).contains("win: snowman_bow (frame 18/19, done)"),
        "{}",
        answer_text(&finished)
    );
}

#[test]
fn list_names_summary_prints_wins_and_other_kinds() {
    let answer = json!({
        "ok": true,
        "frame_id": Value::Null,
        "events": [],
        "warnings": [],
        "wins": [{
            "id": "drum_roll_1",
            "family": "drum_roll",
            "title": "Steady drum roll",
            "frames": 20,
            "duration_ms": 3800
        }],
        "games": ["menu", "klondike_one"],
        "themes": ["dark"],
        "langs": ["en-US"],
        "options": [{ "name": "golf_wrap", "type": "bool", "games": ["golf"] }]
    });
    let text = answer_text(&answer);
    assert!(
        text.contains("wins: 1\n  drum_roll_1 (drum_roll, 20 frames, 3800 ms): Steady drum roll"),
        "{text}"
    );
    assert!(text.contains("games: menu, klondike_one"), "{text}");
    assert!(text.contains("themes: dark"), "{text}");
    assert!(text.contains("langs: en-US"), "{text}");
    assert!(text.contains("options: golf_wrap (bool)"), "{text}");

    let empty_wins = json!({ "ok": true, "wins": [] });
    assert_eq!(answer_text(&empty_wins), "wins: 0");
}

#[test]
fn win_text_reports_piece_position_and_no_sound() {
    let playing = json!({
        "ok": true,
        "frame_id": 2,
        "state": {
            "screen": "board",
            "active_overlay": "win",
            "win": {
                "id": "paper_lanterns",
                "frame": 3,
                "frames": 19,
                "done": false,
                "sound": true,
                "piece": {
                    "id": "paper_lanterns",
                    "title": "Paper Lanterns over Still Water",
                    "length_ms": 14400,
                    "position_ms": 600,
                    "playing": true
                }
            }
        }
    });
    assert!(
        answer_text(&playing)
            .contains("win: paper_lanterns (frame 3/19, piece paper_lanterns 600/14400 ms)"),
        "{}",
        answer_text(&playing)
    );

    let stopped = json!({
        "ok": true,
        "frame_id": 3,
        "state": {
            "screen": "board",
            "active_overlay": "win",
            "win": {
                "id": "paper_lanterns",
                "frame": 18,
                "frames": 19,
                "done": true,
                "sound": true,
                "piece": {
                    "id": "paper_lanterns",
                    "title": "Paper Lanterns over Still Water",
                    "length_ms": 14400,
                    "position_ms": 2000,
                    "playing": false
                }
            }
        }
    });
    assert!(
        answer_text(&stopped).contains(
            "win: paper_lanterns (frame 18/19, done, piece paper_lanterns 2000/14400 ms, stopped)"
        ),
        "{}",
        answer_text(&stopped)
    );

    let silent = json!({
        "ok": true,
        "frame_id": 1,
        "state": {
            "screen": "board",
            "active_overlay": "win",
            "win": {
                "id": "paper_lanterns",
                "frame": 0,
                "frames": 19,
                "done": false,
                "sound": false,
                "piece": Value::Null
            }
        }
    });
    assert!(
        answer_text(&silent).contains("win: paper_lanterns (frame 0/19, no sound)"),
        "{}",
        answer_text(&silent)
    );
}

#[test]
fn win_timeline_summary_prints_last_frame_and_at_moment() {
    let answer = json!({
        "ok": true,
        "win_timeline": {
            "id": "paper_lanterns",
            "title": "Paper Lanterns over Still Water",
            "frame_count": 19,
            "animation_duration_ms": 3600,
            "music_length_ms": 14400,
            "tempo": 150,
            "time": { "numerator": 6, "denominator": 8 },
            "last_frame": {
                "frame": 18,
                "section": "main_1",
                "bar": 4,
                "beat": 1,
                "parts": ["lead", "bass"],
                "music_done": false
            },
            "at": {
                "ms": 2600,
                "frame": 13,
                "section": "intro",
                "bar": 3,
                "beat": 2,
                "parts": ["brass"],
                "music_done": false
            }
        }
    });
    let text = answer_text(&answer);
    assert!(
        text.contains("win timeline: paper_lanterns (Paper Lanterns over Still Water) - 19 frames / 3600 ms, music 14400 ms (150 BPM, 6/8)"),
        "{text}"
    );
    assert!(
        text.contains("last frame: frame 18, section main_1, bar 4, beat 1, parts: lead, bass"),
        "{text}"
    );
    assert!(
        text.contains("at 2600 ms: frame 13, section intro, bar 3, beat 2, parts: brass"),
        "{text}"
    );
}
