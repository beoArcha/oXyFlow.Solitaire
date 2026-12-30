use std::time::{Duration, Instant};

use oxysol_core::{DrawCount, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Margin, Rect};

use super::win::{MENU, MUTE_ALWAYS, MUTE_NOW, NEW_GAME, SAME_SEED, SKIP, WIN_SLIDER};
use super::win_layout::layout_for;
use super::{
    BoardView, PersonalBest, WinDialog, WinState, WinSummary, draw, focus_index, geometry_for,
    handle,
};
use crate::Modal;
use crate::audio::{AudioOptions, AudioStatus, ChannelSettings};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::celebration::{CelebrationFrame, CelebrationId};
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale, t};
use crate::input::action_for_key;
use crate::layout::InterfaceSize;
use crate::settings::{GlyphMode, Settings};
use crate::theme::{Theme, ThemeId, Token};
use crate::view::ViewCtx;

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

const SUMMARY: WinSummary = WinSummary {
    elapsed: Duration::from_secs(75),
    moves: 0,
    variant: Some(Variant::Klondike(DrawCount::One)),
};

fn caps(unicode: bool) -> TerminalCaps {
    TerminalCaps {
        color: ColorDepth::TrueColor,
        unicode,
        remote: false,
    }
}

fn render_win(modal: &Modal, unicode: bool, locale: Locale, now: Instant) -> (String, Rect) {
    let (text, frame, _) = render_win_full(modal, unicode, locale, now, ThemeId::Dark);
    (text, frame)
}

fn render_win_full(
    modal: &Modal,
    unicode: bool,
    locale: Locale,
    now: Instant,
    theme_id: ThemeId,
) -> (String, Rect, ratatui::buffer::Buffer) {
    i18n::set_locale(locale);
    let theme = Theme::new(theme_id, ColorDepth::TrueColor);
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
        waiting_games: &[],
        pointer: None,
        now,
        font: Default::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let area = Rect::new(0, 0, 100, 30);
    let geom = geometry_for(area, modal, InterfaceSize::default());
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).expect("terminal");
    terminal
        .draw(|frame| {
            draw(frame, frame.area(), modal, &BoardView::None, &ctx);
        })
        .expect("draw");
    let text = crate::test_support::buffer_lines(terminal.backend().buffer()).join("\n");
    (text, geom.frame, terminal.backend().buffer().clone())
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
        summary: SUMMARY,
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
        (WIN_SLIDER, "► Win music"),
        (MUTE_NOW, "► x: Mute now ◄"),
        (MUTE_ALWAYS, "► Shift+X: Mute always ◄"),
        (SKIP, "► Esc: Skip ◄"),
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
        assert!(!text.contains("+/-: Volume"), "{text}");
        assert!(text.contains("Esc: Close"), "{text}");
    }
}

#[test]
fn geometry_and_buttons_stay_fixed_across_animation_end_and_mute_now() {
    let now = Instant::now();
    let area = Rect::new(0, 0, 100, 30);
    let mut modal = modal_with(true, AudioStatus::Ready, true, now);
    let geom_start = geometry_for(area, &modal, InterfaceSize::default());

    if let Modal::Win(dialog) = &mut modal {
        dialog
            .win
            .tick(now + Duration::from_secs(1), &mut dialog.focus);
    }
    let geom_end = geometry_for(area, &modal, InterfaceSize::default());
    assert_eq!(geom_start.frame, geom_end.frame);
    assert_eq!(geom_start.buttons, geom_end.buttons);

    let x_key = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    handle(&mut modal, &x_key, None);
    let geom_muted = geometry_for(area, &modal, InterfaceSize::default());
    assert_eq!(geom_start.frame, geom_muted.frame);
    assert_eq!(geom_start.buttons, geom_muted.buttons);
}

