//! The Sound tab of Settings, by keys and by mouse: the switches and levels, what blocks what, the
//! typed level, the samples and a game without a sound output.

use oxysol_tui::audio::{ChannelSettings, MusicGenre, SoundSample};
use oxysol_tui::crossterm::event::{KeyCode, MouseButton, MouseEventKind};
use oxysol_tui::{AudioStatus, Settings, SoundCue};
use tempfile::TempDir;

use crate::support::board::{assert_hidden, assert_shown, folder, returning};
use crate::support::harness::{Harness, MINIMUM_SIZE, Setup};
use crate::support::help;
use crate::support::play::Hand;
use crate::support::settings::{
    active_tab, click_row, focus_row, focused_row, ink, labels, muted, open_settings, row_cell,
    row_line, show_tab, value,
};
use crate::support::sound::library;

const ROWS: [&str; 16] = [
    "Maximum volume",
    "Sound style",
    "Game music",
    "Menu music",
    "Jazz",
    "Pop",
    "Electro",
    "Calm",
    "Winter holidays",
    "Carnival",
    "Valentine's Day",
    "Fades on a win",
    "Win music",
    "Effects",
    "Win celebration",
    "Player window",
];

const CHANNELS: [&str; 5] = [
    "Maximum volume",
    "Game music",
    "Menu music",
    "Win music",
    "Effects",
];

/// The rows that Game music (and Menu music for genres) block while off.
const UNDER_MUSIC: [&str; 8] = [
    "Jazz",
    "Pop",
    "Electro",
    "Calm",
    "Winter holidays",
    "Carnival",
    "Valentine's Day",
    "Fades on a win",
];

/// The rows that never depend on Maximum volume.
const FREE_OF_SOUND: [&str; 3] = ["Maximum volume", "Win celebration", "Player window"];

const LEVEL: u8 = 40;

/// How long the sample of a music piece plays.
const MUSIC_SAMPLE_SECONDS: u64 = 10;

/// The columns at the right end of the list, which stands in the middle, for the listen buttons.
const BUTTON_COLUMNS: u16 = 3;

const NO_DEVICE: &str = "Sound is unavailable: no working audio device was found.";

const LISTEN: &str = "[♪]";
const STOP: &str = "[■]";

/// The Sound tab with Music on, over the pieces of the game.
fn sound_tab(folder: &TempDir, change: impl FnOnce(&mut Settings)) -> Harness {
    with_output(folder, AudioStatus::Ready, change)
}

fn with_output(
    folder: &TempDir,
    audio_status: AudioStatus,
    change: impl FnOnce(&mut Settings),
) -> Harness {
    let mut h = Setup {
        audio_status,
        pieces: library(),
        ..returning(|settings| {
            settings.audio.game_music.enabled = true;
            change(settings);
        })
    }
    .open(folder.path());
    open_settings(&mut h, "Sound");
    h
}

fn at_level(settings: &mut Settings) {
    let audio = &mut settings.audio;
    audio.master = LEVEL;
    for channel in [
        &mut audio.game_music,
        &mut audio.menu_music,
        &mut audio.win_music,
        &mut audio.effects,
    ] {
        channel.level = LEVEL;
    }
}

fn channel(settings: &Settings, label: &str) -> ChannelSettings {
    let audio = &settings.audio;
    match label {
        "Maximum volume" => audio.sound(),
        "Game music" => audio.game_music,
        "Menu music" => audio.menu_music,
        "Win music" => audio.win_music,
        _ => audio.effects,
    }
}

/// Asserts that the row `label` is `enabled` at `level`, on the screen and in the database.
fn assert_channel(h: &mut Harness, label: &str, enabled: bool, level: u8) {
    let expected = ChannelSettings { enabled, level };
    assert_eq!(channel(&h.saved_settings(), label), expected, "{label}");
    assert_eq!(value(h, label), if enabled { "On" } else { "Off" });
    let line = row_line(h, label);
    assert!(line.contains(&format!("{level}%")), "{line}");
}

