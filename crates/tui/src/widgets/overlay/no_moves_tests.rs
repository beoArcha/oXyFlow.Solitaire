//! Acceptance tests for the no-moves-left dialog across TriPeaks, Golf, a blocked tableau game,
//! button actions, Esc dismissal, and all offered locales at 100×30.

use std::time::Instant;

use oxysol_core::solver::{SolveBudget, Verdict, solve};
use oxysol_core::{DrawCount, Move, Session, Variant, YukonRules};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::no_moves::{DeadEnd, text_for};
use crate::Modal;
use crate::action::Screen;
use crate::app::FontFacts;
use crate::audio::{AudioStatus, SoundCue};
use crate::caps::{ColorDepth, TerminalCaps};
use crate::effect::Effect;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale, t};
use crate::layout::{self, InterfaceSize};
use crate::settings::Settings;
use crate::storage::memory::{HistoryRow, MemoryStorage};
use crate::storage::{GameId, SavedGame};
use crate::test_support::{Harness, PLAIN, TRUE_COLOR, is_wgl4_or_locale_script};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::overlay;
use crate::widgets::overlay::TextDialog;
use crate::widgets::overlay::WinDialog;

const AREA: Rect = Rect::new(0, 0, 100, 30);

fn find_blocked_stock_game(variant: Variant) -> (u64, Vec<Move>) {
    (0..200_u64)
        .find_map(|seed| {
            let mut session = Session::new(variant, seed);
            let mut moves = Vec::new();
            while session.legal_moves().contains(&Move::Stock) {
                session.apply(Move::Stock).ok()?;
                moves.push(Move::Stock);
            }
            (!session.game().is_won() && session.legal_moves().is_empty()).then_some((seed, moves))
        })
        .expect("a deal runs out of moves after exhausting the stock")
}

fn find_blocked_tableau_game() -> (Variant, u64, Vec<Move>) {
    let variant = Variant::Yukon(YukonRules::Russian);
    (0..200_u64)
        .find_map(|seed| {
            let mut session = Session::new(variant, seed);
            let mut moves = Vec::new();
            for _ in 0..40 {
                let Some(&mv) = session.legal_moves().first() else {
                    break;
                };
                session.apply(mv).ok()?;
                moves.push(mv);
            }
            (!moves.is_empty() && !session.game().is_won() && session.legal_moves().is_empty())
                .then_some((variant, seed, moves))
        })
        .expect("some Russian Solitaire deal blocks")
}

fn resumed(variant: Variant, seed: u64, moves: &[Move], undo_allowed: bool) -> Harness {
    resumed_with_dialog(variant, seed, moves, undo_allowed, true)
}

fn resumed_with_dialog(
    variant: Variant,
    seed: u64,
    moves: &[Move],
    undo_allowed: bool,
    no_moves_dialog: bool,
) -> Harness {
    resumed_with_dialog_caps(
        variant,
        seed,
        moves,
        undo_allowed,
        no_moves_dialog,
        TRUE_COLOR,
    )
}

fn resumed_with_dialog_caps(
    variant: Variant,
    seed: u64,
    moves: &[Move],
    undo_allowed: bool,
    no_moves_dialog: bool,
    caps: TerminalCaps,
) -> Harness {
    let mut session = Session::new(variant, seed);
    for mv in moves {
        assert_eq!(session.apply(*mv), Ok(()));
    }
    let mut row = HistoryRow::open(1, variant, seed);
    row.undo_allowed = undo_allowed;
    let storage = MemoryStorage {
        settings: Some(Settings {
            no_moves_dialog,
            ..Settings::default()
        }),
        saved: crate::storage::memory::SavedDeals::with_game(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 0,
            undo_allowed,
        }),
        history: vec![row],
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, 100, 30);
    h.app.apply(Effect::Resume);
    h
}

fn play_last_move(h: &mut Harness, mv: Move) {
    h.lines();
    match mv {
        Move::Stock => h.type_char('s'),
        Move::Transfer { from, to, count } => {
            let session = h.app.board().session().expect("running session");
            let piles = session.game().piles();
            let body = layout::chrome_panels_for(AREA, true, true, false, InterfaceSize::M).body;
            let geometry = crate::test_support::compute_on_screen(session.variant(), &piles, body);
            let from_pile = geometry.pile(from).expect("source pile");
            let from_rect = from_pile.cards[from_pile.cards.len() - usize::from(count)];
            let to_pile = geometry.pile(to).expect("target pile");
            let to_rect = to_pile.cards.last().copied().unwrap_or(to_pile.slot);
            h.click(from_rect.x + 1, from_rect.y);
            h.click(to_rect.x + 1, to_rect.y);
        }
        Move::Remove { .. } | Move::Redeal | Move::Extract { .. } => unreachable!(),
    }
}

