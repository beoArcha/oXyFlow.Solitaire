//! The hint answer `NoWinPossible`: the pure reaction to each `HintAnswer`, the no-win dialog,
//! the guide's no-win state, and the redraw path that reads only the kept answer.

use oxysol_core::{DrawCount, HintAnswer, Move, Session, Variant};
use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::Modal;
use crate::action::{BoardCommand, BoardInput};
use crate::audio::SoundCue;
use crate::caps::TerminalCaps;
use crate::dialog::DialogRequest;
#[cfg(feature = "dev")]
use crate::headless::{Headless, HeadlessConfig};
use crate::i18n::{Locale, set_locale, t, tf};
use crate::input::primary_key;
use crate::screens::board::guidance_parts::Guidance;
use crate::screens::board::hint::{HintContext, react};
use crate::screens::board::status::StatusNote;
use crate::settings::Settings;
use crate::test_support::PLAIN;

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);
const SEED: u64 = 5;

fn context(undo_allowed: bool, can_undo: bool, dialog: bool) -> HintContext {
    HintContext {
        undo_allowed,
        can_undo,
        no_moves_dialog: dialog,
        no_legal_moves: false,
        won: false,
    }
}

fn game_at_caps(
    locale: Locale,
    dialog: bool,
    undo_allowed: bool,
    moves: &[Move],
    width: u16,
    height: u16,
    caps: TerminalCaps,
) -> Harness {
    let mut session = Session::new(KLONDIKE, SEED);
    for mv in moves {
        assert_eq!(session.apply(*mv), Ok(()));
    }
    let mut row = crate::storage::memory::HistoryRow::open(1, KLONDIKE, SEED);
    row.undo_allowed = undo_allowed;
    let storage = MemoryStorage {
        settings: Some(Settings {
            locale,
            no_moves_dialog: dialog,
            moves_panel: false,
            ..Settings::default()
        }),
        game: Some(SavedGame {
            id: GameId(1),
            record: session.record(),
            elapsed_ms: 0,
            undo_allowed,
        }),
        history: vec![row],
        ..MemoryStorage::default()
    };
    let mut h = Harness::with(storage, caps, width, height);
    h.app.apply(Effect::Resume);
    h.lines();
    set_locale(locale);
    h
}

fn game_at(
    locale: Locale,
    dialog: bool,
    undo_allowed: bool,
    moves: &[Move],
    width: u16,
    height: u16,
) -> Harness {
    game_at_caps(
        locale,
        dialog,
        undo_allowed,
        moves,
        width,
        height,
        TRUE_COLOR,
    )
}

fn game_with(locale: Locale, dialog: bool, undo_allowed: bool, moves: &[Move]) -> Harness {
    game_at(locale, dialog, undo_allowed, moves, 140, 40)
}

fn feed_answer(h: &mut Harness, answer: HintAnswer) {
    let effect = h.app.board_mut().apply_hint_answer(answer);
    h.app.apply(effect);
    h.lines();
}

fn row(h: &mut Harness, prefix: &str) -> String {
    h.lines()
        .into_iter()
        .map(|line| line.trim().to_owned())
        .find(|line| line.starts_with(prefix))
        .unwrap_or_default()
}

fn action_text(action: impl Into<crate::action::Action>, key: &str) -> String {
    let name = primary_key(action).unwrap_or_default();
    tf(key, &[("key", &name)])
}

#[test]
fn a_move_answer_marks_the_move_and_counts_only_a_new_one() {
    let mv = Move::Stock;
    let fresh = react(HintAnswer::Move(mv), context(true, true, true), None);
    assert_eq!(fresh.hint, Some(mv));
    assert!(!fresh.no_win);
    assert_eq!(fresh.effect, Effect::None);
    assert_eq!(fresh.cue, Some(SoundCue::Hint));
    assert_eq!(fresh.status, None);
    assert!(fresh.counted);
    assert!(fresh.hint_note);

    let repeated = react(HintAnswer::Move(mv), context(true, true, true), Some(mv));
    assert_eq!(repeated.hint, Some(mv));
    assert_eq!(repeated.effect, Effect::None);
    assert_eq!(repeated.cue, None);
    assert_eq!(repeated.status, None);
    assert!(!repeated.counted);
    assert!(repeated.hint_note);
}

#[test]
fn a_no_move_answer_keeps_the_no_moves_and_no_hint_answers() {
    let mut ctx = context(true, true, false);
    ctx.no_legal_moves = true;
    let dialog = react(HintAnswer::NoMove, ctx, None);
    assert_eq!(
        dialog.effect,
        Effect::Open(DialogRequest::NoMoves { can_undo: true })
    );
    assert_eq!(dialog.cue, None);
    assert_eq!(dialog.status, None);
    assert_eq!(dialog.hint, None);
    assert!(!dialog.no_win);
    assert!(!dialog.counted);

    let mut no_undo_ctx = context(false, true, false);
    no_undo_ctx.no_legal_moves = true;
    let no_undo = react(HintAnswer::NoMove, no_undo_ctx, None);
    assert_eq!(
        no_undo.effect,
        Effect::Open(DialogRequest::NoMoves { can_undo: false })
    );

    let plain = react(HintAnswer::NoMove, context(true, true, true), None);
    assert_eq!(plain.effect, Effect::None);
    assert_eq!(plain.cue, Some(SoundCue::Illegal));
    assert_eq!(
        plain.status,
        Some(StatusNote::Message(crate::screens::board::status::NO_HINT))
    );
}