/// The rows whose value stands in parentheses, which are the muted ones.
fn blocked(h: &mut Harness) -> Vec<&'static str> {
    let is_blocked = |label: &&str| {
        let blocked = value(h, label).starts_with('(');
        assert_eq!(ink(h, label) == muted(), blocked, "{label}");
        blocked
    };
    ROWS.into_iter().filter(is_blocked).collect()
}

fn needs_output(label: &str) -> bool {
    !["Win celebration", "Player window"].contains(&label)
}

fn refusals(h: &Harness, mark: usize) -> usize {
    let cues = h.cues_since(mark);
    cues.iter()
        .filter(|cue| **cue == SoundCue::MenuUnavailable)
        .count()
}

#[test]
fn j_set_08_the_tab_lists_its_rows_and_down_reaches_each() {
    let folder = folder();
    let mut h = sound_tab(&folder, |_| {});
    assert_eq!(labels(&mut h), ROWS);
    for label in ROWS {
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        h.press(KeyCode::Down);
    }
    assert_eq!(focused_row(&mut h).as_deref(), Some(ROWS[0]));
}

#[test]
fn j_set_08_a_switch_keeps_the_level_of_its_row() {
    let switches: [fn(&mut Harness, &str); 3] = [
        |h, label| {
            focus_row(h, label);
            h.press(KeyCode::Enter);
        },
        |h, label| {
            focus_row(h, label);
            h.type_char(' ');
        },
        |h, label| {
            let cell = row_cell(h, label, 'O');
            h.click(cell.0, cell.1);
        },
    ];
    for (label, switch) in CHANNELS.into_iter().zip(switches.into_iter().cycle()) {
        let folder = folder();
        let mut h = sound_tab(&folder, at_level);
        click_row(&mut h, label);
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        assert_channel(&mut h, label, true, LEVEL);
        switch(&mut h, label);
        assert_channel(&mut h, label, false, LEVEL);
        assert!(row_line(&mut h, label).contains("[░░░"));
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        switch(&mut h, label);
        assert_channel(&mut h, label, true, LEVEL);
        assert!(row_line(&mut h, label).contains("[▬▬▬"));
    }
}

#[test]
fn j_set_08_the_keys_step_a_level_by_five_and_to_both_ends() {
    for label in CHANNELS {
        let folder = folder();
        let mut h = sound_tab(&folder, at_level);
        focus_row(&mut h, label);
        for (key, level) in [
            (KeyCode::Right, 45),
            (KeyCode::Left, 40),
            (KeyCode::Left, 35),
        ] {
            h.press(key);
            assert_channel(&mut h, label, true, level);
        }
        h.press(KeyCode::Home);
        assert_eq!(focused_row(&mut h).as_deref(), Some(ROWS[0]));
        h.press(KeyCode::End);
        assert_eq!(focused_row(&mut h).as_deref(), Some(ROWS[ROWS.len() - 1]));
        focus_row(&mut h, label);
        h.press(KeyCode::Enter);
        assert_channel(&mut h, label, false, 35);
        h.press(KeyCode::Left);
        assert_channel(&mut h, label, false, 35);
        h.press(KeyCode::Right);
        assert_channel(&mut h, label, true, 35);
    }
}

#[test]
fn j_set_08_a_click_and_a_drag_on_the_track_set_the_level() {
    let folder = folder();
    let mut h = sound_tab(&folder, |settings| {
        at_level(settings);
        settings.audio.effects.enabled = false;
    });
    let left = MouseButton::Left;
    for label in CHANNELS {
        let (bracket, row) = row_cell(&mut h, label, '[');
        let start = bracket + 1;
        h.click(start + 10, row);
        assert_channel(&mut h, label, true, 50);
        h.mouse(MouseEventKind::Down(left), (start + 2, row));
        assert_channel(&mut h, label, true, 10);
        h.mouse(MouseEventKind::Drag(left), (start + 15, row));
        assert_channel(&mut h, label, true, 75);
        h.mouse(MouseEventKind::Up(left), (start + 15, row));
        h.mouse(MouseEventKind::Drag(left), (start + 5, row));
        assert_channel(&mut h, label, true, 75);
    }
}

