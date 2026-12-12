use std::time::{Duration, Instant};

use oxysol_core::{DrawCount, Session, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Margin, Rect};

use super::win::{MENU, MUTE_ALWAYS, MUTE_NOW, NEW_GAME, SAME_SEED, SKIP, WIN_SLIDER};
use super::win_layout::layout_for;
use super::{PersonalBest, WinDialog, WinState, draw, focus_index, geometry_for, handle};
use crate::app::Modal;
use crate::audio::{AudioOptions, AudioStatus};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::celebration::{CelebrationFrame, CelebrationId};
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale, t};
use crate::input::action_for_key;
use crate::layout::InterfaceSize;
use crate::screens::ViewCtx;
use crate::screens::board::{BoardScreen, Start};
use crate::settings::{GlyphMode, Settings};
use crate::theme::{Theme, ThemeId};

static MULTI_FRAMES: [CelebrationFrame; 3] = [
    CelebrationFrame {
        unicode: &["* frame one *"],
        ascii: &["* frame one *"],
    },
    CelebrationFrame {
        unicode: &["* frame two *"],
        ascii: &["* frame two *"],
    },
    CelebrationFrame {
        unicode: &["* frame final *"],
        ascii: &["* frame final *"],
    },
];

fn board(now: Instant) -> BoardScreen {
    let mut b = BoardScreen::new();
    let session = Session::new(Variant::Klondike(DrawCount::One), 42);
    let start = Start {
        id: None,
        elapsed: Duration::from_secs(75),
        undo_allowed: true,
    };
    b.begin(session, start, now);
    b
}

fn caps(unicode: bool) -> TerminalCaps {
    TerminalCaps {
        color: ColorDepth::TrueColor,
        unicode,
        remote: false,
    }
}