#[test]
fn mute_now_takes_clicks_only_on_the_cells_it_is_drawn_in() {
    let now = Instant::now();
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for muted in [false, true] {
            let mut modal = modal_with(true, AudioStatus::Ready, true, now);
            if muted {
                handle(
                    &mut modal,
                    &KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
                    None,
                );
            }
            let (_, _, buffer) = render_win_full(&modal, true, locale, now, ThemeId::Dark);
            let Modal::Win(dialog) = &modal else {
                panic!("win window");
            };
            let place = layout_for(buffer.area, dialog, true, InterfaceSize::default())
                .controls
                .mute_now;
            let edges = [place.x, place.right() - 1].map(|x| buffer[(x, place.y)].symbol());
            let frame = if muted { ["(", ")"] } else { ["[", "]"] };
            assert_eq!(edges, frame, "{} muted={muted}", locale.id());
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn text_is_drawn_in_the_width_it_was_measured_for() {
    let layout = layout_for(
        Rect::new(0, 0, 100, 30),
        &WinDialog {
            summary: SUMMARY,
            ..WinDialog::default()
        },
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
            let geom = geometry_for(Rect::new(0, 0, 100, 30), &modal, InterfaceSize::default());
            assert!(
                geom.frame.width <= 78,
                "{locale:?} {name} width was {}",
                geom.frame.width
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn without_sound_no_sound_controls_are_shown_shaped_or_keyed() {
    let now = Instant::now();
    for (status, enabled, reason_key) in [
        (
            AudioStatus::Ready,
            false,
            Some("common.dialog.win_sound_off"),
        ),
        (AudioStatus::NoDevice, true, None),
        (AudioStatus::NotBuilt, true, None),
    ] {
        let modal = modal_with(false, status, enabled, now);
        let (text, _) = render_win(&modal, true, Locale::EnUs, now);
        assert!(
            !text.contains(&*t("settings.row.win_music")),
            "{status:?}: {text}"
        );
        assert!(
            !text.contains(&*t("common.dialog.win_mute_now")),
            "{status:?}: {text}"
        );
        assert!(
            !text.contains(&*t("common.dialog.win_mute_always")),
            "{status:?}: {text}"
        );
        let reason = reason_key
            .map(|key| t(key).into_owned())
            .or_else(|| {
                status
                    .unavailable_reason_key()
                    .map(|key| t(key).into_owned())
            })
            .unwrap_or_default();
        let flat_text = text
            .replace('║', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let flat_reason = reason.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            !flat_reason.is_empty() && flat_text.contains(&flat_reason),
            "{status:?} reason {flat_reason:?}: {text}"
        );
        if let Modal::Win(dialog) = &modal {
            let layout = layout_for(
                Rect::new(0, 0, 100, 30),
                dialog,
                true,
                InterfaceSize::default(),
            );
            assert_eq!(layout.controls.slider.width, 0, "{status:?}");
            assert_eq!(layout.controls.mute_now.width, 0, "{status:?}");
            assert_eq!(layout.controls.mute_always.width, 0, "{status:?}");
        }

        let mut pressed = modal.clone();
        let before = match &pressed {
            Modal::Win(dialog) => (dialog.focus, dialog.win.win_channel),
            _ => unreachable!("modal_with builds a win dialog"),
        };
        for code in [
            KeyCode::Char('x'),
            KeyCode::Char('X'),
            KeyCode::Char('+'),
            KeyCode::Char('-'),
        ] {
            let key = KeyEvent::new(code, KeyModifiers::NONE);
            handle(&mut pressed, &key, action_for_key(&key));
        }
        match &pressed {
            Modal::Win(dialog) => {
                assert_eq!((dialog.focus, dialog.win.win_channel), before, "{status:?}");
                assert!(!dialog.win.refused, "{status:?}");
            }
            _ => unreachable!("modal_with builds a win dialog"),
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn undo_on_the_win_screen_says_why_nothing_is_undone_until_the_next_key() {
    let now = Instant::now();
    let mut modal = modal_with(true, AudioStatus::Ready, true, now);
    let undo = KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE);
    handle(&mut modal, &undo, action_for_key(&undo));
    let (text, _) = render_win(&modal, true, Locale::EnUs, now);
    let note = t("board.status.won_no_undo").into_owned();
    assert!(text.contains(&note), "{text}");
    assert!(matches!(modal, Modal::Win(_)));

    let tab = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);
    handle(&mut modal, &tab, action_for_key(&tab));
    let (text, _) = render_win(&modal, true, Locale::EnUs, now);
    assert!(!text.contains(&note), "{text}");
    assert!(text.contains("+/-: Volume"), "{text}");
    assert!(text.contains("[ Esc: Skip ]"), "{text}");
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn the_focused_win_slider_is_a_slot_with_a_bright_fill_in_the_focus_bar() {
    let now = Instant::now();
    for theme_id in [ThemeId::Dark, ThemeId::Light, ThemeId::HighContrast] {
        for unicode in [true, false] {
            let mut modal = modal_with(true, AudioStatus::Ready, true, now);
            if let Modal::Win(dialog) = &mut modal {
                dialog.focus = WIN_SLIDER;
                dialog.win.win_channel = ChannelSettings {
                    enabled: true,
                    level: 50,
                };
            }
            let (text, _, buffer) = render_win_full(&modal, unicode, Locale::EnUs, now, theme_id);
            let theme = Theme::new(theme_id, ColorDepth::TrueColor);
            let row = text
                .lines()
                .position(|line| line.contains("Win music"))
                .unwrap_or_default();
            let line = text.lines().nth(row).unwrap_or_default();
            let open = line.find('[').unwrap_or_default();
            let filled_column = u16::try_from(line[..open].chars().count() + 1).unwrap_or_default();
            let row_u16 = u16::try_from(row).unwrap_or_default();
            let filled = &buffer[(filled_column, row_u16)];
            assert_eq!(
                (filled.fg, filled.bg),
                (theme.color(Token::Text), theme.color(Token::Surface)),
                "{theme_id:?} unicode={unicode}: {line:?}"
            );
            let close = line.find(']').unwrap_or_default();
            let empty_column =
                u16::try_from(line[..close].chars().count().saturating_sub(1)).unwrap_or_default();
            let empty = &buffer[(empty_column, row_u16)];
            assert_eq!(
                (empty.fg, empty.bg),
                (theme.color(Token::Border), theme.color(Token::Surface)),
                "{theme_id:?} unicode={unicode}: {line:?}"
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}
