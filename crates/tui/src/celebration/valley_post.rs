//! "Postmark Over the Valley": a letter does not wait for the postman. It hops to the edge of the
//! valley, leaps over it to the other house and gets its postmark there.

mod drawings;

use ratatui::layout::Rect;

use super::CelebrationFrame;
use super::playback::{Pace, note_time};
use super::scene::SceneArea;
use super::stage::{Drawing, Picture, frames_of};
use crate::theme::Token;

/// The moments of the story in sixteenth notes of the piece, which has 12 in a bar.
pub(super) mod moment {
    pub const SETS_OFF: u32 = 24;
    pub const ANSWER: u32 = 60;
    pub const LEAP: u32 = 72;
    pub const TOP_OF_LEAP: u32 = 78;
    pub const WAY_DOWN: u32 = 84;
    pub const LANDING: u32 = 114;
    pub const CLOSE_UP: u32 = 120;
    pub const POSTMARK: u32 = 138;
    pub const END: u32 = 144;
}
use moment::*;

/// Quarter notes per minute of the piece.
const TEMPO: u32 = 168;
/// Sixteenth notes from one strong beat to the next.
pub(super) const STRONG_BEAT: u32 = 6;

/// The place of the letter from `start` on.
#[derive(Clone, Copy)]
struct Step {
    start: u32,
    column: usize,
    row: usize,
}

const fn step(start: u32, column: usize, row: usize) -> Step {
    Step { start, column, row }
}

/// Row 4 is the ground. Before the leap the letter takes a run-up, and on its way down the wind
/// lifts it twice.
const STEPS: [Step; 38] = [
    step(0, 8, 4),
    step(3, 8, 3),
    step(6, 8, 4),
    step(9, 8, 3),
    step(12, 8, 4),
    step(15, 8, 2),
    step(18, 8, 4),
    step(21, 8, 2),
    step(SETS_OFF, 8, 4),
    step(27, 9, 3),
    step(30, 9, 4),
    step(33, 10, 3),
    step(36, 10, 4),
    step(39, 10, 3),
    step(42, 10, 4),
    step(45, 9, 3),
    step(48, 9, 4),
    step(51, 8, 3),
    step(54, 8, 4),
    step(ANSWER, 8, 4),
    step(63, 9, 3),
    step(66, 9, 4),
    step(69, 10, 3),
    step(LEAP, 10, 4),
    step(75, 14, 1),
    step(TOP_OF_LEAP, 18, 0),
    step(81, 19, 0),
    step(WAY_DOWN, 20, 1),
    step(87, 21, 2),
    step(90, 22, 1),
    step(93, 23, 1),
    step(96, 24, 2),
    step(99, 25, 3),
    step(102, 25, 2),
    step(105, 26, 2),
    step(108, 27, 3),
    step(111, 28, 3),
    step(LANDING, 28, 4),
];

/// What lies over the letter in the close picture, from its time on.
const CLOSE_UPS: [(u32, Option<Drawing>); 4] = [
    (CLOSE_UP, None),
    (126, Some(drawings::STAMPER_ABOVE)),
    (132, Some(drawings::STAMPER_NEAR)),
    (POSTMARK, Some(drawings::POSTMARK)),
];
const COUNT: usize = STEPS.len() + CLOSE_UPS.len();

const LEFT_HOUSE: usize = 0;
const RIGHT_HOUSE: usize = 34;
/// The window inside the drawing of a house.
const HOUSE_WINDOW: usize = 2;
const LAST_STEP: usize = STEPS.len() - 1;

