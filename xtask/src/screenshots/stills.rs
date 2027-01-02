//! The still screenshots: every screen, and the board in every theme.

use oxysol_core::{
    DrawCount, FreeCellRules, MonteCarloRules, PyramidRules, ScorpionRules, SuitCount, Variant,
    YukonRules,
};
use oxysol_snapshot::Options;
use oxysol_tui::crossterm::event::KeyCode;
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Headless, SavedGame};

use super::{Body, Image, ScreenshotError, headless, open, press, press_all, type_text};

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
const CANFIELD: Variant = Variant::Canfield;
const LA_BELLE_LUCIE: Variant = Variant::BelleLucie;
const MONTE_CARLO: Variant = Variant::MonteCarlo(MonteCarloRules::Classic);
const MONTE_CARLO_THIRTEENS: Variant = Variant::MonteCarlo(MonteCarloRules::Thirteens);
const NESTOR: Variant = Variant::Nestor;

const THEMES: [(&str, ThemeId); 15] = [
    ("theme-dark", ThemeId::Dark),
    ("theme-light", ThemeId::Light),
    ("theme-high-contrast", ThemeId::HighContrast),
    ("theme-monokai", ThemeId::Monokai),
    ("theme-dracula", ThemeId::Dracula),
    ("theme-nord", ThemeId::Nord),
    ("theme-gruvbox", ThemeId::Gruvbox),
    ("theme-snowy-holidays", ThemeId::SnowyHolidays),
    ("theme-fireworks-eve", ThemeId::FireworksEve),
    ("theme-tokyo-night", ThemeId::TokyoNight),
    ("theme-miami-day", ThemeId::MiamiDay),
    ("theme-rio-by-day", ThemeId::RioByDay),
    ("theme-venice-by-night", ThemeId::VeniceByNight),
    ("theme-rose-garden", ThemeId::RoseGarden),
    ("theme-chocolate-box", ThemeId::ChocolateBox),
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
        still("canfield", board(locale, ThemeId::Dark, CANFIELD)?),
        still(
            "la-belle-lucie",
            board(locale, ThemeId::Dark, LA_BELLE_LUCIE)?,
        ),
        still("monte-carlo", board(locale, ThemeId::Dark, MONTE_CARLO)?),
        still(
            "monte-carlo-thirteens",
            board(locale, ThemeId::Dark, MONTE_CARLO_THIRTEENS)?,
        ),
        still("nestor", board(locale, ThemeId::Dark, NESTOR)?),
        still("settings", settings(locale, None)?),
        still("settings-cards", settings_cards(locale)?),
        still("help", help(locale)?),
        still("guide", hinted(locale, ThemeId::Dark)?),
        still("achievements", achievements(locale, None)?),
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

/// The settings screen, reached by its id; `saved` changes the length of the menu above it.
pub(super) fn settings(
    locale: Locale,
    saved: Option<SavedGame>,
) -> Result<Headless, ScreenshotError> {
    let mut h = headless(locale, ThemeId::Dark, SCREEN, SEED, saved)?;
    open(&mut h, "settings")?;
    Ok(h)
}

/// The tab of the cards after a change of the face style: the row has its mark, the key line names
/// the key that brings the default back, and the preview shows the new faces.
pub(super) fn settings_cards(locale: Locale) -> Result<Headless, ScreenshotError> {
    let mut h = settings(locale, None)?;
    open(&mut h, "cards")?;
    press(&mut h, KeyCode::Right)?;
    Ok(h)
}

/// The achievements screen, reached by its id.
pub(super) fn achievements(
    locale: Locale,
    saved: Option<SavedGame>,
) -> Result<Headless, ScreenshotError> {
    let mut h = headless(locale, ThemeId::Dark, SCREEN, SEED, saved)?;
    open(&mut h, "achievements")?;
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
    press_all(&mut h, &[KeyCode::Enter, KeyCode::Up, KeyCode::Enter])?;
    type_text(&mut h, "h")?;
    Ok(h)
}
