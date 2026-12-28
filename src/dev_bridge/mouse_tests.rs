use oxysol_tui::Input;
use oxysol_tui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use serde_json::{Value, json};

use super::BridgeSession;
use super::mouse::{MouseArgs, held_after, mouse_inputs};

const SIZE: (u16, u16) = (120, 40);
const PICKED: &str = "carrying";

fn args(action: &str, x: u16, y: u16) -> MouseArgs {
    MouseArgs {
        action: action.to_owned(),
        x: Some(x),
        y: Some(y),
        ..MouseArgs::default()
    }
}

fn events(inputs: &[Input]) -> Vec<(MouseEventKind, u16, u16)> {
    inputs
        .iter()
        .filter_map(|input| match input {
            Input::Mouse(MouseEvent {
                kind, column, row, ..
            }) => Some((*kind, *column, *row)),
            _ => None,
        })
        .collect()
}

#[test]
fn clicks_are_presses_and_releases_and_the_wheel_is_one_event() {
    let count = |action| {
        mouse_inputs(&args(action, 4, 5), None, SIZE, &Vec::new)
            .unwrap()
            .len()
    };
    assert_eq!(count("click"), 2);
    assert_eq!(count("double_click"), 4);
    assert_eq!(count("scroll_up"), 1);
    assert_eq!(count("scroll_down"), 1);
    assert!(mouse_inputs(&args("triple_click", 4, 5), None, SIZE, &Vec::new).is_err());
}

#[test]
fn a_held_button_turns_a_move_into_its_drag_until_it_is_released() {
    let mut down = args("down", 1, 1);
    down.button = Some("middle".to_owned());
    let inputs = mouse_inputs(&down, None, SIZE, &Vec::new).unwrap();
    let held = held_after(&inputs, None);
    assert_eq!(held, Some(MouseButton::Middle));

    let moved = mouse_inputs(&args("move", 2, 1), held, SIZE, &Vec::new).unwrap();
    assert_eq!(
        events(&moved),
        [(MouseEventKind::Drag(MouseButton::Middle), 2, 1)]
    );

    let right = mouse_inputs(&args("right_click", 2, 1), held, SIZE, &Vec::new).unwrap();
    assert_eq!(held_after(&right, held), None);

    let left_up = mouse_inputs(&args("up", 2, 1), held, SIZE, &Vec::new).unwrap();
    assert_eq!(held_after(&left_up, held), held);
}

#[test]
fn a_drag_passes_through_every_cell_of_the_line() {
    let mut drag = args("drag", 5, 3);
    drag.to_x = Some(1);
    drag.to_y = Some(5);
    let button = MouseButton::Left;
    assert_eq!(
        events(&mouse_inputs(&drag, None, SIZE, &Vec::new).unwrap()),
        [
            (MouseEventKind::Down(button), 5, 3),
            (MouseEventKind::Drag(button), 4, 4),
            (MouseEventKind::Drag(button), 3, 4),
            (MouseEventKind::Drag(button), 2, 5),
            (MouseEventKind::Drag(button), 1, 5),
            (MouseEventKind::Up(button), 1, 5),
        ]
    );
}

fn run(session: &mut BridgeSession, command: Value) -> (bool, Value) {
    let response = session.process_line(&command.to_string()).response;
    let ok = response.ok;
    (ok, serde_json::to_value(response).unwrap())
}

fn step(session: &mut BridgeSession, command: Value) -> Value {
    let (ok, response) = run(session, command);
    assert!(ok, "{response}");
    response
}

fn start(game: &str, cols: u16, rows: u16) -> BridgeSession {
    let mut session = BridgeSession::new(None);
    step(
        &mut session,
        json!({"cmd": "start", "game": game, "seed": 12345, "cols": cols, "rows": rows, "sound": true}),
    );
    session
}

fn mouse(session: &mut BridgeSession, action: &str, x: u16, y: u16) -> Value {
    step(
        session,
        json!({"cmd": "mouse", "action": action, "x": x, "y": y}),
    )
}

fn screen(session: &BridgeSession) -> String {
    session.headless.as_ref().unwrap().text_frame()
}

fn open_sound_settings(cols: u16, rows: u16) -> BridgeSession {
    let mut session = start("menu", cols, rows);
    step(&mut session, json!({"cmd": "action", "id": "settings"}));
    step(&mut session, json!({"cmd": "action", "id": "sound"}));
    session
}

