//! Playing and clicking by the names the state lists.

use serde_json::{Value, json};

use super::BridgeSession;

pub(super) const SIZES: [(u16, u16); 2] = [(100, 30), (200, 60)];

fn run(session: &mut BridgeSession, command: &Value) -> Value {
    let response = session.process_line(&command.to_string()).response;
    serde_json::to_value(response).unwrap()
}

pub(super) fn step(session: &mut BridgeSession, command: &Value) -> Value {
    let response = run(session, command);
    assert_eq!(response["ok"], true, "{command}: {response}");
    response
}

pub(super) fn start(game: &str, (cols, rows): (u16, u16)) -> (BridgeSession, Value) {
    let mut session = BridgeSession::new(None);
    let command = json!({"cmd": "start", "game": game, "seed": 12345, "cols": cols, "rows": rows});
    let started = step(&mut session, &command);
    (session, started)
}

pub(super) fn click(session: &mut BridgeSession, target: &str) -> Value {
    step(
        session,
        &json!({"cmd": "mouse", "action": "click", "target": target}),
    )
}

pub(super) fn ids(response: &Value) -> Vec<String> {
    let targets = response["state"]["targets"].as_array().unwrap();
    targets
        .iter()
        .map(|target| target["id"].as_str().unwrap().to_owned())
        .collect()
}

fn error_of(session: &mut BridgeSession, command: &Value) -> String {
    let response = run(session, command);
    assert_eq!(response["ok"], false, "{command}: {response}");
    response["error"].as_str().unwrap().to_owned()
}

fn export(session: &mut BridgeSession) -> Value {
    let response = step(session, &json!({"cmd": "export"}));
    serde_json::from_str(response["export"].as_str().unwrap()).unwrap()
}

fn cards_of(session: &mut BridgeSession, pile: &str) -> Vec<Value> {
    let export = export(session);
    let piles = export["piles"].as_array().unwrap();
    let found = piles.iter().find(|entry| entry["code"] == pile).unwrap();
    found["cards"].as_array().cloned().unwrap_or_default()
}

#[test]
fn a_klondike_move_is_played_by_name() {
    for size in SIZES {
        let (mut session, _) = start("klondike", size);

        let moved = step(
            &mut session,
            &json!({"cmd": "mouse", "action": "drag", "from": "TC", "to": "T7"}),
        );

        assert_eq!(moved["state"]["game_stats"]["moves"], 1, "{size:?}");
        let column = cards_of(&mut session, "T7");
        assert!(column.ends_with(&[json!("JD"), json!("TC")]), "{column:?}");
    }
}

#[test]
fn a_move_by_two_clicks_and_a_turn_of_the_stock_are_played_by_name() {
    let (mut session, _) = start("klondike", (120, 40));

    click(&mut session, "T3");
    let moved = click(&mut session, "JD");
    let turned = click(&mut session, "S");

    assert_eq!(moved["state"]["game_stats"]["moves"], 1);
    assert_eq!(turned["state"]["game_stats"]["moves"], 2);
    assert_eq!(cards_of(&mut session, "W").len(), 1);
}

#[test]
fn a_covered_card_is_clicked_on_the_part_that_shows() {
    for size in SIZES {
        let (mut session, _) = start("klondike", size);
        step(&mut session, &json!({"cmd": "play", "code": "T3-T7"}));

        let clicked = click(&mut session, "JD");

        let focus = &clicked["state"]["focus"];
        assert_eq!(focus["target"], "tableau_6", "{size:?}");
        let status = clicked["state"]["status_line"].as_str().unwrap();
        assert!(status.contains("jack of diamonds"), "{size:?}: {status}");
    }
}

