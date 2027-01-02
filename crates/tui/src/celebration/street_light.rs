//! "A Light Across the Street": a rose opens on a window sill, and in the dark window across the
//! street two people come to look.

mod drawings;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::playback::{Pace, note_time};
use super::scene::SceneArea;
use super::stage::{Drawing, Picture, frames_of};
use crate::theme::Token;

use drawings::{flower, petal, window};

/// The moments of the story in sixteenth notes of the piece, which has 16 in a bar.
pub(super) mod moment {
    pub const FIRST_RING: u32 = 16;
    pub const SECOND_RING: u32 = 32;
    pub const THIRD_RING: u32 = 48;
    pub const LIGHT: u32 = 64;
    pub const BOTH_PANES: u32 = 80;
    pub const WINDOW_OPENS: u32 = 84;
    pub const FIRST_GUEST: u32 = 88;
    pub const SECOND_GUEST: u32 = 90;
    pub const PETALS_SPREAD: u32 = 96;
    pub const ROSE_OPEN: u32 = 102;
    pub const PETAL_FALLS: u32 = 112;
    pub const PETAL_LANDS: u32 = 124;
    pub const END: u32 = 128;
}
use moment::*;

/// Quarter notes per minute of the piece.
const TEMPO: u32 = 130;

/// What changes in the picture, from `start` on.
struct Look {
    start: u32,
    flower: Drawing,
    window: Window,
    petal: &'static [Drawing],
}

/// The left half, the bar in the middle and the right half of the window.
type Window = [Drawing; 3];

const DARK: Window = window(window::DARK, window::BAR, window::DARK);
const ONE_PANE_LIT: Window = window(window::DARK, window::BAR, window::LIT);
const BOTH_PANES_LIT: Window = window(window::LIT, window::BAR, window::LIT);
const OPEN: Window = window(window::LIT, window::NO_BAR, window::LIT);
const ONE_GUEST: Window = window(window::LIT, window::NO_BAR, window::HAT);
const TWO_GUESTS: Window = window(window::LONG_HAIR, window::NO_BAR, window::HAT);

const fn window(left: Drawing, bar: Drawing, right: Drawing) -> Window {
    [left, bar, right.at(window::RIGHT, left.row)]
}

const fn look(start: u32, flower: Drawing, window: Window) -> Look {
    Look {
        start,
        flower,
        window,
        petal: &[],
    }
}

const fn open_rose(start: u32, petal: &'static [Drawing]) -> Look {
    Look {
        start,
        flower: flower::OPEN,
        window: TWO_GUESTS,
        petal,
    }
}

const STORY: [Look; 19] = [
    look(0, flower::BUD, DARK),
    look(8, flower::TALL_BUD, DARK),
    look(FIRST_RING, flower::CLOSED, DARK),
    look(24, flower::CLOSED_GROWN, DARK),
    look(SECOND_RING, flower::LOOSE, DARK),
    look(40, flower::LOOSE_GROWN, DARK),
    look(THIRD_RING, flower::CUP, DARK),
    look(LIGHT, flower::CUP, ONE_PANE_LIT),
    look(BOTH_PANES, flower::CUP, BOTH_PANES_LIT),
    look(WINDOW_OPENS, flower::CUP, OPEN),
    look(FIRST_GUEST, flower::CUP, ONE_GUEST),
    look(SECOND_GUEST, flower::CUP, TWO_GUESTS),
    look(PETALS_SPREAD, flower::SPREADING, TWO_GUESTS),
    open_rose(ROSE_OPEN, &[]),
    open_rose(PETAL_FALLS, &[petal::TILTED_RIGHT.at(16, 3)]),
    open_rose(116, &[petal::TRAIL.at(16, 3), petal::TILTED_LEFT.at(18, 4)]),
    open_rose(
        120,
        &[
            petal::TRAIL.at(16, 3),
            petal::TRAIL.at(19, 4),
            petal::TILTED_RIGHT.at(17, 5),
        ],
    ),
    open_rose(
        122,
        &[
            petal::TRAIL.at(19, 4),
            petal::TRAIL.at(17, 5),
            petal::TILTED_LEFT.at(19, 6),
        ],
    ),
    open_rose(
        PETAL_LANDS,
        &[
            petal::TRAIL.at(19, 4),
            petal::TRAIL.at(18, 6),
            petal::FLAT.at(20, 7),
        ],
    ),
];
const COUNT: usize = STORY.len();