fn assert_locale_fits(locale: Locale, unicode: bool, can_undo: bool, kind: DeadEnd) {
    i18n::set_locale(locale);
    let caps = TerminalCaps {
        color: ColorDepth::TrueColor,
        unicode,
        remote: false,
    };
    let settings = Settings {
        locale,
        ..Settings::for_caps(&caps)
    };
    let theme = Theme::new(ThemeId::Dark, ColorDepth::TrueColor);
    let glyphs = Glyphs::new(settings.drawn_glyph_mode(false));
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings: &settings,
        caps: &caps,
        audio_status: AudioStatus::NotBuilt,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: Instant::now(),
        font: FontFacts::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let modal = match kind {
        DeadEnd::NoMoves => Modal::no_moves(can_undo),
        DeadEnd::NoWin => Modal::no_win(can_undo),
    };
    let mut terminal = Terminal::new(TestBackend::new(AREA.width, AREA.height)).expect("term");
    terminal
        .draw(|frame| {
            overlay::draw(frame, frame.area(), &modal, &overlay::BoardView::None, &ctx);
        })
        .expect("draw");
    let buf = terminal.backend().buffer();
    let rows = crate::test_support::buffer_lines(buf);
    let full = rows.join("\n");
    let geometry = text_for(kind, can_undo, 0).geometry_for(AREA, InterfaceSize::M);
    let body_text: String = rows
        .iter()
        .skip(usize::from(geometry.body.y))
        .take(usize::from(geometry.body.height))
        .map(|line| {
            crate::test_support::slice_cells(
                line,
                usize::from(geometry.body.x),
                usize::from(geometry.body.right()),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let (title_key, body_key) = match kind {
        DeadEnd::NoMoves => ("board.no_moves.title", "board.no_moves.body"),
        DeadEnd::NoWin => ("board.no_win.title", "board.no_win.body"),
    };
    assert!(full.contains(&*t(title_key)), "{}", locale.id());
    assert!(
        crate::test_support::contains_wrapped(&body_text, &t(body_key)),
        "{}",
        locale.id()
    );
    let undo = t("board.moves.label.undo");
    assert_eq!(full.contains(&*undo), can_undo, "{}", locale.id());
    for key in [
        "help.overlay.restart",
        "help.overlay.new_game",
        "help.overlay.menu",
    ] {
        assert!(full.contains(&*t(key)), "{} {key}", locale.id());
    }
    let first = if can_undo {
        undo
    } else {
        t("help.overlay.restart")
    };
    let marker = if unicode {
        format!("► {first} ◄")
    } else {
        format!("> {first} <")
    };
    let (col, row) = rows
        .iter()
        .enumerate()
        .find_map(|(r, line)| {
            let byte = line.find(&marker)?;
            Some((
                u16::try_from(crate::text::width(&line[..byte])).ok()?,
                u16::try_from(r).ok()?,
            ))
        })
        .expect("focused button marker");
    assert!(
        buf[(col, row)]
            .modifier
            .contains(Modifier::BOLD | Modifier::REVERSED)
    );
    for ch in full.chars().filter(|ch| *ch != '\n') {
        if unicode {
            assert!(is_wgl4_or_locale_script(ch));
        } else if locale == Locale::EnUs {
            assert!(ch.is_ascii(), "{locale:?}: {ch:?}");
        }
    }
}

#[test]
fn tripeaks_and_golf_open_no_moves_only_after_the_final_move() {
    for variant in [Variant::TriPeaks, Variant::Golf] {
        let (seed, moves) = find_blocked_stock_game(variant);
        let (last, earlier) = moves.split_last().expect("at least one move");
        let mut h = resumed(variant, seed, earlier, true);
        assert!(h.app.modal().is_none(), "{variant:?} open before last move");
        play_last_move(&mut h, *last);
        assert_eq!(h.app.modal(), Some(&Modal::no_moves(true)), "{variant:?}");
        let screen = h.text();
        assert!(screen.contains("No moves left"), "{screen}");
        assert!(
            screen.contains("No move is possible. This game can no longer be won."),
            "{screen}"
        );
    }
}

#[test]
fn the_last_success_message_goes_when_the_no_moves_window_opens() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed(Variant::TriPeaks, seed, earlier, true);
    play_last_move(&mut h, *last);
    assert_eq!(h.app.modal(), Some(&Modal::no_moves(true)));
    let screen = h.text();
    let moved = t("board.status.moved").into_owned();
    assert!(!screen.contains(&moved), "{screen}");
    assert!(screen.contains(&*t("board.no_moves.title")), "{screen}");

    h.press(KeyCode::Esc);
    assert_eq!(h.app.modal(), None);
    let screen = h.text();
    assert!(!screen.contains(&moved), "{screen}");
}

#[test]
fn tableau_game_opens_no_moves_and_won_game_opens_win_instead() {
    let (variant, seed, moves) = find_blocked_tableau_game();
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed(variant, seed, earlier, true);
    assert!(h.app.modal().is_none());
    play_last_move(&mut h, *last);
    assert_eq!(h.app.modal(), Some(&Modal::no_moves(true)));

    let klondike = Variant::Klondike(DrawCount::One);
    let Verdict::Winnable { moves: win_moves } =
        solve(klondike, 71, SolveBudget::default_for(klondike))
    else {
        unreachable!("klondike seed 71 is winnable");
    };
    let (win_last, win_earlier) = win_moves.split_last().expect("win moves");
    let mut h = resumed(klondike, 71, win_earlier, true);
    play_last_move(&mut h, *win_last);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Win(WinDialog {
            focus: 0,
            best: overlay::PersonalBest {
                time: false,
                moves: false
            },
            ..
        }))
    ));
}