#[test]
fn j_set_08_sound_off_blocks_all_but_the_celebration_and_the_player() {
    let folder = folder();
    let mut h = sound_tab(&folder, |_| {});
    assert_eq!(blocked(&mut h), [""; 0]);
    h.press(KeyCode::Enter);
    let mut dependent = ROWS.to_vec();
    dependent.retain(|label| !FREE_OF_SOUND.contains(label));
    assert_eq!(blocked(&mut h), dependent);
    for label in FREE_OF_SOUND {
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        h.press(KeyCode::Down);
    }
    let settings = h.saved_settings();
    for label in dependent {
        focus_row(&mut h, "Win celebration");
        click_row(&mut h, label);
        assert_eq!(
            focused_row(&mut h).as_deref(),
            Some("Maximum volume"),
            "{label}"
        );
    }
    assert_eq!(h.saved_settings(), settings);
}

#[test]
fn j_set_08_music_off_blocks_the_rows_under_it() {
    let folder = folder();
    let mut h = sound_tab(&folder, |settings| {
        settings.audio.menu_music.enabled = false
    });
    focus_row(&mut h, "Game music");
    h.press(KeyCode::Enter);
    assert_eq!(blocked(&mut h), UNDER_MUSIC);
    h.press(KeyCode::Down);
    assert_eq!(focused_row(&mut h).as_deref(), Some("Menu music"));
    h.press(KeyCode::Up);
    assert_eq!(focused_row(&mut h).as_deref(), Some("Game music"));
    let settings = h.saved_settings();
    for label in UNDER_MUSIC {
        focus_row(&mut h, "Player window");
        click_row(&mut h, label);
        assert_eq!(
            focused_row(&mut h).as_deref(),
            Some("Game music"),
            "{label}"
        );
    }
    assert_eq!(h.saved_settings(), settings);
}

#[test]
fn j_set_08_the_last_genre_stays_on() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = sound_tab(&folder, |_| {});
        let toggle = |h: &mut Harness, label: &str| match hand {
            Hand::Keys => {
                focus_row(h, label);
                h.press(KeyCode::Enter);
            }
            Hand::Mouse => {
                let cell = row_cell(h, label, 'O');
                h.click(cell.0, cell.1);
            }
        };
        for label in ["Jazz", "Pop", "Electro"] {
            toggle(&mut h, label);
            assert_eq!(value(&mut h, label), "Off");
        }
        assert_hidden(&mut h, "At least one genre must stay on.");
        focus_row(&mut h, "Calm");
        let mark = h.cue_count();
        toggle(&mut h, "Calm");
        assert_shown(&mut h, "At least one genre must stay on.");
        assert_eq!(value(&mut h, "Calm"), "On");
        assert_eq!(refusals(&h, mark), 1);
        toggle(&mut h, "Winter holidays");
        assert_hidden(&mut h, "At least one genre must stay on.");
        toggle(&mut h, "Calm");
        toggle(&mut h, "Carnival");
        assert_eq!(value(&mut h, "Carnival"), "On");
        toggle(&mut h, "Winter holidays");
        assert_eq!(value(&mut h, "Winter holidays"), "Off");
        focus_row(&mut h, "Carnival");
        let mark = h.cue_count();
        toggle(&mut h, "Carnival");
        assert_shown(&mut h, "At least one genre must stay on.");
        assert_eq!(value(&mut h, "Carnival"), "On");
        assert_eq!(refusals(&h, mark), 1);
        let genres = h.saved_settings().audio.genres;
        let left = MusicGenre::ALL.map(|genre| genres.contains(genre));
        assert_eq!(left, [false, false, false, false, false, true, false]);
    }
}