#[test]
fn a_no_win_answer_marks_no_card_and_always_opens_the_dialog() {
    for dialog in [true, false] {
        let with_undo = react(
            HintAnswer::NoWinPossible,
            context(true, true, dialog),
            Some(Move::Stock),
        );
        assert_eq!(with_undo.hint, None);
        assert!(with_undo.no_win);
        assert_eq!(
            with_undo.effect,
            Effect::Open(DialogRequest::NoWin { can_undo: true })
        );
        assert_eq!(with_undo.cue, Some(SoundCue::Illegal));
        assert_eq!(with_undo.status, None);
        assert!(!with_undo.counted);
        assert!(!with_undo.hint_note);

        for ctx in [context(false, true, dialog), context(true, false, dialog)] {
            let without_undo = react(HintAnswer::NoWinPossible, ctx, None);
            assert_eq!(
                without_undo.effect,
                Effect::Open(DialogRequest::NoWin { can_undo: false })
            );
            assert_eq!(without_undo.cue, Some(SoundCue::Illegal));
            assert_eq!(without_undo.status, None);
        }
    }
}

#[test]
fn the_no_win_dialog_opens_with_the_switch_on_and_off_and_undo_runs() {
    let mut h = game_with(Locale::EnUs, true, true, &[Move::Stock]);
    feed_answer(&mut h, HintAnswer::NoWinPossible);
    assert_eq!(h.app.modal(), Some(&Modal::no_win(true)));
    let screen = h.text();
    assert!(screen.contains("► Undo ◄"), "{screen}");
    assert!(screen.contains("Restart"), "{screen}");
    assert!(screen.contains("New game"), "{screen}");
    assert!(screen.contains("Menu"), "{screen}");
    h.press(KeyCode::Enter);
    assert!(h.app.modal().is_none());
    assert_eq!(moves_made(&h), 0);
    assert!(!h.text().contains(&*t("board.no_win.title")));

    let mut off = game_with(Locale::EnUs, false, true, &[Move::Stock]);
    feed_answer(&mut off, HintAnswer::NoWinPossible);
    assert_eq!(off.app.modal(), Some(&Modal::no_win(true)));
    assert!(off.text().contains("► Undo ◄"));

    for dialog in [true, false] {
        let mut fresh = game_with(Locale::EnUs, dialog, true, &[]);
        feed_answer(&mut fresh, HintAnswer::NoWinPossible);
        assert_eq!(fresh.app.modal(), Some(&Modal::no_win(false)));
        let screen = fresh.text();
        assert!(!screen.contains("► Undo ◄"), "{screen}");
        assert!(screen.contains("► Restart ◄"), "{screen}");

        let mut no_undo = game_with(Locale::EnUs, dialog, false, &[Move::Stock]);
        feed_answer(&mut no_undo, HintAnswer::NoWinPossible);
        assert_eq!(no_undo.app.modal(), Some(&Modal::no_win(false)));
    }
}

fn assert_guide_state_fits(locale: Locale, caps: TerminalCaps, undo_allowed: bool) {
    let moves = [Move::Stock];
    let mut h = game_at_caps(locale, false, undo_allowed, &moves, 100, 30, caps);
    feed_answer(&mut h, HintAnswer::NoWinPossible);
    assert_eq!(h.app.modal(), Some(&Modal::no_win(undo_allowed)));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    let screen = h.text();
    let flat = screen.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(&*t("board.no_win.title")),
        "{locale:?}: {flat}"
    );
    let mut actions = vec![
        (BoardCommand::Restart, "board.action.restart"),
        (BoardCommand::NewGame, "board.action.new_game"),
    ];
    if undo_allowed {
        actions.push((BoardCommand::Undo, "board.action.undo"));
    }
    for (action, key) in actions {
        let text = action_text(action, key);
        assert!(flat.contains(&text), "{locale:?}: missing {text:?}\n{flat}");
    }
}

#[test]
fn the_no_win_guide_state_fits_100_by_30_in_every_offered_locale() {
    for locale in Locale::offered() {
        for caps in [TRUE_COLOR, PLAIN] {
            for undo_allowed in [true, false] {
                assert_guide_state_fits(locale, caps, undo_allowed);
            }
        }
    }
    set_locale(Locale::EnUs);
}

