//! Clicking the names of the menus and the screens.

use serde_json::{Value, json};

use super::BridgeSession;
use super::mouse_target_tests::{SIZES, click, ids, step};

pub(super) fn open((cols, rows): (u16, u16), game: &str) -> (BridgeSession, Value) {
    let mut session = BridgeSession::new(None);
    let command = json!({
        "cmd": "start", "game": game, "seed": 12345, "cols": cols, "rows": rows, "sound": true
    });
    let started = step(&mut session, &command);
    (session, started)
}

fn target<'a>(response: &'a Value, id: &str) -> &'a Value {
    let targets = response["state"]["targets"].as_array().unwrap();
    let found = targets.iter().find(|target| target["id"] == id);
    found.unwrap_or_else(|| panic!("no `{id}` in {targets:?}"))
}

pub(super) fn assert_unique(response: &Value, place: &str) {
    let mut names = ids(response);
    let count = names.len();
    assert_ne!(count, 0, "nothing to click: {place}");
    names.sort();
    names.dedup();
    assert_eq!(names.len(), count, "{place}: {names:?}");
}

fn master(session: &BridgeSession) -> u8 {
    let headless = session.headless.as_ref().unwrap();
    headless.app().settings().audio.master
}

#[test]
fn a_settings_tab_is_opened_by_name() {
    for size in SIZES {
        let (mut session, _) = open(size, "menu");

        let settings = click(&mut session, "settings");
        let gameplay = click(&mut session, "gameplay");

        assert_eq!(settings["state"]["mode"], "popular", "{size:?}");
        assert_eq!(target(&settings, "gameplay")["kind"], "tab");
        assert_eq!(gameplay["state"]["screen"], "settings", "{size:?}");
        assert_eq!(gameplay["state"]["mode"], "gameplay", "{size:?}");
    }
}

#[test]
fn a_volume_slider_is_set_by_name() {
    for size in SIZES {
        let (mut session, _) = open(size, "menu");
        click(&mut session, "settings");
        let sound = click(&mut session, "sound");
        let slider = target(&sound, "master");
        assert_eq!(slider["kind"], "slider", "{size:?}");
        let row = slider["y"].clone();

        step(
            &mut session,
            &json!({"cmd": "mouse", "action": "drag", "from": "master", "to_x": 0, "to_y": row}),
        );
        let silent = master(&session);
        click(&mut session, "master");
        let middle = master(&session);

        assert_eq!(silent, 0, "{size:?}");
        assert!((40..=60).contains(&middle), "{size:?}: {middle}");
    }
}

#[test]
fn the_typing_page_of_a_seed_offers_its_key_line_and_its_buttons() {
    let (mut session, _) = open((100, 30), "menu");
    click(&mut session, "new_game_from_seed");
    click(&mut session, "klondike_one");

    let typing = click(&mut session, "type_seed");

    assert_eq!(
        ids(&typing),
        [
            "footer.focus_next",
            "footer.select",
            "footer.help",
            "continue",
            "back"
        ]
    );
}

/// Each way opens a screen by the names a player would click, from the main menu.
const WAYS: [&[&str]; 14] = [
    &["language.open"],
    &["settings"],
    &["settings", "display"],
    &["settings", "cards"],
    &["settings", "sound"],
    &["settings", "gameplay"],
    &["settings", "rules"],
    &["settings", "system"],
    &["stats"],
    &["achievements"],
    &["new_game"],
    &["new_game_from_seed", "klondike_one"],
    &["new_game_from_seed", "klondike_one", "type_seed"],
    &["new_game_from_seed", "klondike_one", "levels"],
];

#[test]
fn every_name_on_every_screen_is_unique() {
    for size in SIZES {
        for way in WAYS {
            let (mut session, started) = open(size, "menu");
            assert_unique(&started, "menu");
            for name in way {
                let opened = click(&mut session, name);
                assert_unique(&opened, &format!("{way:?} at {size:?}"));
            }
        }
    }
}
