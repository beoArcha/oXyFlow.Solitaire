//! The plain views the board makes for the windows over it.

use oxysol_core::{DrawCount, Variant};

use super::footer::board_game;
use super::win_level::answered;
use super::winnable::{SEED, STANDARD, game};
use crate::action::{BoardCommand, BoardInput};
use crate::audio::AudioStatus;
use crate::glyphs::Glyphs;
use crate::i18n::Locale;
use crate::settings::GlyphMode;
use crate::solver::Proof;
use crate::test_support::{Harness, TRUE_COLOR};
use crate::theme::{Theme, ThemeId};
use crate::view::ViewCtx;
use crate::widgets::overlay::{QuickBoardView, WinSummary, WinnableAnswers};

const KLONDIKE: Variant = Variant::Klondike(DrawCount::One);

/// Calls `read` with the context of a dark Unicode screen at the time of `h`.
fn with_ctx<T>(h: &Harness, read: impl FnOnce(&ViewCtx<'_>) -> T) -> T {
    let ctx = ViewCtx {
        theme: &Theme::new(ThemeId::Dark, TRUE_COLOR.color),
        glyphs: &Glyphs::new(GlyphMode::Unicode),
        settings: h.app.settings(),
        caps: &TRUE_COLOR,
        audio_status: AudioStatus::Ready,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now: h.now,
        font: Default::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    read(&ctx)
}

fn quick_view(h: &Harness) -> QuickBoardView {
    with_ctx(h, |ctx| h.app.board().quick_view(ctx))
}

#[test]
fn the_guide_gets_the_facts_and_the_usable_actions_of_the_game() {
    let h = board_game(Locale::EnUs, KLONDIKE, SEED, STANDARD.0, STANDARD.1);

    let content = with_ctx(&h, |ctx| h.app.board().guide_content(ctx)).expect("a game is open");

    assert_eq!(content.variant, KLONDIKE);
    assert!(content.undo_allowed);
    let stock = BoardInput::Command(BoardCommand::Stock);
    assert!(content.usable.contains(&stock), "{:?}", content.usable);
    let facts: Vec<String> = content.game.iter().map(ToString::to_string).collect();
    assert!(facts.iter().any(|fact| fact == "seed 5"), "{facts:?}");
    assert!(facts.iter().any(|fact| fact == "Moves: 0"), "{facts:?}");
    assert_eq!(content.wins, Vec::<String>::new());
}

#[test]
fn the_guide_gets_one_sentence_for_each_win_the_solver_found() {
    let h = answered(STANDARD);

    let content = with_ctx(&h, |ctx| h.app.board().guide_content(ctx)).expect("a game is open");

    assert_eq!(content.wins.len(), 2, "{:?}", content.wins);
    assert!(content.wins[0].starts_with("This deal: "));
    assert!(content.wins[1].starts_with("From here, "));
}

#[test]
fn without_a_game_the_guide_gets_nothing() {
    let h = Harness::new();

    assert_eq!(with_ctx(&h, |ctx| h.app.board().guide_content(ctx)), None);
}

#[test]
fn the_quick_options_get_both_answers_in_full_and_short() {
    let h = answered(STANDARD);

    let answers = quick_view(&h).answers.expect("Klondike is modeled");

    assert!(
        answers.full.contains("This deal: √ winnable, hard"),
        "{answers:?}"
    );
    assert!(answers.full.contains("From here: √ winnable, "));
    assert!(answers.short.contains("This deal: √ hard"), "{answers:?}");
    assert!(answers.short.contains("From here: √ "));
    assert!(!answers.short.contains("winnable"), "{answers:?}");
}

#[test]
fn an_answer_without_a_win_reads_the_same_in_full_and_short() {
    let h = game(Proof::Unwinnable, Proof::Unknown, STANDARD);

    let answers = quick_view(&h).answers.expect("Klondike is modeled");

    let text = "This deal: × not winnable".to_owned();
    assert_eq!(
        answers,
        WinnableAnswers {
            full: text.clone(),
            short: text
        }
    );
}

#[test]
fn an_unmodeled_game_has_no_answers_for_the_quick_options() {
    let h = board_game(
        Locale::EnUs,
        Variant::BelleLucie,
        SEED,
        STANDARD.0,
        STANDARD.1,
    );

    assert_eq!(quick_view(&h), QuickBoardView { answers: None });
}

#[test]
fn the_win_summary_tells_the_time_the_moves_and_the_game() {
    let mut h = board_game(Locale::EnUs, KLONDIKE, SEED, STANDARD.0, STANDARD.1);
    h.type_char('s');
    h.type_char('s');
    h.advance(75);

    let summary = h.app.board().win_summary(h.now);
    assert_eq!(summary.elapsed.as_secs(), 75);
    assert_eq!(summary.moves, 2);
    assert_eq!(summary.variant, Some(KLONDIKE));
}

#[test]
fn without_a_game_the_win_summary_is_empty() {
    let h = Harness::new();

    assert_eq!(h.app.board().win_summary(h.now), WinSummary::default());
}