/// The green of most themes.
const LEAF: Token = Token::Success;
/// The rose, its petal and the light keep the accent color.
pub(super) const AREAS: [SceneArea; 15] = [
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::TextMuted),
    SceneArea::new(Rect::new(5, 7, 7, 1), Token::Text),
    SceneArea::new(Rect::new(2, 4, 13, 3), LEAF),
    SceneArea::new(Rect::new(2, 3, 13, 1), LEAF).during(0, frame_of(FIRST_RING) - 1),
    SceneArea::new(WINDOW, Token::TextMuted).during(0, frame_of(LIGHT) - 1),
    SceneArea::new(WINDOW, Token::Text).during(frame_of(LIGHT), COUNT),
    SceneArea::new(RIGHT_PANE, Token::Accent).during(frame_of(LIGHT), COUNT),
    SceneArea::new(LEFT_PANE, Token::TextMuted).during(frame_of(LIGHT), frame_of(BOTH_PANES) - 1),
    SceneArea::new(LEFT_PANE, Token::Accent).during(frame_of(BOTH_PANES), COUNT),
    SceneArea::new(Rect::new(31, 1, 1, 5), Token::Accent).during(frame_of(WINDOW_OPENS), COUNT),
    SceneArea::new(Rect::new(33, 1, 5, 4), Token::Text).during(frame_of(FIRST_GUEST), COUNT),
    SceneArea::new(Rect::new(32, 2, 7, 1), Token::Text).during(frame_of(FIRST_GUEST), COUNT),
    SceneArea::new(Rect::new(32, 5, 7, 1), Token::TextMuted).during(frame_of(FIRST_GUEST), COUNT),
    SceneArea::new(Rect::new(25, 2, 5, 3), Token::Text).during(frame_of(SECOND_GUEST), COUNT),
    SceneArea::new(Rect::new(24, 5, 7, 1), Token::TextMuted).during(frame_of(SECOND_GUEST), COUNT),
];
const WINDOW: Rect = Rect::new(23, 0, 17, 7);
const LEFT_PANE: Rect = Rect::new(24, 1, 7, 5);
const RIGHT_PANE: Rect = Rect::new(32, 1, 7, 5);

pub(super) const FRAMES: [CelebrationFrame; COUNT] = frames_of!(pictures, COUNT);

pub(super) const PACE: Pace = Pace::Music {
    starts: &starts(),
    length: note_time(END, TEMPO),
};

const fn starts() -> [std::time::Duration; COUNT] {
    let mut starts = [std::time::Duration::ZERO; COUNT];
    let mut index = 0;
    while index < COUNT {
        starts[index] = note_time(STORY[index].start, TEMPO);
        index += 1;
    }
    starts
}

/// The index of the frame that begins at `start`.
const fn frame_of(start: u32) -> usize {
    let mut index = 0;
    while STORY[index].start < start {
        index += 1;
    }
    index
}

const fn pictures(unicode: bool) -> [Picture; COUNT] {
    let mut pictures = [Picture::empty(unicode); COUNT];
    let mut index = 0;
    while index < COUNT {
        pictures[index] = picture(&STORY[index], unicode);
        index += 1;
    }
    pictures
}

const fn picture(look: &Look, unicode: bool) -> Picture {
    let [left, bar, right] = look.window;
    let mut picture = Picture::empty(unicode)
        .with(drawings::SILL)
        .with(drawings::PLANT)
        .with(look.flower)
        .with(window::FRAME)
        .with(left)
        .with(bar)
        .with(right);
    let mut index = 0;
    while index < look.petal.len() {
        picture = picture.with(look.petal[index]);
        index += 1;
    }
    picture
}
