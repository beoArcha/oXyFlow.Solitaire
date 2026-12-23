//! Clicking the names in the windows and beside a docked one.

use serde_json::{Value, json};

use super::BridgeSession;
use super::mouse_target_tests::{SIZES, click, ids, start, step};
use super::screen_target_tests::{assert_unique, open};

fn offers(response: &Value, id: &str) -> bool {
    ids(response).iter().any(|offered| offered == id)
}

fn press(session: &mut BridgeSession, key: &str) -> Value {
    step(session, &json!({"cmd": "key", "key": key}))
}

#[test]
fn an_open_window_offers_only_its_own_buttons() {
    let (mut session, _) = open((100, 30), "klondike");

    let paused = press(&mut session, "p");
    let resumed = click(&mut session, "continue");

    assert_eq!(ids(&paused), ["continue", "restart"]);
    assert_eq!(resumed["state"]["mode"], "browsing");
    assert!(offers(&resumed, "S"));
}

#[test]
fn the_quit_question_offers_only_its_answers() {
    let (mut session, _) = open((100, 30), "menu");

    let asked = click(&mut session, "quit");
    let stayed = click(&mut session, "no");

    assert_eq!(ids(&asked), ["yes", "no"]);
    assert!(offers(&stayed, "quit"));
}

#[test]
fn a_docked_help_window_and_the_board_beside_it_are_both_offered() {
    let (mut session, _) = open((200, 60), "klondike");
    press(&mut session, "?");

    let docked = click(&mut session, "help_window.dock");
    let turned = click(&mut session, "S");
    let closed = click(&mut session, "help_window.close");

    assert_unique(&docked, "docked help");
    assert!(offers(&docked, "help_window.next") && offers(&docked, "T7"));
    assert_eq!(turned["state"]["game_stats"]["moves"], 1);
    assert!(!offers(&closed, "help_window.close") && offers(&closed, "T7"));
}

#[test]
fn the_player_window_without_sound_offers_the_volume_as_a_row_only() {
    let (mut session, _) = start("menu", (100, 30));
    click(&mut session, "settings");
    click(&mut session, "sound");

    let player = click(&mut session, "player");

    let targets = player["state"]["targets"].as_array().unwrap();
    let sound = targets.iter().find(|target| target["id"] == "sound");
    assert_eq!(sound.unwrap()["kind"], "entry");
    assert!(!offers(&player, "sound.switch"));
}

#[test]
fn every_name_in_every_window_is_unique() {
    for size in SIZES {
        for way in [
            &["settings", "sound", "player"][..],
            &["how_to_play"],
            &["help", "help_window.command_line"],
        ] {
            let (mut session, _) = open(size, "menu");
            for name in way {
                let opened = click(&mut session, name);
                assert_unique(&opened, &format!("{way:?} at {size:?}"));
            }
        }
        for key in ["?", "p", "o", "g", "v"] {
            let (mut session, _) = open(size, "klondike");
            let opened = press(&mut session, key);
            assert_unique(&opened, &format!("key {key} at {size:?}"));
        }
    }
}