#[test]
fn one_end_of_a_drag_can_be_a_name_and_the_other_a_cell() {
    let (mut session, started) = start("klondike", (120, 40));
    let targets = started["state"]["targets"].as_array().unwrap();
    let column = targets.iter().find(|target| target["id"] == "T7").unwrap();

    let moved = step(
        &mut session,
        &json!({"cmd": "mouse", "action": "drag", "from": "T3", "to_x": column["x"], "to_y": column["y"]}),
    );

    assert_eq!(moved["state"]["game_stats"]["moves"], 1);
}

#[test]
fn every_name_on_every_board_is_unique_and_names_no_hidden_card() {
    let games = step(&mut BridgeSession::new(None), &json!({"cmd": "describe"}));
    for game in games["offered"]["games"].as_array().unwrap() {
        for size in SIZES {
            let (_, started) = start(game.as_str().unwrap(), size);

            let mut names = ids(&started);

            let count = names.len();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), count, "{game} at {size:?}: {names:?}");
            assert!(!names.iter().any(|name| name.starts_with("XX")), "{game}");
        }
    }
}

#[test]
fn a_window_over_the_board_hides_its_targets() {
    let (mut session, _) = start("klondike", (100, 30));

    let paused = step(&mut session, &json!({"cmd": "key", "key": "p"}));
    let refused = error_of(
        &mut session,
        &json!({"cmd": "mouse", "action": "click", "target": "S"}),
    );

    assert!(!ids(&paused).contains(&"S".to_owned()), "{paused}");
    assert!(refused.starts_with("unknown target `S`"), "{refused}");
}

#[test]
fn only_the_top_card_of_the_waste_is_named() {
    for size in SIZES {
        let (mut session, _) = start("klondike_three", size);

        let turned = click(&mut session, "S");

        let waste = cards_of(&mut session, "W");
        let (top, buried) = waste.split_last().unwrap();
        let names = ids(&turned);
        assert_eq!(buried.len(), 2, "{size:?}");
        assert!(names.iter().any(|name| top == name), "{size:?}: {names:?}");
        for card in buried {
            assert!(!names.iter().any(|name| card == name), "{size:?}: {card}");
        }
    }
}

#[test]
fn an_unknown_target_lists_the_targets_and_draws_nothing() {
    let (mut session, started) = start("klondike", (120, 40));

    let error = error_of(
        &mut session,
        &json!({"cmd": "mouse", "action": "click", "target": "T9"}),
    );

    let valid = ids(&started).join(", ");
    assert_eq!(
        error,
        format!("unknown target `T9`; the targets are: {valid}")
    );
    assert_eq!(session.frame_id(), Some(0));
}

#[test]
fn a_place_given_twice_or_not_at_all_is_refused() {
    let (mut session, _) = start("klondike", (120, 40));
    let both = "give either `target` or `x` and `y`, not both";
    let neither = "the mouse needs a place: `target`, or `x` and `y`";
    for (fields, expected) in [
        (
            json!({"action": "click", "target": "S", "x": 1, "y": 1}),
            both,
        ),
        (json!({"action": "click", "target": "S", "y": 1}), both),
        (json!({"action": "click"}), neither),
        (
            json!({"action": "triple_click"}),
            "unknown mouse action `triple_click`",
        ),
        (json!({"action": "click", "x": 1}), neither),
        (
            json!({"action": "drag", "from": "T3", "to": "T7", "to_x": 1, "to_y": 1}),
            "give either `to` or `to_x` and `to_y`, not both",
        ),
        (
            json!({"action": "drag", "from": "T3"}),
            "the mouse needs a place: `to`, or `to_x` and `to_y`",
        ),
        (
            json!({"action": "drag", "target": "T3", "to": "T7"}),
            "`drag` takes `from` and `to`, not `target`",
        ),
        (
            json!({"action": "click", "from": "T3"}),
            "`from` is only for the mouse actions `drag`",
        ),
    ] {
        let mut command = fields;
        command["cmd"] = json!("mouse");

        let error = error_of(&mut session, &command);

        assert_eq!(error, expected, "{command}");
    }
    assert_eq!(session.frame_id(), Some(0));
}