fn render_win(modal: &Modal, unicode: bool, locale: Locale, now: Instant) -> (String, Rect) {
    i18n::set_locale(locale);
    let b = board(now);
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(if unicode {
        GlyphMode::Unicode
    } else {
        GlyphMode::Ascii
    });
    let settings = Settings::default();
    let c = caps(unicode);
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &c,
        audio_status: AudioStatus::Ready,
        sound_styles: &[],
        saved: None,
        pointer: None,
        now,
        font: Default::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
    };
    let area = Rect::new(0, 0, 100, 30);
    let geom = geometry_for(area, modal, &b, now, InterfaceSize::default());
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal
        .draw(|frame| {
            draw(frame, frame.area(), modal, &b, &ctx);
        })
        .expect("draw");
    let text = (0..30)
        .map(|y| {
            (0..100)
                .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    (text, geom.frame)
}

fn modal_with(
    animating: bool,
    audio_status: AudioStatus,
    sound_enabled: bool,
    now: Instant,
) -> Modal {
    let settings = Settings {
        audio: AudioOptions {
            enabled: sound_enabled,
            ..Default::default()
        },
        ..Settings::default()
    };
    let mut win = WinState::open(&MULTI_FRAMES, now, &settings, audio_status);
    if !animating {
        win.frame = 2;
        win.anim_done = true;
    }
    Modal::Win(WinDialog {
        focus: NEW_GAME,
        best: PersonalBest {
            time: true,
            moves: true,
        },
        celebration: CelebrationId::DrumRoll1,
        win,
    })
}

#[test]
fn every_locale_fits_100_by_30_in_all_win_screen_states_and_ascii_en_is_ascii() {
    let now = Instant::now();
    let states = [
        (
            "anim+ready",
            modal_with(true, AudioStatus::Ready, true, now),
        ),
        (
            "done+ready",
            modal_with(false, AudioStatus::Ready, true, now),
        ),
        (
            "sound_off",
            modal_with(true, AudioStatus::Ready, false, now),
        ),
        (
            "no_device",
            modal_with(true, AudioStatus::NoDevice, true, now),
        ),
        (
            "not_built",
            modal_with(true, AudioStatus::NotBuilt, true, now),
        ),
    ];
    for locale in Locale::offered() {
        for unicode in [true, false] {
            for (name, modal) in &states {
                let (text, frame) = render_win(modal, unicode, locale, now);
                assert!(frame.right() <= 100, "{locale:?} {name} width: {frame:?}");
                assert!(frame.bottom() <= 30, "{locale:?} {name} height: {frame:?}");
                assert!(text.contains(&*t("common.dialog.win_title")));
                assert!(text.contains(&*t("help.overlay.new_game")));
                assert!(text.contains(&*t("help.overlay.menu")));
                if !unicode && locale == Locale::EnUs {
                    assert!(text.is_ascii(), "non-ASCII in en-US ASCII {name}: {text}");
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn focus_traversal_skips_unreachable_sound_controls_and_shows_skip_only_while_animating() {
    let now = Instant::now();
    let tab = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);

    let mut animating = modal_with(true, AudioStatus::Ready, true, now);
    let mut visited = vec![focus_index(&animating)];
    for _ in 0..7 {
        handle(&mut animating, &tab, action_for_key(&tab));
        visited.push(focus_index(&animating));
    }
    assert_eq!(
        visited,
        vec![
            NEW_GAME,
            SAME_SEED,
            MENU,
            WIN_SLIDER,
            MUTE_NOW,
            MUTE_ALWAYS,
            SKIP,
            NEW_GAME
        ]
    );

    let mut finished_muted = modal_with(false, AudioStatus::Ready, false, now);
    let mut visited = vec![focus_index(&finished_muted)];
    for _ in 0..3 {
        handle(&mut finished_muted, &tab, action_for_key(&tab));
        visited.push(focus_index(&finished_muted));
    }
    assert_eq!(visited, vec![NEW_GAME, SAME_SEED, MENU, NEW_GAME]);
}

#[test]
fn non_color_focus_marks_every_win_control_distinctly() {
    let now = Instant::now();
    let base = modal_with(true, AudioStatus::Ready, true, now);
    for (idx, marker_needle) in [
        (WIN_SLIDER, "► Win effects"),
        (MUTE_NOW, "► Mute now [x] ◄"),
        (MUTE_ALWAYS, "► Mute always [Shift+X] ◄"),
        (SKIP, "► Skip [Esc] ◄"),
        (NEW_GAME, "► New game ◄"),
    ] {
        let mut modal = base.clone();
        if let Modal::Win(dialog) = &mut modal {
            dialog.focus = idx;
        }
        let (text, _) = render_win(&modal, true, Locale::EnUs, now);
        assert!(text.contains(marker_needle), "focus {idx}: {text}");
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn no_dead_sound_keys_appear_in_footer_when_sound_off_or_unavailable() {
    let now = Instant::now();
    for modal in [
        modal_with(false, AudioStatus::Ready, false, now),
        modal_with(false, AudioStatus::NoDevice, true, now),
        modal_with(false, AudioStatus::NotBuilt, true, now),
    ] {
        let (text, _) = render_win(&modal, true, Locale::EnUs, now);
        assert!(!text.contains("+/-: volume"), "{text}");
        assert!(text.contains("Esc: close"), "{text}");
    }
}

#[test]
fn geometry_and_buttons_stay_fixed_across_animation_end_and_mute_now() {
    let now = Instant::now();
    let area = Rect::new(0, 0, 100, 30);
    let b = board(now);
    let mut modal = modal_with(true, AudioStatus::Ready, true, now);
    let geom_start = geometry_for(area, &modal, &b, now, InterfaceSize::default());

    if let Modal::Win(dialog) = &mut modal {
        dialog
            .win
            .tick(now + Duration::from_secs(1), &mut dialog.focus);
    }
    let geom_end = geometry_for(area, &modal, &b, now, InterfaceSize::default());
    assert_eq!(geom_start.frame, geom_end.frame);
    assert_eq!(geom_start.buttons, geom_end.buttons);

    let x_key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    handle(&mut modal, &x_key, None);
    let geom_muted = geometry_for(area, &modal, &b, now, InterfaceSize::default());
    assert_eq!(geom_start.frame, geom_muted.frame);
    assert_eq!(geom_start.buttons, geom_muted.buttons);
}

#[test]
fn text_is_drawn_in_the_width_it_was_measured_for() {
    let now = Instant::now();
    let layout = layout_for(
        Rect::new(0, 0, 100, 30),
        &board(now),
        now,
        NEW_GAME,
        PersonalBest::default(),
        CelebrationId::DrumRoll1,
        &WinState::default(),
        true,
        InterfaceSize::default(),
    );
    let drawn = layout.text_rect.inner(Margin::new(1, 0));
    assert_eq!(drawn.width, layout.footer_rect.width);
    assert_eq!(drawn.x, layout.footer_rect.x);
}

#[test]
fn dialog_width_in_en_and_pl_is_compact() {
    let now = Instant::now();
    for locale in [Locale::EnUs, Locale::PlPl] {
        i18n::set_locale(locale);
        for (name, modal) in [
            (
                "anim+ready",
                modal_with(true, AudioStatus::Ready, true, now),
            ),
            (
                "done+ready",
                modal_with(false, AudioStatus::Ready, true, now),
            ),
            (
                "sound_off",
                modal_with(false, AudioStatus::Ready, false, now),
            ),
            (
                "no_device",
                modal_with(false, AudioStatus::NoDevice, true, now),
            ),
        ] {
            let geom = geometry_for(
                Rect::new(0, 0, 100, 30),
                &modal,
                &board(now),
                now,
                InterfaceSize::default(),
            );
            assert!(
                geom.frame.width <= 75,
                "{locale:?} {name} width was {}",
                geom.frame.width
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}