#[test]
fn undo_button_appears_only_when_it_can_act_and_closes_dialog() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed(Variant::TriPeaks, seed, earlier, true);
    play_last_move(&mut h, *last);
    assert!(h.text().contains("► Undo ◄"));
    let before = h.app.board().session().expect("session").moves_made();
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    let session = h.app.board().session().expect("session");
    assert_eq!(session.moves_made(), before - 1);
    assert!(!session.game().legal_moves().is_empty());

    let mut h_no_undo = resumed(Variant::TriPeaks, seed, earlier, false);
    play_last_move(&mut h_no_undo, *last);
    assert_eq!(h_no_undo.app.modal(), Some(&Modal::no_moves(false)));
    let screen = h_no_undo.text();
    assert!(!screen.contains("Undo"), "{screen}");
    assert!(screen.contains("► Restart ◄"), "{screen}");
}

#[test]
fn restart_new_game_and_menu_buttons_work_by_key_and_mouse() {
    let (seed, moves) = find_blocked_stock_game(Variant::Golf);
    let (last, earlier) = moves.split_last().expect("at least one move");

    let mut h_restart = resumed(Variant::Golf, seed, earlier, false);
    play_last_move(&mut h_restart, *last);
    let (col, row) = h_restart.find("Restart").expect("Restart button");
    h_restart.click(col, row);
    assert!(h_restart.app.modal().is_none());
    assert_eq!(h_restart.app.screen(), Screen::Board);
    assert_eq!(h_restart.app.board().restarts(), 1);
    assert_eq!(h_restart.storage.borrow().history[0].counters.restarts, 1);
    let session = h_restart.app.board().session().expect("session");
    assert_eq!((session.seed(), session.moves_made()), (seed, 0));

    let mut h_new_game = resumed(Variant::Golf, seed, earlier, false);
    play_last_move(&mut h_new_game, *last);
    h_new_game.press(KeyCode::Tab);
    h_new_game.press(KeyCode::Enter);
    assert!(h_new_game.app.modal().is_none());
    assert_eq!(h_new_game.app.screen(), Screen::GameSelect);

    let mut h_menu = resumed(Variant::Golf, seed, earlier, true);
    play_last_move(&mut h_menu, *last);
    h_menu.press(KeyCode::BackTab);
    h_menu.press(KeyCode::Enter);
    assert!(h_menu.app.modal().is_none());
    assert_eq!(h_menu.app.screen(), Screen::MainMenu);
}

#[test]
fn esc_keeps_board_and_stuck_bar_and_only_a_hint_reopens_the_dialog() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed(Variant::TriPeaks, seed, earlier, true);
    play_last_move(&mut h, *last);
    assert!(matches!(
        h.app.modal(),
        Some(Modal::Text(TextDialog::NoMoves { .. }))
    ));

    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert_eq!(h.app.screen(), Screen::Board);
    let screen = h.text();
    assert!(screen.contains("Now: No legal moves"), "{screen}");
    assert!(screen.contains("u: undo"), "{screen}");
    assert!(screen.contains("n: new game"), "{screen}");

    for key in [KeyCode::Left, KeyCode::Right, KeyCode::Enter] {
        h.press(key);
        assert!(h.app.modal().is_none());
    }
    for ch in ['s', 'a', 'f', 'r'] {
        h.type_char(ch);
        assert!(h.app.modal().is_none());
    }
    h.type_char('h');
    assert_eq!(h.app.modal(), Some(&Modal::no_moves(true)));
    h.press(KeyCode::Esc);
    h.type_char('?');
    assert!(matches!(h.app.modal(), Some(Modal::Help(_))));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    assert!(
        resumed(Variant::TriPeaks, seed, &moves, true)
            .app
            .modal()
            .is_none()
    );
}