#[test]
fn the_guide_shows_no_win_until_a_move_or_undo_and_never_asks_for_an_answer() {
    let mut h = game_with(Locale::EnUs, false, true, &[]);
    let before = session(&h).hint_answer();
    assert_ne!(before, HintAnswer::NoWinPossible);
    feed_answer(&mut h, HintAnswer::NoWinPossible);
    assert_eq!(h.app.modal(), Some(&Modal::no_win(false)));
    h.press(KeyCode::Esc);
    assert!(h.app.modal().is_none());
    for _ in 0..3 {
        let screen = h.text();
        assert!(
            screen.contains("Now: No win is possible from here"),
            "{screen}"
        );
    }
    let Some(guidance) = board(&h).guidance() else {
        unreachable!("a running board has guidance");
    };
    assert_eq!(guidance.now, t("board.no_win.title").into_owned());
    assert!(
        !guidance
            .usable
            .contains(&BoardInput::Command(BoardCommand::Undo))
    );
    let possible = row(&mut h, "Do:");
    assert!(possible.contains(&action_text(BoardCommand::NewGame, "board.action.new_game")));
    assert!(possible.contains(&action_text(BoardCommand::Restart, "board.action.restart")));
    assert_eq!(session(&h).hint_answer(), before);

    let Some((from, to, _)) = first_transfer(&h) else {
        unreachable!("seed 5 has a transfer");
    };
    drag(&mut h, from, to);
    assert!(!h.text().contains(&*t("board.no_win.title")));

    feed_answer(&mut h, HintAnswer::NoWinPossible);
    assert_eq!(h.app.modal(), Some(&Modal::no_win(true)));
    h.press(KeyCode::Esc);
    let guidance: Guidance = board(&h).guidance().expect("guidance after the move");
    assert!(
        guidance
            .usable
            .contains(&BoardInput::Command(BoardCommand::Undo))
    );
    h.type_char('u');
    assert!(!h.text().contains(&*t("board.no_win.title")));
    assert_eq!(status(&h), Some("board.status.undone"));
}

#[cfg(feature = "dev")]
const KLONDIKE_THREE: Variant = Variant::Klondike(DrawCount::Three);
#[cfg(feature = "dev")]
const CLAIM_SEED: u64 = 8;
#[cfg(feature = "dev")]
const CLAIM_MOVES: [&str; 20] = [
    "S", "S", "S", "S", "S", "W-T2", "W-F1", "W-T2", "S", "W-T3", "S", "W-T4", "S", "W-T5", "S",
    "S", "S", "S", "S", "S",
];

#[cfg(feature = "dev")]
fn press(headless: &mut Headless, code: KeyCode) {
    let event = ratatui::crossterm::event::KeyEvent::new(
        code,
        ratatui::crossterm::event::KeyModifiers::NONE,
    );
    headless
        .step(crate::input::Input::Key(event))
        .unwrap_or_else(|error| panic!("{code:?}: {error}"));
}

#[cfg(feature = "dev")]
#[test]
fn the_audit_deal_opens_the_no_win_dialog_and_one_undo_clears_the_state() {
    set_locale(Locale::EnUs);
    let mut headless =
        Headless::new(HeadlessConfig::default()).unwrap_or_else(|error| panic!("{error}"));
    headless.start_game(KLONDIKE_THREE, Some(CLAIM_SEED), true);
    for code in CLAIM_MOVES {
        headless
            .play(code)
            .unwrap_or_else(|error| panic!("{code}: {error}"));
    }
    let answer = headless
        .app()
        .board()
        .session()
        .expect("a running board has a session")
        .hint_answer();
    assert_eq!(answer, HintAnswer::NoWinPossible);

    press(&mut headless, KeyCode::Char('h'));
    assert_eq!(headless.app().modal(), Some(&Modal::no_win(true)));
    assert!(
        headless.app().board().marks().hints.is_empty(),
        "a no-win answer marks no card"
    );
    let dialog = headless.text_frame();
    for label in ["Undo", "Restart", "New game"] {
        assert!(dialog.contains(label), "dialog missing {label}: {dialog}");
    }

    press(&mut headless, KeyCode::Esc);
    assert!(headless.app().modal().is_none());
    let guidance = headless
        .app()
        .board()
        .guidance()
        .expect("a running board has guidance");
    let title = t("board.no_win.title").into_owned();
    assert_eq!(guidance.now, title);
    for (command, key) in [
        (BoardCommand::Undo, "board.action.undo"),
        (BoardCommand::Restart, "board.action.restart"),
        (BoardCommand::NewGame, "board.action.new_game"),
    ] {
        let text = action_text(command, key);
        assert!(
            guidance.possible.iter().any(|part| part.text == text),
            "guide missing {text:?}"
        );
    }
    let screen = headless.text_frame();
    assert!(screen.contains(&title), "{screen}");

    press(&mut headless, KeyCode::Char('u'));
    assert!(!headless.text_frame().contains(&title));
    let after = headless
        .app()
        .board()
        .guidance()
        .expect("a running board has guidance");
    assert_ne!(after.now, title);
}
