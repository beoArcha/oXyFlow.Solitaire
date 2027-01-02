//! "A Light Across the Street": a rose opens on a window sill, ring by ring, and in the dark window
//! across the street two people come to look.

mod drawings;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::playback::{Pace, note_time};
use super::scene::SceneArea;
use super::stage::{Drawing, Picture, frames_of};
use crate::theme::Token;

use drawings::{flower, leaves, petal, window};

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
    leaves: Drawing,
    window: Drawing,
    petal: &'static [Drawing],
}

const fn look(start: u32, flower: Drawing, window: Drawing) -> Look {
    Look {
        start,
        flower,
        leaves: leaves::ONE,
        window,
        petal: &[],
    }
}

const fn open_rose(start: u32, petal: &'static [Drawing]) -> Look {
    Look {
        start,
        flower: flower::OPEN,
        leaves: leaves::TWO,
        window: window::TWO_GUESTS,
        petal,
    }
}

const STORY: [Look; 19] = [
    look(0, flower::BUD, window::DARK),
    look(8, flower::TALL_BUD, window::DARK),
    look(FIRST_RING, flower::ONE_RING, window::DARK),
    look(24, flower::ONE_RING_GROWN, window::DARK),
    look(SECOND_RING, flower::TWO_RINGS, window::DARK),
    look(40, flower::TWO_RINGS_GROWN, window::DARK),
    look(THIRD_RING, flower::THREE_RINGS, window::DARK),
    look(LIGHT, flower::THREE_RINGS, window::ONE_PANE_LIT),
    look(BOTH_PANES, flower::THREE_RINGS, window::BOTH_PANES_LIT),
    look(WINDOW_OPENS, flower::THREE_RINGS, window::OPEN),
    look(FIRST_GUEST, flower::THREE_RINGS, window::ONE_GUEST),
    look(SECOND_GUEST, flower::THREE_RINGS, window::TWO_GUESTS),
    look(PETALS_SPREAD, flower::SPREADING, window::TWO_GUESTS),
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

/// The rose, its petal and the light keep the accent color.
pub(super) const AREAS: [SceneArea; 11] = [
    SceneArea::new(Rect::new(0, 8, 41, 1), Token::TextMuted),
    SceneArea::new(Rect::new(7, 6, 5, 2), Token::Text),
    SceneArea::new(Rect::new(7, 5, 5, 1), Token::TextMuted),
    SceneArea::new(WINDOW, Token::TextMuted).during(0, frame_of(LIGHT) - 1),
    SceneArea::new(WINDOW, Token::Text).during(frame_of(LIGHT), COUNT),
    SceneArea::new(Rect::new(28, 2, 4, 3), Token::TextMuted)
        .during(frame_of(LIGHT), frame_of(BOTH_PANES) - 1),
    SceneArea::new(Rect::new(33, 2, 4, 3), Token::Accent).during(frame_of(LIGHT), COUNT),
    SceneArea::new(Rect::new(28, 2, 4, 3), Token::Accent).during(frame_of(BOTH_PANES), COUNT),
    SceneArea::new(Rect::new(32, 2, 1, 3), Token::Accent).during(frame_of(WINDOW_OPENS), COUNT),
    SceneArea::new(Rect::new(33, 3, 3, 2), Token::Text).during(frame_of(FIRST_GUEST), COUNT),
    SceneArea::new(Rect::new(29, 3, 3, 2), Token::Text).during(frame_of(SECOND_GUEST), COUNT),
];
const WINDOW: Rect = Rect::new(27, 1, 11, 5);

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
    let mut picture = Picture::empty(unicode)
        .with(drawings::SILL)
        .with(drawings::POT)
        .with(look.leaves)
        .with(look.flower)
        .with(look.window);
    let mut index = 0;
    while index < look.petal.len() {
        picture = picture.with(look.petal[index]);
        index += 1;
    }
    picture
}