#[test]
fn j_set_08_valentine_toggles_by_keyboard_and_mouse() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = sound_tab(&folder, |_| {});
        assert_eq!(value(&mut h, "Valentine's Day"), "Off");
        let toggle = |h: &mut Harness, label: &str| match hand {
            Hand::Keys => {
                focus_row(h, label);
                h.press(KeyCode::Enter);
            }
            Hand::Mouse => {
                let cell = row_cell(h, label, 'O');
                h.click(cell.0, cell.1);
            }
        };
        toggle(&mut h, "Valentine's Day");
        assert_eq!(value(&mut h, "Valentine's Day"), "On");
        assert!(h.saved_settings().audio.genres.valentine);
        toggle(&mut h, "Valentine's Day");
        assert_eq!(value(&mut h, "Valentine's Day"), "Off");
        assert!(!h.saved_settings().audio.genres.valentine);
    }
}

#[test]
fn j_set_08_carnival_toggles_by_keyboard_and_mouse() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = sound_tab(&folder, |_| {});
        assert_eq!(value(&mut h, "Carnival"), "Off");
        let toggle = |h: &mut Harness, label: &str| match hand {
            Hand::Keys => {
                focus_row(h, label);
                h.press(KeyCode::Enter);
            }
            Hand::Mouse => {
                let cell = row_cell(h, label, 'O');
                h.click(cell.0, cell.1);
            }
        };
        toggle(&mut h, "Carnival");
        assert_eq!(value(&mut h, "Carnival"), "On");
        assert!(h.saved_settings().audio.genres.carnival);
        toggle(&mut h, "Carnival");
        assert_eq!(value(&mut h, "Carnival"), "Off");
        assert!(!h.saved_settings().audio.genres.carnival);
    }
}

#[test]
fn j_set_08_menu_music_fade_and_celebration_step_and_are_saved() {
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = sound_tab(&folder, |_| {});
        focus_row(&mut h, "Menu music");
        if matches!(hand, Hand::Keys) {
            h.press(KeyCode::Enter);
        } else {
            let cell = row_cell(&mut h, "Menu music", 'O');
            h.click(cell.0, cell.1);
        }
        assert_eq!(value(&mut h, "Menu music"), "Off");
        hand.step(&mut h, "Fades on a win", true);
        assert_eq!(value(&mut h, "Fades on a win"), "Off");
        hand.step(&mut h, "Win celebration", true);
        assert_eq!(value(&mut h, "Win celebration"), "Drum roll");
        hand.step(&mut h, "Win celebration", false);
        assert_eq!(value(&mut h, "Win celebration"), "Random");
        hand.step(&mut h, "Win celebration", false);
        assert_eq!(value(&mut h, "Win celebration"), "Carnival");
        assert!(h.saved_settings().celebrations.carnival);
        hand.step(&mut h, "Win celebration", false);
        assert_eq!(value(&mut h, "Win celebration"), "Winter holidays");
        assert!(h.saved_settings().celebrations.winter_holidays);
        hand.step(&mut h, "Win celebration", false);
        assert_eq!(value(&mut h, "Win celebration"), "Trumpets");
        let saved = h.saved_settings();
        assert!(!saved.audio.menu_music.enabled);
        assert!(!saved.audio.fades_on_win);
        assert!(saved.celebrations.trumpets && !saved.celebrations.drum_roll);
    }
}

#[test]
fn j_set_08_t_takes_the_next_timbre_from_every_row_of_this_tab_only() {
    let folder = folder();
    let mut h = sound_tab(&folder, |_| {});
    let timbres = [("Retro", "retro"), ("Soft", "default")];
    for (label, (name, id)) in ROWS.into_iter().zip(timbres.into_iter().cycle()) {
        focus_row(&mut h, label);
        h.type_char('t');
        assert_eq!(value(&mut h, "Sound style"), name, "{label}");
        assert_eq!(h.saved_settings().sound_style, id);
        let given = h.sound().settings.clone();
        assert_eq!(given.expect("the output is configured").style, id);
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
    }
    let settings = h.saved_settings();
    for tab in ["Gameplay", "Rules", "System", "Popular", "Cards", "Display"] {
        show_tab(&mut h, tab);
        let screen = h.text();
        h.type_char('t');
        assert_eq!(h.text(), screen);
        assert_eq!(active_tab(&mut h), tab);
    }
    assert_eq!(h.saved_settings(), settings);
}

