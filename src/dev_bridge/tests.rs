use std::io::Cursor;

use oxysol_core::Variant;
use oxysol_tui::crossterm::event::{KeyCode, KeyModifiers};
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Clock, OverlayKind, ScreenKind};

use super::input_map::{StartTarget, parse_game, parse_key_event};
use super::log::DevLog;
use super::{BridgeError, BridgeSession, run_streams, run_with_options};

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
    assert_eq!(count_kind("error"), 2);
    assert!(
        entries
            .iter()
            .filter(|entry| entry["kind"] == "error")
            .all(|entry| entry["source"] == "protocol"),
        "{entries:?}"
    );
    assert!(
        entries.iter().any(|entry| entry["kind"] == "move"
            && entry["accepted"] == false
            && entry["message"] == "Nothing to undo."),
        "{entries:?}"
    );
    assert!(
        !entries
            .iter()
            .any(|entry| entry["kind"] == "error" && entry["message"] == "Nothing to undo."),
        "a refused move is a player notice, not a logged error: {entries:?}"
    );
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
fn a_start_with_sound_lists_the_pieces_and_plays_them_on_the_virtual_clock() {
    const FIRST_PIECE: &str = "Quiet Foundation";
    let to_player = [
        r#"{"cmd":"action","id":"settings"}"#,
        r#"{"cmd":"action","id":"sound"}"#,
        r#"{"cmd":"key","key":"Up"}"#,
        r#"{"cmd":"key","key":"Enter"}"#,
        r#"{"cmd":"key","key":"Enter"}"#,
        r#"{"cmd":"tick","ms":0}"#,
        r#"{"cmd":"tick","ms":5000,"include_text":true}"#,
    ];
    let last_text = |start: &str| {
        let mut commands = vec![start];
        commands.extend(to_player);
        let responses = drive(&commands);
        let last = responses.last().unwrap();
        assert_eq!(last["state"]["active_overlay"], "player");
        last["text_frame"].as_str().unwrap().to_owned()
    };
    let ready = last_text(r#"{"cmd":"start","sound":true}"#);
    assert!(ready.contains(FIRST_PIECE), "{ready}");
    assert!(ready.contains("0:05 / "), "{ready}");
    let without = last_text(r#"{"cmd":"start"}"#);
    assert!(!without.contains(FIRST_PIECE), "{without}");
    assert!(
        without.contains(&*oxysol_tui::i18n::t("settings.audio.no_device")),
        "{without}"
    );
    assert!(
        !without.contains(&*oxysol_tui::i18n::t("settings.audio.not_built")),
        "{without}"
    );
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
fn a_start_naming_a_locale_that_is_not_offered_is_refused() {
    let responses = drive(&[
        r#"{"cmd":"start","lang":"ko-KR"}"#,
        r#"{"cmd":"start","lang":"zh-TW"}"#,
        r#"{"cmd":"start","lang":"de-AT"}"#,
    ]);
    let langs: Vec<String> = Locale::offered()
        .into_iter()
        .map(|locale| locale.id().to_owned())
        .collect();
    for response in &responses[..2] {
        assert_eq!(response["ok"], false, "{response}");
        assert!(
            response["error"]
                .as_str()
                .unwrap()
                .contains(&format!("valid languages are: {}", langs.join(", "))),
            "error must list the offered languages only: {response}"
        );
    }
    assert_eq!(responses[2]["ok"], true, "{}", responses[2]);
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
    assert_eq!(
        outcome.response.state.unwrap().ui.screen,
        ScreenKind::MainMenu
    );
    assert!(
        outcome
            .response
            .error
            .as_deref()
            .unwrap()
            .contains("no game is running to export")
    );
}

#[test]
fn the_first_new_game_after_a_start_with_a_seed_deals_the_next_seed() {
    let responses = drive(&[
        r#"{"cmd":"start","game":"klondike","seed":12345}"#,
        r#"{"cmd":"key","key":"s"}"#,
        r#"{"cmd":"key","key":"n"}"#,
        r#"{"cmd":"key","key":"Left"}"#,
        r#"{"cmd":"key","key":"Enter"}"#,
        r#"{"cmd":"key","key":"s"}"#,
        r#"{"cmd":"key","key":"n"}"#,
        r#"{"cmd":"key","key":"Left"}"#,
        r#"{"cmd":"key","key":"Enter"}"#,
    ]);
    let seeds: Vec<u64> = responses
        .iter()
        .map(|response| response["state"]["game_stats"]["seed"].as_u64().unwrap())
        .collect();
    assert_eq!(seeds[0], 12345);
    assert_eq!(seeds[4], 12346, "{seeds:?}");
    assert_eq!(seeds[8], 12347, "{seeds:?}");
}

#[test]
fn a_menu_start_with_a_seed_deals_that_seed_first() {
    let responses = drive(&[
        r#"{"cmd":"start","seed":999}"#,
        r#"{"cmd":"action","id":"new_game"}"#,
        r#"{"cmd":"key","key":"Enter"}"#,
    ]);
    assert_eq!(
        responses[2]["state"]["game_stats"]["seed"],
        serde_json::json!(999),
        "{responses:?}"
    );
}

#[test]
fn statistics_and_achievements_dates_follow_the_virtual_clock_every_run() {
    let run = |target: &str| {
        let escaped = format!(r#"{{"cmd":"action","id":"{target}"}}"#);
        let responses = drive(&[
            r#"{"cmd":"start","game":"klondike","seed":1}"#,
            r#"{"cmd":"tick","ms":3661000}"#,
            r#"{"cmd":"key","key":"s"}"#,
            r#"{"cmd":"key","key":"n"}"#,
            r#"{"cmd":"key","key":"Left"}"#,
            r#"{"cmd":"key","key":"Enter"}"#,
            r#"{"cmd":"key","key":"Escape"}"#,
            escaped.as_str(),
            r#"{"cmd":"snapshot","include_text":true}"#,
        ]);
        responses.last().unwrap()["text_frame"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let first_stats = run("stats");
    let second_stats = run("stats");
    assert_eq!(first_stats, second_stats, "two runs give the same dates");
    assert!(
        first_stats.contains("1970-01-01 00:00"),
        "the first game started at the virtual epoch: {first_stats}"
    );
    assert!(
        first_stats.contains("1970-01-01 01:01"),
        "the new game started after the tick: {first_stats}"
    );
    let achievements = run("achievements");
    assert!(
        achievements.contains("1970-01-01 00:00"),
        "the first-game achievement took the virtual time of its start: {achievements}"
    );
    assert!(!achievements.contains("1970-01-01 01:01"), "{achievements}");
}

#[cfg(debug_assertions)]
#[test]
fn export_logs_no_warning_again() {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("bridge.jsonl");
    let script = [
        r#"{"cmd":"start","game":"klondike","seed":12345}"#,
        r#"{"cmd":"synthetic_trace","frames":1}"#,
        r#"{"cmd":"export"}"#,
        r#"{"cmd":"quit"}"#,
    ]
    .join("\n");
    let mut log = DevLog::open(&log_path).unwrap();
    let mut out = Vec::new();
    run_with_options(
        Cursor::new(script.as_bytes()),
        &mut out,
        None,
        Some(&mut log),
    )
    .unwrap();
    drop(log);
    let responses: Vec<serde_json::Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(responses[1]["warnings"].as_array().unwrap().len(), 1);
    assert_eq!(responses[2]["warnings"].as_array().unwrap().len(), 1);
    assert!(responses[2]["export"].is_string(), "{responses:?}");
    let content = std::fs::read_to_string(&log_path).unwrap();
    let warnings = content
        .lines()
        .filter(|line| line.contains(r#""kind":"warning""#))
        .count();
    assert_eq!(warnings, 1, "{content}");
}

#[test]
fn dev_bridge_offers_and_opens_monte_carlo_cleanly() {
    assert_eq!(
        oxysol_core::Variant::from_slug("monte_carlo"),
        Some(oxysol_core::Variant::MonteCarlo(
            oxysol_core::MonteCarloRules::Classic
        ))
    );
    let responses = drive(&[
        r#"{"cmd":"describe"}"#,
        r#"{"cmd":"start","game":"monte_carlo","seed":1,"cols":100,"rows":30}"#,
        r#"{"cmd":"start","game":"monte_carlo","seed":1,"cols":160,"rows":50}"#,
    ]);
    let games = responses[0]["offered"]["games"].as_array().unwrap();
    assert!(
        games.iter().any(|g| g.as_str() == Some("monte_carlo")),
        "offered variant must appear in describe: {games:?}"
    );
    for idx in [1, 2] {
        assert_eq!(responses[idx]["ok"], true, "{}", responses[idx]);
        assert_eq!(
            responses[idx]["warnings"].as_array().unwrap().len(),
            0,
            "layout warnings: {}",
            responses[idx]["warnings"]
        );
        let targets = responses[idx]["state"]["targets"].as_array().unwrap();
        assert!(
            targets
                .iter()
                .any(|t| t["id"].as_str() == Some("close_gaps")),
            "close_gaps button exposed as click target: {targets:?}"
        );
    }
}

#[test]
fn a_start_with_a_date_asks_about_the_season_and_one_without_does_not() {
    let responses = drive(&[
        r#"{"cmd":"start","game":"menu","date":"2026-12-07"}"#,
        r#"{"cmd":"mouse","action":"click","target":"banner.not_now","include_text":true}"#,
        r#"{"cmd":"start","game":"menu"}"#,
        r#"{"cmd":"mouse","action":"click","target":"banner.not_now","include_text":true}"#,
        r#"{"cmd":"start","game":"menu","date":"2026-02-29"}"#,
        r#"{"cmd":"quit"}"#,
    ]);
    let asks = |index: usize| responses[index].to_string().contains("y: Turn on");
    assert!(asks(1), "{}", responses[1]);
    assert!(!asks(3), "{}", responses[3]);
    assert_eq!(responses[4]["ok"], false);
    assert!(responses[4].to_string().contains("YYYY-MM-DD"));
}
