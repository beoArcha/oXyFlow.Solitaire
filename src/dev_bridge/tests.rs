use std::io::Cursor;

use oxysol_core::Variant;
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers};
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Clock, Input, OverlayKind, ScreenKind};

use super::input_map::{StartTarget, parse_game, parse_key_event, parse_mouse_inputs};
use super::log::DevLog;
use super::{
    BridgeError, BridgeSession, run_streams, run_with_options, stamp_log_failure, step_value,
};

fn drive(lines: &[&str]) -> Vec<serde_json::Value> {
    let input = lines.join("\n");
    let mut output = Vec::new();
    run_streams(Cursor::new(input.as_bytes()), &mut output).unwrap();
    String::from_utf8(output)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn key_mapping_handles_named_keys_chars_and_modifiers() {
    let enter = parse_key_event("Enter", &[]).unwrap();
    assert_eq!(enter.code, KeyCode::Enter);
    assert_eq!(enter.modifiers, KeyModifiers::NONE);

    let shift_tab = parse_key_event("Tab", &["shift".to_owned()]).unwrap();
    assert_eq!(shift_tab.code, KeyCode::BackTab);

    let shift_r = parse_key_event("r", &["shift".to_owned()]).unwrap();
    assert_eq!(shift_r.code, KeyCode::Char('R'));

    let upper_r = parse_key_event("R", &[]).unwrap();
    assert_eq!(upper_r, shift_r);

    let ctrl_z = parse_key_event("z", &["ctrl".to_owned()]).unwrap();
    assert_eq!(ctrl_z.code, KeyCode::Char('z'));
    assert_eq!(ctrl_z.modifiers, KeyModifiers::CONTROL);

    assert!(parse_key_event("NotAKey", &[]).is_err());
    assert!(parse_key_event("Enter", &["hyper".to_owned()]).is_err());
}

#[test]
fn mouse_mapping_splits_click_and_double_click() {
    let click = parse_mouse_inputs("click", 4, 5, &[]).unwrap();
    assert_eq!(click.len(), 2);
    assert!(matches!(click[0], Input::Mouse(_)));

    let dbl = parse_mouse_inputs("double_click", 4, 5, &[]).unwrap();
    assert_eq!(dbl.len(), 4);

    assert!(parse_mouse_inputs("triple_click", 4, 5, &[]).is_err());
}

#[test]
fn malformed_and_unknown_commands_keep_loop_alive() {
    let responses = drive(&[
        "{not valid json",
        r#"{"cmd":"snapshot"}"#,
        r#"{"cmd":"start","game":"menu"}"#,
        r#"{"cmd":"bogus"}"#,
        r#"{"cmd":"key","key":"?"}"#,
        r#"{"cmd":"quit"}"#,
    ]);
    assert_eq!(responses.len(), 6);
    assert_eq!(responses[0]["ok"], false);
    assert_eq!(responses[1]["ok"], false);
    assert_eq!(responses[2]["ok"], true);
    assert_eq!(responses[3]["ok"], false);
    assert_eq!(responses[4]["ok"], true);
    assert_eq!(
        responses[4]["state"]["active_overlay"],
        serde_json::to_value(OverlayKind::Help).unwrap()
    );
    assert_eq!(responses[5]["ok"], true);
    assert_eq!(
        responses[5]["state"]["screen"],
        serde_json::to_value(ScreenKind::MainMenu).unwrap()
    );
}

#[test]
fn eof_ends_the_loop_cleanly() {
    let responses = drive(&[r#"{"cmd":"start"}"#]);
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0]["ok"], true);
}

#[test]
fn dev_log_appends_structured_entries_and_errors_on_missing_parent() {
    let dir = tempfile::tempdir().unwrap();
    let bad_path = dir.path().join("missing").join("log.jsonl");
    assert!(matches!(
        DevLog::open(&bad_path),
        Err(BridgeError::LogOpen { .. })
    ));

    let log_path = dir.path().join("bridge.jsonl");
    let script = [
        r#"{"cmd":"start","game":"klondike","include_state":false}"#,
        r#"{"cmd":"key","key":"u"}"#,
        r#"{"cmd":"key","key":"s"}"#,
        r#"{"cmd":"key","key":"Down"}"#,
        r#"{"cmd":"bogus"}"#,
        r#"{"cmd":"quit"}"#,
    ]
    .join("\n");

    for _ in 0..2 {
        let mut log = DevLog::open(&log_path).unwrap();
        let mut out = Vec::new();
        run_with_options(
            Cursor::new(script.as_bytes()),
            &mut out,
            Some(777),
            Some(&mut log),
        )
        .unwrap();
    }

    let content = std::fs::read_to_string(&log_path).unwrap();
    let entries: Vec<serde_json::Value> = content
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let count_kind = |kind: &str| entries.iter().filter(|e| e["kind"] == kind).count();
    assert!(count_kind("command") >= 12);
    assert!(count_kind("transition") >= 4);
    assert!(count_kind("focus") >= 2);
    assert!(count_kind("move") >= 4);
    assert!(count_kind("error") >= 4);
    assert!(entries.iter().all(|e| e.get("frame_id").is_some()));
}

#[test]
fn parse_game_accepts_menu_and_every_variant_slug_and_alias() {
    assert_eq!(parse_game(None).unwrap(), StartTarget::Menu);
    assert_eq!(parse_game(Some("")).unwrap(), StartTarget::Menu);
    assert_eq!(parse_game(Some("menu")).unwrap(), StartTarget::Menu);
    assert_eq!(parse_game(Some(" MENU ")).unwrap(), StartTarget::Menu);

    for variant in Variant::ALL {
        let spec = variant.spec();
        assert_eq!(
            parse_game(Some(spec.name)).unwrap(),
            StartTarget::Game(variant),
            "{variant:?}"
        );
        for &alias in spec.aliases {
            assert_eq!(
                parse_game(Some(alias)).unwrap(),
                StartTarget::Game(variant),
                "{alias}"
            );
        }
    }

    assert!(parse_game(Some("nonexistent")).is_err());
}

#[test]
fn start_errors_list_the_valid_names_and_highcontrast_still_parses() {
    let responses = drive(&[
        r#"{"cmd":"start","game":"nope"}"#,
        r#"{"cmd":"start","theme":"nope"}"#,
        r#"{"cmd":"start","lang":"nope"}"#,
        r#"{"cmd":"start","theme":"highcontrast","game":"klondike"}"#,
    ]);
    let mut games = vec!["menu".to_owned()];
    games.extend(
        Variant::ALL
            .into_iter()
            .map(|variant| variant.spec().name.to_owned()),
    );
    let themes: Vec<String> = ThemeId::ALL
        .into_iter()
        .map(|theme| {
            serde_json::to_value(theme)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(themes.len(), ThemeId::ALL.len());
    let langs: Vec<String> = Locale::offered()
        .into_iter()
        .map(|locale| locale.id().to_owned())
        .collect();
    for (response, valid) in [
        (
            &responses[0],
            format!("valid games are: {}", games.join(", ")),
        ),
        (
            &responses[1],
            format!("valid themes are: {}", themes.join(", ")),
        ),
        (
            &responses[2],
            format!("valid languages are: {}", langs.join(", ")),
        ),
    ] {
        assert_eq!(response["ok"], false, "{response}");
        assert!(
            response["error"].as_str().unwrap().contains(&valid),
            "error must list the valid names: {response}"
        );
    }
    assert_eq!(responses[3]["ok"], true, "{}", responses[3]);
}

#[test]
fn reference_scenarios_o69_o70_o73_o84_pass_cleanly_through_bridge() {
    let responses = drive(&[
        r#"{"cmd":"start","cols":100,"rows":30,"game":"menu"}"#,
        r#"{"cmd":"key","key":"Tab","modifiers":["shift"]}"#,
        r#"{"cmd":"key","key":"?"}"#,
        r#"{"cmd":"key","key":"Tab"}"#,
        r#"{"cmd":"key","key":"Tab"}"#,
        r#"{"cmd":"key","key":"Esc"}"#,
        r#"{"cmd":"resize","cols":160,"rows":50}"#,
        r#"{"cmd":"key","key":"?"}"#,
        r#"{"cmd":"key","key":"d"}"#,
        r#"{"cmd":"key","key":"F6"}"#,
        r#"{"cmd":"start","cols":100,"rows":30,"game":"klondike","seed":12345}"#,
        r#"{"cmd":"key","key":"u"}"#,
        r#"{"cmd":"quit"}"#,
    ]);
    assert!(responses.iter().all(|r| r["ok"] == true));
    for (idx, resp) in responses.iter().enumerate() {
        let warnings = resp["warnings"].as_array().unwrap();
        assert!(
            warnings.is_empty(),
            "step {idx} produced unexpected warnings: {warnings:?}"
        );
    }
}

#[test]
fn step_value_shares_session_execution_and_error_handling_with_lines() {
    let mut session = BridgeSession::new(Some(12345));

    let start = step_value(
        &mut session,
        serde_json::json!({
            "cmd": "start",
            "game": "klondike",
            "include_text": true,
            "include_state": true
        }),
        None,
    );
    assert!(!start.stop);
    assert!(start.ran);
    assert!(start.response.ok);
    assert_eq!(start.response.frame_id, Some(0));
    assert!(start.response.text_frame.is_some());
    assert_eq!(start.response.state.unwrap().screen, ScreenKind::Board);

    let unknown = step_value(
        &mut session,
        serde_json::json!({ "cmd": "nonexistent" }),
        None,
    );
    assert!(!unknown.response.ok);
    assert!(
        unknown
            .response
            .error
            .as_deref()
            .is_some_and(|msg| msg.contains("unknown command"))
    );

    let quit = step_value(&mut session, serde_json::json!({ "cmd": "quit" }), None);
    assert!(quit.stop);
    assert!(quit.response.ok);
}

#[test]
fn stamp_log_failure_keeps_the_real_frame_and_state() {
    let mut session = BridgeSession::new(Some(12345));
    let mut outcome = step_value(
        &mut session,
        serde_json::json!({ "cmd": "start", "game": "klondike", "include_state": true }),
        None,
    );
    assert!(outcome.response.ok);
    let error = BridgeError::Io(std::io::Error::new(
        std::io::ErrorKind::StorageFull,
        "disk full",
    ));
    stamp_log_failure(&mut outcome, &error);
    assert!(!outcome.response.ok);
    assert_eq!(outcome.response.frame_id, Some(0));
    assert!(outcome.response.state.is_some());
    let message = outcome.response.error.as_deref().unwrap();
    assert!(message.contains("dev log write failed"), "{message}");
    assert!(message.contains("disk full"), "{message}");
}

#[test]
fn export_command_answers_the_same_bytes_as_the_snapshot_export() {
    use crate::snapshot::{Format, View};

    let mut session = BridgeSession::new(None);
    for line in [
        r#"{"cmd":"start","game":"klondike","seed":12345}"#,
        r#"{"cmd":"key","key":"s"}"#,
        r#"{"cmd":"tick","ms":2000}"#,
    ] {
        assert!(session.process_line(line).response.ok, "{line}");
    }
    let headless = session.headless.as_ref().unwrap();
    let frame_id = headless.frame_id();
    let board = headless.app().board();
    let elapsed = board.elapsed(headless.clock().now()).as_secs();
    let expected = crate::snapshot::export(
        board.session().unwrap(),
        View::Player,
        Format::Json,
        elapsed,
    )
    .unwrap();

    let outcome = session.process_line(r#"{"cmd":"export"}"#);
    let response = outcome.response;
    assert!(response.ok, "{:?}", response.error);
    assert_eq!(
        response.frame_id,
        Some(frame_id),
        "export advances no frame"
    );
    assert!(response.state.is_some(), "export carries the state");
    assert_eq!(response.export.as_deref(), Some(expected.as_str()));

    let full = session.process_line(r#"{"cmd":"export","view":"full","format":"toml"}"#);
    let headless = session.headless.as_ref().unwrap();
    let board = headless.app().board();
    let elapsed = board.elapsed(headless.clock().now()).as_secs();
    let expected_full =
        crate::snapshot::export(board.session().unwrap(), View::Full, Format::Toml, elapsed)
            .unwrap();
    assert_eq!(
        full.response.export.as_deref(),
        Some(expected_full.as_str())
    );
    assert_eq!(full.response.frame_id, Some(frame_id));
}

#[test]
fn export_defaults_to_the_player_view_without_hidden_cards() {
    let mut session = BridgeSession::new(None);
    assert!(
        session
            .process_line(r#"{"cmd":"start","game":"klondike","seed":12345}"#)
            .response
            .ok
    );
    let outcome = session.process_line(r#"{"cmd":"export"}"#);
    let text = outcome.response.export.unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        value["view"], "player",
        "the player view is the default: {text}"
    );
    assert!(value.get("seed").is_none(), "no seed by default: {text}");
    assert!(
        text.contains("XX"),
        "a fresh deal hides cards as XX: {text}"
    );
    assert_eq!(value["counters"]["elapsed_seconds"], 0);
}

#[test]
fn export_without_a_game_is_an_error_and_keeps_the_state() {
    let mut session = BridgeSession::new(None);
    let refused = session.process_line(r#"{"cmd":"export"}"#);
    assert!(!refused.response.ok);
    assert_eq!(refused.response.frame_id, None);
    assert!(
        refused
            .response
            .error
            .as_deref()
            .unwrap()
            .contains("no session started")
    );

    assert!(
        session
            .process_line(r#"{"cmd":"start","game":"menu"}"#)
            .response
            .ok
    );
    let outcome = session.process_line(r#"{"cmd":"export"}"#);
    assert!(!outcome.response.ok);
    assert_eq!(outcome.response.frame_id, Some(0));
    assert!(outcome.response.export.is_none());
    assert_eq!(outcome.response.state.unwrap().screen, ScreenKind::MainMenu);
    assert!(
        outcome
            .response
            .error
            .as_deref()
            .unwrap()
            .contains("no game is running to export")
    );
}