#[test]
fn j_set_08_the_help_lists_the_key_of_the_timbre_under_settings() {
    let folder = folder();
    let mut h = sound_tab(&folder, |_| {});
    h.type_char('?');
    let above = usize::from(help::window(&mut h).y);
    let listed: Vec<String> = h.lines().into_iter().skip(above).collect();
    let place = |text: &str| {
        let mut rows = listed.iter().enumerate();
        rows.find_map(|(row, line)| Some((line.find(text)?, row)))
            .expect("the window lists it")
    };
    let key = place("t          Next sound style");
    let group = place("Settings   ");
    let next_group = place("App   ");
    assert!(group.1 < key.1 && key.1 < next_group.1);
    assert!(group.0 == key.0 && key.0 == next_group.0);
}

#[test]
fn j_set_09_a_typed_number_sets_the_exact_level() {
    let folder = folder();
    let mut h = sound_tab(&folder, at_level);
    for label in CHANNELS {
        focus_row(&mut h, label);
        for (typed, level) in [("42", 42), ("100", 100), ("0", 0)] {
            h.press(KeyCode::Enter);
            assert_eq!(value(&mut h, label), "Off");
            typed.chars().for_each(|digit| h.type_char(digit));
            assert!(row_line(&mut h, label).contains(&format!("[{typed}_]")));
            assert_eq!(value(&mut h, label), "Off");
            h.press(KeyCode::Enter);
            assert_channel(&mut h, label, true, level);
        }
    }
}

#[test]
fn j_set_09_a_wrong_number_stays_in_the_field_until_it_is_corrected() {
    const ERROR: &str = "Enter a whole number from 0 to 100.";
    let folder = folder();
    let mut h = sound_tab(&folder, at_level);
    focus_row(&mut h, "Game music");
    for wrong in ["999", "101", "1t"] {
        wrong.chars().for_each(|typed| h.type_char(typed));
        assert_hidden(&mut h, ERROR);
        h.press(KeyCode::Enter);
        assert_shown(&mut h, ERROR);
        assert!(row_line(&mut h, "Game music").contains(&format!("[{wrong}_]")));
        h.press(KeyCode::Esc);
        assert_hidden(&mut h, ERROR);
        assert_channel(&mut h, "Game music", true, LEVEL);
    }
    assert_eq!(value(&mut h, "Sound style"), "Soft");
    "999".chars().for_each(|typed| h.type_char(typed));
    h.press(KeyCode::Enter);
    h.press(KeyCode::Backspace);
    assert_hidden(&mut h, ERROR);
    h.press(KeyCode::Enter);
    assert_channel(&mut h, "Game music", true, 99);
}

#[test]
fn j_set_09_a_click_on_the_percentage_opens_the_field() {
    for label in CHANNELS {
        let folder = folder();
        let mut h = sound_tab(&folder, at_level);
        let cell = row_cell(&mut h, label, '%');
        h.click(cell.0, cell.1);
        assert!(row_line(&mut h, label).contains("[40_]"));
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        h.press(KeyCode::Backspace);
        h.type_char('3');
        h.press(KeyCode::Enter);
        assert_channel(&mut h, label, true, 43);
    }
    let folder = folder();
    let mut h = sound_tab(&folder, at_level);
    let cell = row_cell(&mut h, "Game music", '%');
    h.click(cell.0, cell.1);
    h.type_char('1');
    click_row(&mut h, "Player window");
    assert_eq!(focused_row(&mut h).as_deref(), Some("Player window"));
    assert_channel(&mut h, "Game music", true, 40);
}