#[test]
fn with_the_switch_off_the_final_move_opens_nothing_and_the_board_names_the_way_out() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed_with_dialog(Variant::TriPeaks, seed, earlier, true, false);
    assert!(h.app.modal().is_none());
    play_last_move(&mut h, *last);
    assert_eq!(h.app.modal(), None);
    let screen = h.text();
    assert!(
        screen.contains(&*t("board.action.stuck_no_dialog")),
        "{screen}"
    );
    assert!(screen.contains("u: undo"), "{screen}");
    assert!(screen.contains("n: new game"), "{screen}");
    assert!(screen.contains("?: keys"), "{screen}");
}

#[test]
fn with_the_switch_off_and_no_undo_the_board_offers_restart_and_new_game_without_undo() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed_with_dialog(Variant::TriPeaks, seed, earlier, false, false);
    play_last_move(&mut h, *last);
    assert_eq!(h.app.modal(), None);
    let screen = h.text();
    assert!(
        screen.contains(&*t("board.action.stuck_no_dialog")),
        "{screen}"
    );
    assert!(!screen.contains("u: undo"), "{screen}");
    assert!(screen.contains("n: new game"), "{screen}");
    assert!(screen.contains("restart"), "{screen}");
}

#[test]
fn with_the_switch_off_a_hint_opens_the_dialog_with_undo() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed_with_dialog(Variant::TriPeaks, seed, earlier, true, false);
    play_last_move(&mut h, *last);
    assert_eq!(h.app.modal(), None);
    h.type_char('h');
    assert_eq!(h.app.modal(), Some(&Modal::no_moves(true)));
}

#[test]
fn with_the_switch_off_and_no_undo_a_hint_opens_the_dialog_without_undo() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut h = resumed_with_dialog(Variant::TriPeaks, seed, earlier, false, false);
    play_last_move(&mut h, *last);
    assert_eq!(h.app.modal(), None);
    h.type_char('h');
    assert_eq!(h.app.modal(), Some(&Modal::no_moves(false)));
}

#[test]
fn the_final_move_sound_stays_with_the_switch_on_and_off() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    let (last, earlier) = moves.split_last().expect("at least one move");
    let mut on = resumed_with_dialog(Variant::TriPeaks, seed, earlier, true, true);
    play_last_move(&mut on, *last);
    assert_eq!(on.app.modal(), Some(&Modal::no_moves(true)));
    let mut off = resumed_with_dialog(Variant::TriPeaks, seed, earlier, true, false);
    play_last_move(&mut off, *last);
    assert_eq!(off.app.modal(), None);
    assert!(
        on.audio.borrow().cues.contains(&SoundCue::StockDeal),
        "{:?}",
        on.audio.borrow().cues
    );
    assert!(
        off.audio.borrow().cues.contains(&SoundCue::StockDeal),
        "{:?}",
        off.audio.borrow().cues
    );
}

#[test]
fn the_stuck_board_with_the_switch_off_fits_100_by_30_in_every_locale() {
    let (seed, moves) = find_blocked_stock_game(Variant::TriPeaks);
    for locale in Locale::offered() {
        for caps in [TRUE_COLOR, PLAIN] {
            let mut h =
                resumed_with_dialog_caps(Variant::TriPeaks, seed, &moves, true, false, caps);
            h.app.apply(Effect::Apply(Settings {
                locale,
                no_moves_dialog: false,
                ..Settings::default()
            }));
            assert_eq!(h.app.modal(), None, "{locale:?}");
            let screen = h.text();
            let flat: String = screen.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                flat.contains(&*t("board.action.stuck_no_dialog"))
                    || flat.contains(&*t("board.action.stuck")),
                "{locale:?} {caps:?}: {flat}"
            );
            assert!(
                screen.lines().all(|line| line.chars().count() <= 100),
                "{locale:?} {caps:?}"
            );
        }
    }
    i18n::set_locale(Locale::EnUs);
}

#[test]
fn every_offered_locale_fits_at_100_by_30_with_visible_focus() {
    for locale in Locale::offered() {
        for unicode in [true, false] {
            for kind in [DeadEnd::NoMoves, DeadEnd::NoWin] {
                assert_locale_fits(locale, unicode, true, kind);
                assert_locale_fits(locale, unicode, false, kind);
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}