/// The column and row of the first cell of `text` that holds `symbol`, searching lines that hold
/// `label`.
fn cell_of(text: &str, label: &str, symbol: char) -> (u16, u16) {
    let (row, line) = text
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(label) && line.contains(symbol))
        .unwrap_or_else(|| panic!("no `{symbol}` beside `{label}`:\n{text}"));
    let column = line.chars().position(|c| c == symbol).unwrap();
    (column.try_into().unwrap(), row.try_into().unwrap())
}

#[test]
fn a_drag_moves_the_volume_slider() {
    let mut session = open_sound_settings(130, 40);
    let text = screen(&session);
    let (open, row) = cell_of(&text, "► Maximum volume", '[');
    let (close, _) = cell_of(&text, "► Maximum volume", ']');
    let master = |session: &BridgeSession| {
        let headless = session.headless.as_ref().unwrap();
        headless.app().settings().audio.master
    };

    step(
        &mut session,
        json!({"cmd": "mouse", "action": "drag", "x": close - 1, "y": row, "to_x": open + 1, "to_y": row}),
    );
    assert_eq!(master(&session), 0);
    mouse(&mut session, "down", open + 1, row);
    mouse(&mut session, "move", close - 1, row);
    mouse(&mut session, "up", close - 1, row);
    assert_eq!(master(&session), 100);
    mouse(&mut session, "move", open + 1, row);
    assert_eq!(master(&session), 100, "a move after the release is no drag");
}

#[test]
fn a_drag_moves_a_scroll_bar() {
    let mut session = start("menu", 100, 30);
    step(&mut session, json!({"cmd": "action", "id": "new_game"}));
    let before = screen(&session);
    let (column, top) = cell_of(&before, "", '█');
    let bottom = before
        .lines()
        .enumerate()
        .filter(|(_, line)| matches!(line.chars().nth(column.into()), Some('█' | '░')))
        .map(|(row, _)| row)
        .last()
        .unwrap();

    step(
        &mut session,
        json!({"cmd": "mouse", "action": "drag", "x": column, "y": top, "to_x": column, "to_y": bottom}),
    );
    let after = screen(&session);
    let (_, thumb) = cell_of(&after, "", '█');
    assert!(thumb > top, "{after}");
}

#[test]
fn the_wheel_zooms_the_board() {
    let mut session = start("klondike", 200, 60);
    let wheel = |session: &mut BridgeSession, action: &str| {
        step(
            session,
            json!({"cmd": "mouse", "action": action, "x": 100, "y": 30, "modifiers": ["ctrl"]}),
        );
        screen(session)
    };
    let before = screen(&session);
    let smaller = wheel(&mut session, "scroll_down");
    assert_ne!(before, smaller);
    let larger = wheel(&mut session, "scroll_up");
    assert_ne!(smaller, larger);
}

#[test]
fn a_right_press_and_release_cancel_a_pick() {
    let mut session = start("klondike", 120, 40);
    let (x, y) = (0..40)
        .flat_map(|y| (0..120).step_by(3).map(move |x| (x, y)))
        .find(|&(x, y)| mouse(&mut session, "click", x, y)["state"]["mode"] == PICKED)
        .expect("a card can be picked");

    step(
        &mut session,
        json!({"cmd": "mouse", "action": "down", "button": "right", "x": x, "y": y}),
    );
    let released = step(
        &mut session,
        json!({"cmd": "mouse", "action": "up", "button": "right", "x": x, "y": y}),
    );
    assert_eq!(released["state"]["mode"], "browsing");
}

#[test]
fn a_refused_mouse_command_changes_nothing_and_a_new_start_releases_the_button() {
    let mut session = start("menu", 120, 40);
    mouse(&mut session, "down", 1, 1);
    let frame = session.frame_id();
    for refused in [
        json!({"cmd": "mouse", "action": "up", "button": "thumb", "x": 1, "y": 1}),
        json!({"cmd": "mouse", "action": "click", "button": "right", "x": 1, "y": 1}),
        json!({"cmd": "mouse", "action": "move", "x": 1, "y": 1, "to_x": 2, "to_y": 1}),
        json!({"cmd": "mouse", "action": "drag", "x": 1, "y": 1}),
        json!({"cmd": "mouse", "action": "drag", "x": 1, "y": 1, "to_x": 120, "to_y": 1}),
    ] {
        let (ok, response) = run(&mut session, refused.clone());
        assert!(!ok, "{refused}: {response}");
    }
    assert_eq!(session.frame_id(), frame);
    assert_eq!(session.held, Some(MouseButton::Left));

    step(&mut session, json!({"cmd": "start", "game": "menu"}));
    assert_eq!(session.held, None);
}
