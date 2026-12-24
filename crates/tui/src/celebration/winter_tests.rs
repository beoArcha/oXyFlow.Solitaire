use super::dialog_tests::{low_vision, show};
use super::{CelebrationId, FRAME_STEP, frame_at, spec};
use crate::audio::AudioStatus;
use crate::i18n::{self, Locale};
use crate::settings::Settings;
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, Token};

/// The bell of the clock rings.
const MIDNIGHT: usize = 6;

fn snapshot(id: CelebrationId, index: usize, settings: &Settings, unicode: bool) -> String {
    i18n::set_locale(Locale::EnUs);
    let frames = spec(id).frames;
    let shown = show(id, frames, index, settings, unicode, AudioStatus::Ready);
    format!("\n{}\n", shown.rows().join("\n"))
}

#[test]
fn the_clock_strikes_after_twelve_tenths_of_a_second() {
    let frames = spec(CelebrationId::FireworksEve).frames;
    let hand_up = |index: usize| frames[index].unicode[2].contains("║  │  ║");
    assert_eq!(
        (0..frames.len()).find(|index| hand_up(*index)),
        Some(MIDNIGHT)
    );
    assert!((MIDNIGHT..frames.len()).all(hand_up));
    let strike = FRAME_STEP * 6;
    assert_eq!(strike.as_millis(), 1_200);
    assert_eq!(frame_at(frames.len(), strike, false), (MIDNIGHT, false));
}

#[test]
fn only_the_sky_of_fireworks_eve_changes() {
    let frames = spec(CelebrationId::FireworksEve).frames;
    for frame in frames {
        assert_eq!(frame.unicode[5..], frames[0].unicode[5..]);
        assert_eq!(frame.ascii[5..], frames[0].ascii[5..]);
    }
}

#[test]
fn fireworks_eve_colors_the_sky_the_tower_and_the_houses_apart() {
    i18n::set_locale(Locale::EnUs);
    let id = CelebrationId::FireworksEve;
    for settings in [Settings::default(), low_vision()] {
        let frames = spec(id).frames;
        let last = frames.len() - 1;
        let shown = show(id, frames, last, &settings, true, AudioStatus::Ready);
        let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR))
            .with_low_vision(settings.low_vision);
        assert_eq!(shown.color_of("─── * ───"), theme.color(Token::Accent));
        assert_eq!(shown.color_of("╔═════╗"), theme.color(Token::Text));
        assert_eq!(shown.color_of("│   │ "), theme.color(Token::Text));
        assert_eq!(shown.color_of(r"/▀▀▀▀\"), theme.color(Token::TextMuted));
        assert_eq!(shown.color_of("▄▄▄▄▄▄▄▄"), theme.color(Token::Text));
    }
}

#[test]
fn midnight_at_100_by_30() {
    assert_eq!(
        snapshot(
            CelebrationId::FireworksEve,
            MIDNIGHT,
            &Settings::default(),
            true
        ),
        r"
╔ You won ═══════════════════════════════════════════════════════╗
║                       The game is solved.                      ║
║               ·      ·         ▲             ·                 ║
║              ·              ╔═════╗   ·                        ║
║                        ·  ( ║  │  ║ )          ·               ║
║                  ·        ( ║  •  ║ )     ·                    ║
║                          ·  ╚═════╝  ·            ·            ║
║              ▄▄▄▄            │   │           ▄▄▄▄              ║
║             /▀▀▀▀\  /▀▀▀▀\   │ ■ │   /▀▀▀\  /▀▀▀▀\             ║
║             │■  ■│  │ ■■ │   │   │   │■ ■│  │ ■■ │             ║
║            ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄           ║
║                  Midnight over the snowy town                  ║
║                           Time: 1:15                           ║
║                            Moves: 0                            ║
║                 Best time for Klondike, Draw 1!                ║
║               Fewest moves for Klondike, Draw 1!               ║
║                                                                ║
║   Win effects  On   [█████████████████████] 100%               ║
║            Mute now [x]      Mute always [Shift+X]             ║
║                           Skip [Esc]                           ║
║    ◄ ►/Tab: focus   Enter: select   +/-: volume   Esc: skip    ║
║                                                                ║
║             ► New game ◄    Same seed      Menu                ║
╚════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn last_frame_of_fireworks_eve_at_100_by_30() {
    let last = spec(CelebrationId::FireworksEve).static_index();
    assert_eq!(
        snapshot(
            CelebrationId::FireworksEve,
            last,
            &Settings::default(),
            true
        ),
        r"
╔ You won ═══════════════════════════════════════════════════════╗
║                       The game is solved.                      ║
║             ·  \  │  /  ·      ▲      ·  \  │  /  ·            ║
║              •  \ │ /  •    ╔═════╗    •  \ │ /  •             ║
║             · ─── * ─── ·   ║  │  ║   · ─── * ─── ·            ║
║              •  / │ \  •    ║  •  ║    •  / │ \  •             ║
║             ·  /  ·  \  ·   ╚═════╝   ·  /  ·  \  ·            ║
║              ▄▄▄▄            │   │           ▄▄▄▄              ║
║             /▀▀▀▀\  /▀▀▀▀\   │ ■ │   /▀▀▀\  /▀▀▀▀\             ║
║             │■  ■│  │ ■■ │   │   │   │■ ■│  │ ■■ │             ║
║            ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄           ║
║                  Midnight over the snowy town                  ║
║                           Time: 1:15                           ║
║                            Moves: 0                            ║
║                 Best time for Klondike, Draw 1!                ║
║               Fewest moves for Klondike, Draw 1!               ║
║                                                                ║
║   Win effects  On   [█████████████████████] 100%               ║
║            Mute now [x]      Mute always [Shift+X]             ║
║                                                                ║
║    ◄ ►/Tab: focus   Enter: select   +/-: volume   Esc: close   ║
║                                                                ║
║             ► New game ◄    Same seed      Menu                ║
╚════════════════════════════════════════════════════════════════╝
"
    );
}

#[test]
fn last_ascii_frame_of_fireworks_eve_at_100_by_30() {
    let last = spec(CelebrationId::FireworksEve).static_index();
    assert_eq!(
        snapshot(
            CelebrationId::FireworksEve,
            last,
            &Settings::default(),
            false
        ),
        r"
+ You won -------------------------------------------------------+
|                       The game is solved.                      |
|             .  \  |  /  .      ^      .  \  |  /  .            |
|              o  \ | /  o    +=====+    o  \ | /  o             |
|             . --- * --- .   |  |  |   . --- * --- .            |
|              o  / | \  o    |  o  |    o  / | \  o             |
|             .  /  .  \  .   +=====+   .  /  .  \  .            |
|              ____            |   |           ____              |
|             /====\  /====\   | # |   /===\  /====\             |
|             |#  #|  | ## |   |   |   |# #|  | ## |             |
|            =========================================           |
|                  Midnight over the snowy town                  |
|                           Time: 1:15                           |
|                            Moves: 0                            |
|                 Best time for Klondike, Draw 1!                |
|               Fewest moves for Klondike, Draw 1!               |
|                                                                |
|   Win effects  On   [#####################] 100%               |
|            Mute now [x]      Mute always [Shift+X]             |
|                                                                |
|    < >/Tab: focus   Enter: select   +/-: volume   Esc: close   |
|                                                                |
|             > New game <    Same seed      Menu                |
+----------------------------------------------------------------+
"
    );
}
