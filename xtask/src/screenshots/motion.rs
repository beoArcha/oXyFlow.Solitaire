//! The animations: a move, the auto-finish of a won game, and the win.

use oxysol_core::notation::move_code;
use oxysol_core::solver::{SolveBudget, Verdict, solve};
use oxysol_core::{DrawCount, Move, Session, Variant};
use oxysol_snapshot::{Grid, Options};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Headless, Modal};

use super::svg::Frame;
use super::{Body, Image, ScreenshotError, headless, open, press, press_all};

const SIZE: (u16, u16) = (120, 34);
const MOVE_SEED: u64 = 7;
pub(super) const FINISH_VARIANT: Variant = Variant::Klondike(DrawCount::One);
pub(super) const FINISH_SEED: u64 = 65;
pub(super) const CLOCK_STEP_MS: u64 = 1000;
const STEP_FRAME_MS: u32 = 220;
const HOLD_MS: u32 = 1800;
const WIN_FRAMES: usize = 8;
pub(super) const MAX_STEPS: usize = 300;
pub(super) const AFTER_WIN_STEPS: usize = 3;

pub fn all(locale: Locale) -> Result<Vec<Image>, ScreenshotError> {
    let mut finish = finishing_frames(locale)?;
    let split = finish.len().saturating_sub(WIN_FRAMES);
    let win = finish.split_off(split);
    Ok(vec![
        animation("anim-move", moving_frames(locale)?),
        animation("anim-auto-finish", finish),
        animation("anim-win", win),
    ])
}

fn animation(name: &'static str, mut frames: Vec<Frame>) -> Image {
    if let Some(last) = frames.last_mut() {
        last.millis = HOLD_MS;
    }
    Image {
        name,
        body: Body::Animation(frames),
    }
}

fn session(locale: Locale) -> Result<Headless, ScreenshotError> {
    Ok(headless(locale, ThemeId::Dark, SIZE, MOVE_SEED, None)?)
}

fn snap(headless: &Headless, millis: u32) -> Frame {
    let (fg, bg) = headless.theme().default_rgb();
    let opts = Options::default().with_colors(fg, bg);
    Frame {
        grid: Grid::from_buffer(headless.buffer(), opts.default_fg, opts.default_bg),
        millis,
    }
}

fn moving_frames(locale: Locale) -> Result<Vec<Frame>, ScreenshotError> {
    let mut h = session(locale)?;
    open(&mut h, "new_game")?;
    press(&mut h, KeyCode::Enter)?;
    let mut frames = vec![snap(&h, 900)];
    for _ in 0..2 {
        press_all(&mut h, &[KeyCode::Right; 3])?;
        frames.push(snap(&h, 260));
    }
    press(&mut h, KeyCode::Enter)?;
    frames.push(snap(&h, 900));
    for key in [KeyCode::Right, KeyCode::Up] {
        press(&mut h, key)?;
        frames.push(snap(&h, 600));
    }
    press(&mut h, KeyCode::Enter)?;
    frames.push(snap(&h, HOLD_MS));
    Ok(frames)
}

fn finishing_frames(locale: Locale) -> Result<Vec<Frame>, ScreenshotError> {
    let mut h = before_the_finish(locale)?;
    let mut frames = vec![snap(&h, 900)];
    let mut after_win = 0;
    for _ in 0..MAX_STEPS {
        h.tick(CLOCK_STEP_MS)?;
        frames.push(snap(&h, STEP_FRAME_MS));
        if matches!(h.app().modal(), Some(Modal::Win { .. })) {
            after_win += 1;
            if after_win > AFTER_WIN_STEPS {
                break;
            }
        }
    }
    Ok(frames)
}

/// The game of the scene, played along its winning line up to the first position the engine
/// proves won, where the auto-finish starts. The game is played from its deal, not resumed from a
/// save: only a game the program dealt itself has a row in its history, and a win without one
/// ends in the message that saving failed.
pub(super) fn before_the_finish(locale: Locale) -> Result<Headless, ScreenshotError> {
    let mut h = session(locale)?;
    h.start_game(FINISH_VARIANT, Some(FINISH_SEED), true);
    let mut session = Session::new(FINISH_VARIANT, FINISH_SEED);
    for mv in winning_line()? {
        if session.forced_finish().is_some() {
            break;
        }
        h.tick(CLOCK_STEP_MS)?;
        h.play(&move_code(FINISH_VARIANT, mv))?;
        session.apply(mv).map_err(ScreenshotError::IllegalLine)?;
    }
    Ok(h)
}

/// The moves that win the deal `FINISH_SEED`.
pub(super) fn winning_line() -> Result<Vec<Move>, ScreenshotError> {
    match solve(
        FINISH_VARIANT,
        FINISH_SEED,
        SolveBudget::default_for(FINISH_VARIANT),
    ) {
        Verdict::Winnable { moves } => Ok(moves),
        _ => Err(ScreenshotError::NoWinningLine {
            variant: "Klondike",
            seed: FINISH_SEED,
        }),
    }
}