/// Starts or stops the sample of the row `label`.
fn listen(hand: Hand, h: &mut Harness, label: &str) {
    if hand == Hand::Keys {
        focus_row(h, label);
        h.type_char('p');
        return;
    }
    let line = row_line(h, label);
    let sign = if line.contains(STOP) { '■' } else { '♪' };
    let cell = row_cell(h, label, sign);
    h.click(cell.0, cell.1);
}

#[test]
fn j_set_10_a_row_plays_its_sample_and_names_the_piece() {
    let samples = [
        ("Sound style", None),
        ("Game music", Some("Blue Tableau (Jazz, 1 of 5)")),
        ("Jazz", Some("Blue Tableau (Jazz, 1 of 5)")),
        (
            "Winter holidays",
            Some("Wśród nocnej ciszy (Winter holidays, 1 of 10)"),
        ),
        ("Carnival", Some("Jackfruit Samba (Carnival, 1 of 10)")),
        (
            "Valentine's Day",
            Some("Third Window from the Left (Valentine's Day, 1 of 1)"),
        ),
        ("Fades on a win", Some("Blue Tableau (Jazz, 1 of 5)")),
        ("Win celebration", Some("Full Table (Drum roll, 1 of 2)")),
    ];
    for hand in Hand::BOTH {
        let folder = folder();
        let mut h = sound_tab(&folder, |_| {});
        let settings = h.saved_settings();
        for (label, piece) in samples {
            assert!(row_line(&mut h, label).contains(LISTEN), "{label}");
            listen(hand, &mut h, label);
            assert!(h.sound().is_playing(), "{label}");
            assert_eq!(focused_row(&mut h).as_deref(), Some(label));
            assert!(row_line(&mut h, label).contains(STOP));
            assert_shown(&mut h, "p: Stop");
            match piece {
                Some(piece) => assert_shown(&mut h, &format!("Playing: {piece}")),
                None => assert_hidden(&mut h, "Playing:"),
            }
            h.advance_secs(1);
            assert!(h.sound().is_playing());
            listen(hand, &mut h, label);
            assert!(!h.sound().is_playing());
            assert!(row_line(&mut h, label).contains(LISTEN));
            assert_hidden(&mut h, "Playing:");
            assert_shown(&mut h, "p: Listen");
        }
        assert_eq!(h.saved_settings(), settings);
        let asked = h.sound().samples.clone();
        assert!(matches!(
            asked[..],
            [
                SoundSample::Overall,
                SoundSample::Music(_),
                SoundSample::Genre(MusicGenre::Jazz),
                SoundSample::Genre(MusicGenre::Holiday),
                SoundSample::Genre(MusicGenre::Carnival),
                SoundSample::Genre(MusicGenre::Valentine),
                SoundSample::FadeOnWin { .. },
                SoundSample::Win(_)
            ]
        ));
    }
}

#[test]
fn j_set_10_a_sample_ends_with_its_row_its_tab_its_level_and_by_itself() {
    let ends: [fn(&mut Harness); 7] = [
        |h| h.press(KeyCode::Up),
        |h| h.click_on("Gameplay"),
        |h| h.press(KeyCode::Tab),
        |h| h.press(KeyCode::Esc),
        |h| h.press(KeyCode::Home),
        |h| h.type_char('?'),
        |h| {
            h.advance_secs(1);
            h.advance_secs(MUSIC_SAMPLE_SECONDS - 1);
            assert!(h.sound().is_playing());
            h.advance_secs(1);
        },
    ];
    for end in ends {
        let folder = folder();
        let mut h = sound_tab(&folder, |_| {});
        listen(Hand::Keys, &mut h, "Game music");
        assert!(h.sound().is_playing());
        end(&mut h);
        assert!(!h.sound().is_playing());
        assert_hidden(&mut h, "Playing:");
    }
}

