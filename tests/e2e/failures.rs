//! What a failed run leaves for the player on the terminal and in the log.

use oxysol::panic_hook::{PANIC_AT_START, TEST_PANIC_VARIABLE};

use crate::support::program::{Home, run_with_home};

#[test]
fn a_log_that_cannot_be_opened_is_reported_with_its_cause() {
    let home = Home::new();
    let file = home.path().join("file");
    std::fs::write(&file, b"").expect("a file where a folder is needed");
    let run = run_with_home(
        &file.join("home"),
        &["--lang", "en-US"],
        &[(TEST_PANIC_VARIABLE, PANIC_AT_START)],
    );
    let stderr = run.stderr();
    assert!(stderr.contains("cannot write its log file"), "{stderr}");
    assert!(stderr.contains("(os error "), "{stderr}");
}

#[cfg(unix)]
#[test]
fn a_new_window_that_cannot_be_opened_is_logged_once_as_an_error() {
    use oxysol::paths::LOG_FILE;

    let home = Home::new();
    let folder = home.path().to_string_lossy().into_owned();
    let terminal = format!("{folder}/my-terminal");
    let run = home.run_with(
        &["--new-window"],
        &[("PATH", folder.as_str()), ("TERMINAL", terminal.as_str())],
    );
    assert_eq!(run.code(), Some(2), "{}", run.stderr());
    let log = std::fs::read_to_string(home.path().join(LOG_FILE)).expect("the log of the run");
    assert_eq!(log.matches(" ERROR ").count(), 1, "{log}");
    assert!(log.contains("(os error 2)"), "{log}");
    assert!(!log.contains(&folder), "{log}");
}

/// The child gets a console of its own that is never shown, so it can enter the game mode for real
/// while both of its outputs go to one file in the order they are written. The remote session keeps
/// the sound device closed.
#[cfg(windows)]
#[test]
fn j_trm_01_a_panic_in_game_mode_leaves_the_message_after_one_restore() {
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;

    use oxysol::panic_hook::PANIC_IN_GAME;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const ENTER_ALTERNATE_SCREEN: &str = "\x1b[?1049h";
    const LEAVE_ALTERNATE_SCREEN: &str = "\x1b[?1049l";

    let home = Home::new();
    let output_path = home.path().join("terminal.txt");
    let output = std::fs::File::create(&output_path).expect("a file for the output");
    let errors = output.try_clone().expect("a second handle of the file");
    let status = home
        .command(
            &["--lang", "en-US", "--no-fullscreen"],
            &[
                (TEST_PANIC_VARIABLE, PANIC_IN_GAME),
                ("SSH_CONNECTION", "test"),
            ],
        )
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(output)
        .stderr(errors)
        .status()
        .expect("the program runs");
    assert!(!status.success(), "{status}");
    let bytes = std::fs::read(&output_path).expect("the output");
    let text = String::from_utf8_lossy(&bytes);
    assert_eq!(text.matches(ENTER_ALTERNATE_SCREEN).count(), 1, "{text:?}");
    assert_eq!(text.matches(LEAVE_ALTERNATE_SCREEN).count(), 1, "{text:?}");
    let left = text.find(LEAVE_ALTERNATE_SCREEN);
    let message = text.find("oXySol stopped unexpectedly");
    assert!(message.is_some() && left < message, "{text:?}");
}
