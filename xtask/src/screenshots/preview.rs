//! The picture that a shared link to the player site shows: the name from the main menu above a
//! game of Klondike, both drawn by the game.

use oxysol_core::notation::move_code;
use oxysol_snapshot::{Options, Png, png_of, render};
use oxysol_tui::i18n::Locale;
use oxysol_tui::theme::ThemeId;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::motion::{FINISH_SEED, FINISH_VARIANT, winning_line};
use super::{ScreenshotError, headless};

/// The grid and the cell together give the 1200 × 630 pixels that sites with link previews ask for.
const SIZE: (u16, u16) = (120, 30);
const CELL: (u32, u32) = (10, 21);
/// The grid of the game itself: taller than the picture, so that the cards are large.
const GAME_SIZE: (u16, u16) = (SIZE.0, 34);
/// Moves played before the picture, so that the table shows a game under way.
const MOVES: usize = 40;
/// Rows of the main menu with the name and the line below it, and the empty row on both sides.
const NAME_ROWS: Rows = Rows { first: 3, count: 8 };
/// Rows of the board below its status line, as many as fit under the name.
const BOARD_ROWS: Rows = Rows {
    first: 1,
    count: SIZE.1 - NAME_ROWS.count,
};

struct Rows {
    first: u16,
    count: u16,
}

pub(super) fn png() -> Result<Png, ScreenshotError> {
    let (picture, options) = picture()?;
    Ok(png_of(&render(&picture, &options), 1)?)
}

pub(super) fn picture() -> Result<(Buffer, Options), ScreenshotError> {
    let session = |size| headless(Locale::EnUs, ThemeId::Dark, size, FINISH_SEED, None);
    let menu = session(SIZE)?;
    let (fg, bg) = menu.theme().default_rgb();
    let mut picture = Buffer::empty(Rect::new(0, 0, SIZE.0, SIZE.1));
    copy_rows(menu.buffer(), &NAME_ROWS, &mut picture, 0);
    let mut game = session(GAME_SIZE)?;
    game.start_game(FINISH_VARIANT, Some(FINISH_SEED), true);
    for mv in winning_line()?.into_iter().take(MOVES) {
        game.play(&move_code(FINISH_VARIANT, mv))?;
    }
    copy_rows(game.buffer(), &BOARD_ROWS, &mut picture, NAME_ROWS.count);
    let options = Options {
        cell_width: CELL.0,
        cell_height: CELL.1,
        ..Options::default().with_colors(fg, bg)
    };
    Ok((picture, options))
}

fn copy_rows(from: &Buffer, rows: &Rows, to: &mut Buffer, top: u16) {
    for y in 0..rows.count {
        for x in 0..SIZE.0 {
            to[(x, top + y)] = from[(x, rows.first + y)].clone();
        }
    }
}
