//! The animations: a move, the auto-finish of a won game, and the win.

use oxysol_core::solver::{SolveBudget, Verdict, solve};
use oxysol_core::{DrawCount, Session, Variant};
use oxysol_snapshot::{Grid, Options};
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::Locale;
use oxysol_tui::storage::GameId;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Headless, Modal, SavedGame};

use super::svg::Frame;
use super::{Body, Image, ScreenshotError, headless, open, press, press_all};

const SIZE: (u16, u16) = (120, 34);
const MOVE_SEED: u64 = 7;
const FINISH_VARIANT: Variant = Variant::Klondike(DrawCount::One);
const FINISH_SEED: u64 = 65;
const CLOCK_STEP_MS: u64 = 1000;
const STEP_FRAME_MS: u32 = 220;
const HOLD_MS: u32 = 1800;
const WIN_FRAMES: usize = 8;
const MAX_STEPS: usize = 300;
const AFTER_WIN_STEPS: usize = 3;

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

fn session(locale: Locale, saved: Option<SavedGame>) -> Result<Headless, ScreenshotError> {
    Ok(headless(locale, ThemeId::Dark, SIZE, MOVE_SEED, saved)?)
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
    let mut h = session(locale, None)?;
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
    let mut h = session(locale, Some(forced_win_save()?))?;
    open(&mut h, "resume")?;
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

/// A saved game at the first position the engine proves won, so that resuming it starts the
/// auto-finish.
fn forced_win_save() -> Result<SavedGame, ScreenshotError> {
    let Verdict::Winnable { moves } = solve(
        FINISH_VARIANT,
        FINISH_SEED,
        SolveBudget::default_for(FINISH_VARIANT),
    ) else {
        return Err(ScreenshotError::NoWinningLine {
            variant: "Klondike",
            seed: FINISH_SEED,
        });
    };
    let mut session = Session::new(FINISH_VARIANT, FINISH_SEED);
    for mv in moves {
        if session.forced_finish().is_some() {
            break;
        }
        session.apply(mv).map_err(ScreenshotError::IllegalLine)?;
    }
    Ok(SavedGame {
        id: GameId(1),
        record: session.record(),
        elapsed_ms: 45_000,
        undo_allowed: true,
    })
}
