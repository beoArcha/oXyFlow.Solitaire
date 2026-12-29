use super::CelebrationId;
use super::dialog_tests::{LAST, low_vision, show};
use super::fireworks::FIREWORKS;
use crate::audio::AudioStatus;
use crate::i18n::{self, Locale};
use crate::settings::Settings;

const MIDDLE: usize = 5;

fn snapshot(index: usize, settings: &Settings, unicode: bool) -> String {
    i18n::set_locale(Locale::EnUs);
    let shown = show(
        CelebrationId::DrumRoll1,
        &FIREWORKS,
        index,
        settings,
        unicode,
        AudioStatus::Ready,
    );
    format!("\n{}\n", shown.rows().join("\n"))
}

#[test]
fn middle_frame_at_100_by_30() {
    assert_eq!(
        snapshot(MIDDLE, &Settings::default(), true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                                                                   ║
║                                            \ │ /                  ║
║               ·         ·                 ── * ──                 ║
║              ·  ·  ·  ·  ·                 / │ \                  ║
║               •  ·   ·  •                                         ║
║                         Steady drum roll                          ║
║                            Time: 1:15                             ║
║                             Moves: 0                              ║
║                  Best time for Klondike, Draw 1!                  ║
║                Fewest moves for Klondike, Draw 1!                 ║
║                                                                   ║
║   Win music  On   [▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬] 100%                    ║
║             [ x: Mute now ]  [ Shift+X: Mute always ]             ║
║                           [ Esc: Skip ]                           ║
║        Left/Right: Choose   Enter: New game   +/-: Volume         ║
║                                                                   ║
║               ► New game ◄  [ Same seed ]  [ Menu ]               ║
╚═══════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn final_frame_at_100_by_30() {
    assert_eq!(
        snapshot(LAST, &Settings::default(), true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                  \ │ /   ·  \   │   /  ·   \ │ /                  ║
║                ─── * ───  •   \ │ /   •  ─── * ───                ║
║                  / │ \  ·  ──── * ────  ·  / │ \                  ║
║                •   ·   •  •   / │ \   •  •   ·   •                ║
║                 ·     ·  ·  /   │   \  ·  ·     ·                 ║
║                         Steady drum roll                          ║
║                            Time: 1:15                             ║
║                             Moves: 0                              ║
║                  Best time for Klondike, Draw 1!                  ║
║                Fewest moves for Klondike, Draw 1!                 ║
║                                                                   ║
║   Win music  On   [▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬] 100%                    ║
║             [ x: Mute now ]  [ Shift+X: Mute always ]             ║
║                                                                   ║
║  Left/Right: Choose   Enter: New game   +/-: Volume   Esc: Close  ║
║                                                                   ║
║               ► New game ◄  [ Same seed ]  [ Menu ]               ║
╚═══════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn final_ascii_frame_at_100_by_30() {
    assert_eq!(
        snapshot(LAST, &Settings::default(), false),
        r"
+ You won ----------------------------------------------------------+
|                        The game is solved.                        |
|                  \ | /   .  \   |   /  .   \ | /                  |
|                --- * ---  o   \ | /   o  --- * ---                |
|                  / | \  .  ---- * ----  .  / | \                  |
|                o   .   o  o   / | \   o  o   .   o                |
|                 .     .  .  /   |   \  .  .     .                 |
|                         Steady drum roll                          |
|                            Time: 1:15                             |
|                             Moves: 0                              |
|                  Best time for Klondike, Draw 1!                  |
|                Fewest moves for Klondike, Draw 1!                 |
|                                                                   |
|   Win music  On   [#####################] 100%                    |
|             [ x: Mute now ]  [ Shift+X: Mute always ]             |
|                                                                   |
|  Left/Right: Choose   Enter: New game   +/-: Volume   Esc: Close  |
|                                                                   |
|               > New game <  [ Same seed ]  [ Menu ]               |
+-------------------------------------------------------------------+
"
    );
}

#[test]
fn middle_frame_in_low_vision_mode() {
    assert_eq!(
        snapshot(MIDDLE, &low_vision(), true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                                                                   ║
║                                            \ │ /                  ║
║               ·         ·                 ── * ──                 ║
║              ·  ·  ·  ·  ·                 / │ \                  ║
║               •  ·   ·  •                                         ║
║                         Steady drum roll                          ║
║                            Time: 1:15                             ║
║                             Moves: 0                              ║
║                  Best time for Klondike, Draw 1!                  ║
║                Fewest moves for Klondike, Draw 1!                 ║
║                                                                   ║
║   Win music  On   [▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬] 100%                    ║
║             [ x: Mute now ]  [ Shift+X: Mute always ]             ║
║                           [ Esc: Skip ]                           ║
║        Left/Right: Choose   Enter: New game   +/-: Volume         ║
║                                                                   ║
║             ► New game ◄    [ Same seed ]    [ Menu ]             ║
╚═══════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn final_frame_in_low_vision_mode() {
    assert_eq!(
        snapshot(LAST, &low_vision(), true),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                  \ │ /   ·  \   │   /  ·   \ │ /                  ║
║                ─── * ───  •   \ │ /   •  ─── * ───                ║
║                  / │ \  ·  ──── * ────  ·  / │ \                  ║
║                •   ·   •  •   / │ \   •  •   ·   •                ║
║                 ·     ·  ·  /   │   \  ·  ·     ·                 ║
║                         Steady drum roll                          ║
║                            Time: 1:15                             ║
║                             Moves: 0                              ║
║                  Best time for Klondike, Draw 1!                  ║
║                Fewest moves for Klondike, Draw 1!                 ║
║                                                                   ║
║   Win music  On   [▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬] 100%                    ║
║             [ x: Mute now ]  [ Shift+X: Mute always ]             ║
║                                                                   ║
║  Left/Right: Choose   Enter: New game   +/-: Volume   Esc: Close  ║
║                                                                   ║
║             ► New game ◄    [ Same seed ]    [ Menu ]             ║
╚═══════════════════════════════════════════════════════════════════╝
"
    );
}