#[test]
fn j_set_10_another_button_changes_the_sample_and_a_level_does_not_stop_it() {
    let folder = folder();
    let mut h = sound_tab(&folder, |_| {});
    listen(Hand::Mouse, &mut h, "Game music");
    h.press(KeyCode::Left);
    assert!(h.sound().is_playing());
    listen(Hand::Mouse, &mut h, "Jazz");
    assert_shown(&mut h, "Playing: Blue Tableau");
    assert!(row_line(&mut h, "Game music").contains(LISTEN));
    assert!(row_line(&mut h, "Jazz").contains(STOP));
    assert_eq!(h.sound().samples.len(), 2);
}

#[test]
fn j_set_10_a_row_without_a_sample_or_a_level_refuses() {
    let folder = folder();
    let mut h = sound_tab(&folder, |settings| settings.audio.win_music.level = 0);
    for label in [
        "Maximum volume",
        "Menu music",
        "Win music",
        "Effects",
        "Player window",
    ] {
        assert!(!row_line(&mut h, label).contains(LISTEN), "{label}");
        let mark = h.cue_count();
        listen(Hand::Keys, &mut h, label);
        assert_eq!(refusals(&h, mark), 1, "{label}");
    }
    focus_row(&mut h, "Win celebration");
    assert!(!row_line(&mut h, "Win celebration").contains(LISTEN));
    assert_shown(&mut h, "Volume is 0%: raise the level to listen.");
    let mark = h.cue_count();
    h.type_char('p');
    assert_eq!(refusals(&h, mark), 1);
    focus_row(&mut h, "Maximum volume");
    h.press(KeyCode::Enter);
    assert_hidden(&mut h, LISTEN);
    for label in FREE_OF_SOUND {
        focus_row(&mut h, label);
        assert_shown(&mut h, "Sound is off: switch it on to listen.");
        let mark = h.cue_count();
        h.type_char('p');
        assert_eq!(refusals(&h, mark), 1, "{label}");
    }
    assert!(h.sound().samples.is_empty());
}

#[test]
fn j_set_11_without_an_output_the_rows_say_so_and_why() {
    for (status, reason) in [
        (AudioStatus::NoDevice, NO_DEVICE),
        (
            AudioStatus::RemoteSession,
            "Sound is unavailable: this is a remote session.",
        ),
        (
            AudioStatus::NotBuilt,
            "Sound is not included in this build.",
        ),
    ] {
        let folder = folder();
        let mut h = with_output(&folder, status, |_| {});
        assert_hidden(&mut h, LISTEN);
        assert_shown(&mut h, reason);
        h.press(KeyCode::Up);
        for label in ROWS {
            let line = row_line(&mut h, label);
            assert!(!line.contains("(unavailable)"), "{line}");
            assert_eq!(ink(&mut h, label) == muted(), needs_output(label), "{line}");
        }
        assert_eq!(h.text().matches(reason).count(), 1);
    }
}

#[test]
fn j_set_11_without_an_output_nothing_changes_or_plays() {
    let folder = folder();
    let mut h = with_output(&folder, AudioStatus::NoDevice, |_| {});
    let settings = h.saved_settings();
    let (left, _) = h.find("► Maximum volume ..").expect("the focus is there");
    let right = MINIMUM_SIZE.0 - left;
    for label in ROWS {
        let (_, row) = h.find(&format!("{label} ..")).expect("the row shows");
        assert_eq!(focused_row(&mut h).as_deref(), Some(label));
        assert_shown(&mut h, NO_DEVICE);
        h.type_char('p');
        if needs_output(label) {
            [KeyCode::Right, KeyCode::Enter]
                .into_iter()
                .for_each(|key| h.press(key));
            for column in [left + 2]
                .into_iter()
                .chain(right - BUTTON_COLUMNS - 1..right)
            {
                h.click(column, row);
            }
        }
        h.press(KeyCode::Down);
    }
    for label in CHANNELS {
        let (bracket, row) = row_cell(&mut h, label, '[');
        h.click(bracket + 5, row);
    }
    assert_eq!(h.saved_settings(), settings);
    assert!(h.sound().samples.is_empty());
}
