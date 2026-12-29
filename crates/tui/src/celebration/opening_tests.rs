use std::collections::HashSet;

use super::dialog_tests::{low_vision, show};
use super::fireworks::FIREWORKS;
use super::{CelebrationFrame, CelebrationId, spec};
use crate::audio::AudioStatus;
use crate::i18n::{self, Locale};
use crate::settings::Settings;

const MIDDLE: usize = 4;
/// The celebrations whose opening gives way to the fireworks they share.
const WITH_FIREWORKS: [CelebrationId; 4] = [
    CelebrationId::DrumRoll1,
    CelebrationId::DrumRoll2,
    CelebrationId::Trumpets1,
    CelebrationId::Trumpets2,
];

fn opening(id: CelebrationId) -> &'static [CelebrationFrame] {
    let frames = spec(id).frames;
    &frames[..frames.len() - FIREWORKS.len()]
}

fn snapshot(id: CelebrationId, settings: &Settings) -> String {
    i18n::set_locale(Locale::EnUs);
    let shown = show(
        id,
        spec(id).frames,
        MIDDLE,
        settings,
        true,
        AudioStatus::Ready,
    );
    format!("\n{}\n", shown.rows().join("\n"))
}

#[test]
fn every_classic_celebration_goes_from_its_opening_to_the_fireworks() {
    for id in WITH_FIREWORKS {
        assert!(opening(id).len() > MIDDLE, "{id:?}");
        assert!(spec(id).frames.ends_with(&FIREWORKS), "{id:?}");
    }
}

#[test]
fn the_four_openings_share_no_frame() {
    let openings = WITH_FIREWORKS.map(opening).concat();
    let unicode: HashSet<_> = openings.iter().map(|frame| frame.unicode).collect();
    let ascii: HashSet<_> = openings.iter().map(|frame| frame.ascii).collect();
    assert_eq!(unicode.len(), openings.len());
    assert_eq!(ascii.len(), openings.len());
}

#[test]
fn full_table_opening_at_100_by_30() {
    assert_eq!(
        snapshot(CelebrationId::DrumRoll1, &Settings::default()),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                        ───•            /                          ║
║                                      •/                           ║
║                         ╔═══════════════╗                         ║
║                     ( ( ║\/\/\/\/\/\/\/\║ ) )                     ║
║              ○  ○       ╚═══════════════╝       ○  ○              ║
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
fn last_card_home_opening_at_100_by_30() {
    assert_eq!(
        snapshot(CelebrationId::DrumRoll2, &Settings::default()),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║                                       │►                          ║
║                                       │                           ║
║                   ○        ○        ○ │        /▀▀▀\              ║
║                   │─▓     (│)       │─┘        │■ ■│              ║
║                  / \      / \      / \         │ █ │              ║
║                        Grand cymbal crash                         ║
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
fn kings_in_order_opening_at_100_by_30() {
    assert_eq!(
        snapshot(CelebrationId::Trumpets1, &Settings::default()),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║              •══════◄                  ♪ ♪  ►══════•              ║
║                 ▀▀                             ▀▀                 ║
║                      │\▲/│ │\▲/│                                  ║
║                      │ ♠ │ │ ♥ │                                  ║
║                      └───┘ └───┘                                  ║
║                       Royal trumpet salute                        ║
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
fn royal_finish_opening_at_100_by_30() {
    assert_eq!(
        snapshot(CelebrationId::Trumpets2, &Settings::default()),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║              •═══◄ ♪ ♪                       │■ ■                 ║
║                 •═══◄ ♪ ♪                    │ ■                  ║
║                   ○  /▬       ○  /▬          │                    ║
║                ~▄▄█▄▄/     ~▄▄█▄▄/           │                    ║
║                 /   \        \ /             │                    ║
║                          Bright fanfare                           ║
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
fn opening_in_low_vision_mode() {
    assert_eq!(
        snapshot(CelebrationId::Trumpets1, &low_vision()),
        r"
╔ You won ══════════════════════════════════════════════════════════╗
║                        The game is solved.                        ║
║              •══════◄                  ♪ ♪  ►══════•              ║
║                 ▀▀                             ▀▀                 ║
║                      │\▲/│ │\▲/│                                  ║
║                      │ ♠ │ │ ♥ │                                  ║
║                      └───┘ └───┘                                  ║
║                       Royal trumpet salute                        ║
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
