//! The still screenshots: every screen, and the board in every theme.

use oxysol_core::{
    DrawCount, FreeCellRules, PyramidRules, ScorpionRules, SuitCount, Variant, YukonRules,
};
use oxysol_snapshot::Options;
use oxysol_tui::Headless;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;

use super::{Body, Image, ScreenshotError, headless, press_all, type_text};

const SEED: u64 = 7;
const BOARD: (u16, u16) = (140, 40);
const SCREEN: (u16, u16) = (100, 34);

const KLONDIKE_ONE: Variant = Variant::Klondike(DrawCount::One);
const SPIDER_TWO_SUITS: Variant = Variant::Spider(SuitCount::Two);
const FREECELL: Variant = Variant::FreeCell(FreeCellRules::Classic);
const PYRAMID_RELAXED: Variant = Variant::Pyramid(PyramidRules::Relaxed);
const YUKON: Variant = Variant::Yukon(YukonRules::Classic);
const SCORPION: Variant = Variant::Scorpion(ScorpionRules::Classic);
const WASP: Variant = Variant::Scorpion(ScorpionRules::Wasp);
const THREE_BLIND_MICE: Variant = Variant::Scorpion(ScorpionRules::ThreeBlindMice);
const GOLF: Variant = Variant::Golf;
const TRIPEAKS: Variant = Variant::TriPeaks;

const THEMES: [(&str, ThemeId); 5] = [
    ("theme-dark", ThemeId::Dark),
    ("theme-light", ThemeId::Light),
    ("theme-high-contrast", ThemeId::HighContrast),
    ("theme-monokai", ThemeId::Monokai),
    ("theme-dracula", ThemeId::Dracula),
];

pub fn all(locale: Locale) -> Result<Vec<Image>, ScreenshotError> {
    let mut images = vec![
        still("menu", menu(locale)?),
        still("klondike", board(locale, ThemeId::Dark, KLONDIKE_ONE)?),
        still("spider", board(locale, ThemeId::Dark, SPIDER_TWO_SUITS)?),
        still("freecell", board(locale, ThemeId::Dark, FREECELL)?),
        still("pyramid", board(locale, ThemeId::Dark, PYRAMID_RELAXED)?),
        still("yukon", board(locale, ThemeId::Dark, YUKON)?),
        still("scorpion", board(locale, ThemeId::Dark, SCORPION)?),
        still("wasp", board(locale, ThemeId::Dark, WASP)?),
        still(
            "three-blind-mice",
            board(locale, ThemeId::Dark, THREE_BLIND_MICE)?,
        ),
        still("golf", board(locale, ThemeId::Dark, GOLF)?),
        still("tripeaks", board(locale, ThemeId::Dark, TRIPEAKS)?),
        still("settings", settings(locale)?),
        still("help", help(locale)?),
        still("guide", hinted(locale, ThemeId::Dark)?),
        still("achievements", achievements(locale)?),
    ];
    for (name, theme) in THEMES {
        images.push(still(name, opening(locale, theme)?));
    }
    Ok(images)
}

fn still(name: &'static str, headless: Headless) -> Image {
    let (fg, bg) = headless.theme().default_rgb();
    Image {
        name,
        body: Body::Still {
            buffer: headless.buffer().clone(),
            options: Options::default().with_colors(fg, bg),
        },
    }
}

fn session(locale: Locale, theme: ThemeId, size: (u16, u16)) -> Result<Headless, ScreenshotError> {
    Ok(headless(locale, theme, size, SEED, None)?)
}

fn menu(locale: Locale) -> Result<Headless, ScreenshotError> {
    session(locale, ThemeId::Dark, SCREEN)
}

fn settings(locale: Locale) -> Result<Headless, ScreenshotError> {
    let mut h = session(locale, ThemeId::Dark, SCREEN)?;
    press_all(
        &mut h,
        &[
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Down,
            KeyCode::Enter,
        ],
    )?;
    Ok(h)
}

fn achievements(locale: Locale) -> Result<Headless, ScreenshotError> {
    let mut h = session(locale, ThemeId::Dark, SCREEN)?;
    press_all(
        &mut h,
        &[KeyCode::Down, KeyCode::Down, KeyCode::Down, KeyCode::Enter],
    )?;
    Ok(h)
}

fn help(locale: Locale) -> Result<Headless, ScreenshotError> {
    let mut h = session(locale, ThemeId::Dark, SCREEN)?;
    type_text(&mut h, "?")?;
    Ok(h)
}

/// A new game of `variant`, dealt from the fixed seed.
fn board(locale: Locale, theme: ThemeId, variant: Variant) -> Result<Headless, ScreenshotError> {
    let mut h = session(locale, theme, BOARD)?;
    h.start_game(variant, None, true);
    Ok(h)
}

fn hinted(locale: Locale, theme: ThemeId) -> Result<Headless, ScreenshotError> {
    let mut h = board(locale, theme, KLONDIKE_ONE)?;
    type_text(&mut h, "h")?;
    Ok(h)
}

fn opening(locale: Locale, theme: ThemeId) -> Result<Headless, ScreenshotError> {
    let mut h = board(locale, theme, KLONDIKE_ONE)?;
    press_all(&mut h, &[KeyCode::Right; 6])?;
    press_all(
        &mut h,
        &[KeyCode::Enter, KeyCode::Right, KeyCode::Up, KeyCode::Enter],
    )?;
    type_text(&mut h, "h")?;
    Ok(h)
}
