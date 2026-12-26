//! `cargo xtask screenshots`: renders scripted scenes of the real TUI to SVG for the player site.

mod labels;
mod motion;
mod preview;
mod stills;
mod svg;
#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;

use oxysol_core::MoveError;
use oxysol_snapshot as snapshot;
use oxysol_tui::app::PlayRefusal;
use oxysol_tui::audio::AudioStatus;
use oxysol_tui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use oxysol_tui::{Headless, HeadlessConfig, Input, SavedGame, Settings};
use ratatui::buffer::Buffer;
use thiserror::Error;

use svg::Frame;

const IMAGE_DIR: &str = "docs/site/src/img";
/// The picture of a shared link, one for all languages.
const PREVIEW_FILE: &str = "preview.png";
/// Languages drawn at the same time.
const WORKERS: usize = 4;

#[derive(Debug, Error)]
pub enum ScreenshotError {
    #[error("cannot write `{path}`")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("headless driver failed")]
    Headless(#[from] io::Error),
    #[error("deal {seed} of {variant} has no winning line to play out")]
    NoWinningLine { variant: &'static str, seed: u64 },
    #[error("the winning line of the scene is not legal")]
    IllegalLine(#[source] MoveError),
    #[error("the game refused a move of the scene")]
    Refused(#[from] PlayRefusal),
    #[error("the scene cannot open the entry `{id}`")]
    Entry {
        id: &'static str,
        #[source]
        source: oxysol_tui::ActionError,
    },
    #[error("the scene `{name}` produced no frames")]
    NoFrames { name: &'static str },
    #[error("cannot draw the preview picture")]
    Preview(#[from] snapshot::SnapshotError),
    #[error("a worker that draws the pictures stopped")]
    Worker,
}

pub enum Body {
    Still {
        buffer: Buffer,
        options: snapshot::Options,
    },
    Animation(Vec<Frame>),
}

pub struct Image {
    pub name: &'static str,
    pub body: Body,
}

impl Image {
    fn svg(&self, locale: Locale) -> Result<String, ScreenshotError> {
        let label = labels::label(self.name, locale);
        match &self.body {
            Body::Still { buffer, options } => {
                let mut opts = options.clone();
                opts.title = Some(label.to_owned());
                Ok(snapshot::render(buffer, &opts))
            }
            Body::Animation(frames) => {
                svg::animation(frames, label).ok_or(ScreenshotError::NoFrames { name: self.name })
            }
        }
    }
}

/// A session of a scene. The pictures show both panels beside the board, so the moves panel, which a
/// new player opens with `v`, is on.
pub(super) fn headless(
    locale: Locale,
    theme: ThemeId,
    size: (u16, u16),
    seed: u64,
    saved: Option<SavedGame>,
) -> io::Result<Headless> {
    Headless::new(HeadlessConfig {
        cols: size.0,
        rows: size.1,
        settings: Some(Settings {
            locale,
            theme,
            moves_panel: true,
            ..Settings::default()
        }),
        saved,
        audio_status: AudioStatus::Ready,
        seed_start: seed,
        celebration_seed: 0,
        ..HeadlessConfig::default()
    })
}

pub(super) fn press(headless: &mut Headless, code: KeyCode) -> io::Result<()> {
    headless.step(Input::Key(KeyEvent::new(code, KeyModifiers::NONE)))
}

/// Opens the menu entry or settings tab `id` by the keys a player presses, so a scene follows the
/// program's list instead of a count of key presses.
pub(super) fn open(headless: &mut Headless, id: &'static str) -> Result<(), ScreenshotError> {
    headless
        .open_action(id, &mut Vec::new())
        .map_err(|source| ScreenshotError::Entry { id, source })
}

pub(super) fn press_all(headless: &mut Headless, codes: &[KeyCode]) -> io::Result<()> {
    for code in codes {
        press(headless, *code)?;
    }
    Ok(())
}

pub(super) fn type_text(headless: &mut Headless, text: &str) -> io::Result<()> {
    for c in text.chars() {
        press(headless, KeyCode::Char(c))?;
    }
    Ok(())
}

/// Folder name of a language under the image directory: the site's language code.
fn language_folder(locale: Locale) -> &'static str {
    locale.id().split('-').next().unwrap_or_default()
}

pub fn run(root: &Path) -> Result<(), ScreenshotError> {
    let folder = root.join(IMAGE_DIR);
    fs::create_dir_all(&folder).map_err(|source| ScreenshotError::Write {
        path: folder.clone(),
        source,
    })?;
    write(&folder.join(PREVIEW_FILE), &preview::png()?.bytes)?;
    let waiting = Mutex::new(Locale::offered());
    thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS)
            .map(|_| scope.spawn(|| draw_waiting(&folder, &waiting)))
            .collect();
        workers
            .into_iter()
            .try_for_each(|worker| worker.join().unwrap_or(Err(ScreenshotError::Worker)))
    })
}

/// Draws one waiting language after another until none is left.
fn draw_waiting(folder: &Path, waiting: &Mutex<Vec<Locale>>) -> Result<(), ScreenshotError> {
    loop {
        let next = waiting.lock().map_err(|_| ScreenshotError::Worker)?.pop();
        let Some(locale) = next else {
            return Ok(());
        };
        draw_language(folder, locale)?;
    }
}

fn draw_language(folder: &Path, locale: Locale) -> Result<(), ScreenshotError> {
    let dir = folder.join(language_folder(locale));
    fs::create_dir_all(&dir).map_err(|source| ScreenshotError::Write {
        path: dir.clone(),
        source,
    })?;
    let mut images = stills::all(locale)?;
    images.extend(motion::all(locale)?);
    for image in images {
        write(
            &dir.join(format!("{}.svg", image.name)),
            image.svg(locale)?.as_bytes(),
        )?;
    }
    println!("wrote {}", dir.display());
    Ok(())
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), ScreenshotError> {
    fs::write(path, bytes).map_err(|source| ScreenshotError::Write {
        path: path.to_owned(),
        source,
    })
}