/// The small letter, the notes, the lit windows, the heart and the postmark keep the accent color.
pub(super) const AREAS: [SceneArea; 13] = [
    SceneArea::new(Rect::new(0, 7, 41, 2), Token::TextMuted).during(0, LAST_STEP),
    SceneArea::new(Rect::new(0, 4, 7, 3), Token::Text).during(0, LAST_STEP),
    SceneArea::new(Rect::new(34, 4, 7, 3), Token::Text).during(0, LAST_STEP),
    SceneArea::new(Rect::new(2, 6, 1, 1), Token::Accent)
        .during(frame_of(SETS_OFF), frame_of(ANSWER) - 1),
    SceneArea::new(Rect::new(2, 6, 1, 1), Token::Accent).during(frame_of(WAY_DOWN), LAST_STEP),
    SceneArea::new(Rect::new(36, 6, 1, 1), Token::Accent).during(frame_of(ANSWER), LAST_STEP),
    SceneArea::new(Rect::new(3, 0, 35, 9), Token::Text).during(STEPS.len(), COUNT),
    SceneArea::new(Rect::new(5, 3, 7, 1), Token::TextMuted).during(STEPS.len(), COUNT),
    SceneArea::new(Rect::new(5, 5, 9, 1), Token::TextMuted).during(STEPS.len(), COUNT),
    SceneArea::new(Rect::new(5, 7, 11, 1), Token::TextMuted).during(STEPS.len(), COUNT),
    SceneArea::new(Rect::new(27, 1, 9, 6), Token::TextMuted).during(STEPS.len(), COUNT),
    SceneArea::new(Rect::new(28, 2, 7, 4), Token::Accent).during(STEPS.len(), COUNT),
    SceneArea::new(Rect::new(15, 1, 11, 3), Token::Accent).during(COUNT - 1, COUNT),
];

pub(super) const FRAMES: [CelebrationFrame; COUNT] = frames_of!(pictures, COUNT);

pub(super) const PACE: Pace = Pace::Music {
    starts: &starts(),
    length: note_time(END, TEMPO),
};

const fn start_of(index: usize) -> u32 {
    if index < STEPS.len() {
        STEPS[index].start
    } else {
        CLOSE_UPS[index - STEPS.len()].0
    }
}

const fn starts() -> [std::time::Duration; COUNT] {
    let mut starts = [std::time::Duration::ZERO; COUNT];
    let mut index = 0;
    while index < COUNT {
        starts[index] = note_time(start_of(index), TEMPO);
        index += 1;
    }
    starts
}

/// The index of the frame that begins at `start`.
const fn frame_of(start: u32) -> usize {
    let mut index = 0;
    while start_of(index) < start {
        index += 1;
    }
    index
}

const fn pictures(unicode: bool) -> [Picture; COUNT] {
    let mut pictures = [Picture::empty(unicode); COUNT];
    let mut index = 0;
    while index < COUNT {
        pictures[index] = if index < STEPS.len() {
            over_the_valley(index, unicode)
        } else {
            close_up(CLOSE_UPS[index - STEPS.len()].1, unicode)
        };
        index += 1;
    }
    pictures
}

const fn over_the_valley(index: usize, unicode: bool) -> Picture {
    let Step { start, column, row } = STEPS[index];
    let left_sings = SETS_OFF <= start && start < ANSWER || WAY_DOWN <= start;
    let second_beat = (start / STRONG_BEAT) % 2 == 1;
    let mut picture = Picture::empty(unicode).with(drawings::VALLEY);
    picture = with_house(picture, LEFT_HOUSE, left_sings);
    picture = with_house(picture, RIGHT_HOUSE, ANSWER <= start);
    if left_sings {
        let (column, row) = if second_beat { (4, 2) } else { (2, 3) };
        picture = picture.with(drawings::NOTE.at(column, row));
    }
    if ANSWER <= start {
        let (column, row) = if second_beat { (36, 2) } else { (38, 3) };
        picture = picture.with(drawings::NOTE.at(column, row));
    }
    with_trail(picture, index).with(drawings::LETTER.at(column, row))
}

const fn with_house(picture: Picture, column: usize, sings: bool) -> Picture {
    let window = if sings {
        drawings::LIT_WINDOW
    } else {
        drawings::DARK_WINDOW
    };
    picture
        .with(drawings::HOUSE.at(column, 4))
        .with(window.at(column + HOUSE_WINDOW, 6))
}

/// Dots where the middle of the flying letter was two, three and four steps ago.
const fn with_trail(mut picture: Picture, index: usize) -> Picture {
    let takes_off = frame_of(LEAP);
    if index <= takes_off || LAST_STEP <= index {
        return picture;
    }
    let mut passed = if index < takes_off + 3 {
        takes_off - 1
    } else {
        index - 4
    };
    while passed <= index - 2 {
        let Step { column, row, .. } = STEPS[passed];
        picture = picture.with(drawings::TRAIL.at(column + 2, row + 1));
        passed += 1;
    }
    picture
}

const fn close_up(over_letter: Option<Drawing>, unicode: bool) -> Picture {
    let picture = Picture::empty(unicode)
        .with(drawings::ENVELOPE)
        .with(drawings::ADDRESS)
        .with(drawings::STAMP);
    match over_letter {
        Some(drawing) => picture.with(drawing),
        None => picture,
    }
}
