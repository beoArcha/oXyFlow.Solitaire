//! The wins of Valentine's Day: the story at the times of the music, and the pictures.

use std::time::Duration;

use super::playback::note_time;
use super::stage::{Drawing, Picture, frames_of};
use super::street_light::moment as rose;
use super::valley_post::{STRONG_BEAT, moment as post};
use super::winter_tests::assert_colors;
use super::{CelebrationFrame, CelebrationId, FRAME_STEP, Pace, spec};
use crate::clock::INTERFACE_TICK;

const WINS: [CelebrationId; 2] = [CelebrationId::StreetLight, CelebrationId::ValleyPost];
const ROSE_TEMPO: u32 = 130;
const LETTER_TEMPO: u32 = 168;
const LETTER_TOP: [&str; 2] = ["┌───┐", "+---+"];
const LETTER_BOTTOM: [&str; 2] = ["└───┘", "+---+"];
const ROW_ABOVE_GROUND: usize = 6;
const PANE_CELLS: usize = 35;

fn score(id: CelebrationId) -> (&'static [Duration], Duration) {
    match spec(id).pace {
        Pace::Music { starts, length } => (starts, length),
        Pace::Steady => panic!("{id:?} has no times of its own"),
    }
}

/// The frame on the screen at the note `sixteenths` after the start; it must begin with that note.
fn beginning_at(id: CelebrationId, sixteenths: u32, tempo: u32) -> &'static CelebrationFrame {
    let time = note_time(sixteenths, tempo);
    let frames = spec(id).frames;
    let (index, _) = spec(id).pace.frame_at(frames.len(), time, false);
    assert_eq!(score(id).0[index], time, "{id:?} has no change at {time:?}");
    &frames[index]
}

fn before(id: CelebrationId, sixteenths: u32, tempo: u32) -> &'static CelebrationFrame {
    let time = note_time(sixteenths, tempo) - Duration::from_millis(1);
    let frames = spec(id).frames;
    &frames[spec(id).pace.frame_at(frames.len(), time, false).0]
}

fn marks(lines: &[&str], mark: char) -> usize {
    lines.iter().map(|line| line.matches(mark).count()).sum()
}

/// Asserts that `seen` is false before the note and true from it on, in both drawing modes.
fn assert_begins(
    id: CelebrationId,
    (sixteenths, tempo): (u32, u32),
    unicode: impl Fn(&[&str]) -> bool,
    ascii: impl Fn(&[&str]) -> bool,
) {
    let (old, new) = (
        before(id, sixteenths, tempo),
        beginning_at(id, sixteenths, tempo),
    );
    assert!(!unicode(old.unicode) && !ascii(old.ascii), "too early");
    assert!(unicode(new.unicode) && ascii(new.ascii), "missing: {new:?}");
}

#[test]
fn the_moments_of_both_stories_stand_at_the_times_of_the_pieces() {
    let rose_moments = [
        (rose::FIRST_RING, 1_847),
        (rose::SECOND_RING, 3_693),
        (rose::THIRD_RING, 5_539),
        (rose::LIGHT, 7_385),
        (rose::FIRST_GUEST, 10_154),
        (rose::PETALS_SPREAD, 11_077),
        (rose::ROSE_OPEN, 11_770),
        (rose::PETAL_FALLS, 12_924),
        (rose::PETAL_LANDS, 14_308),
        (rose::END, 14_770),
    ];
    let letter_moments = [
        (post::SETS_OFF, 2_143),
        (post::ANSWER, 5_358),
        (post::LEAP, 6_429),
        (post::TOP_OF_LEAP, 6_965),
        (post::WAY_DOWN, 7_500),
        (post::LANDING, 10_179),
        (post::CLOSE_UP, 10_715),
        (post::POSTMARK, 12_322),
        (post::END, 12_858),
    ];
    for (moment, ms) in rose_moments {
        assert_eq!(note_time(moment, ROSE_TEMPO), Duration::from_millis(ms));
    }
    for (moment, ms) in letter_moments {
        assert_eq!(note_time(moment, LETTER_TEMPO), Duration::from_millis(ms));
    }
}

#[test]
fn every_picture_stands_at_least_one_tick_and_the_last_one_until_the_piece_ends() {
    for (id, end, tempo) in [
        (CelebrationId::StreetLight, rose::END, ROSE_TEMPO),
        (CelebrationId::ValleyPost, post::END, LETTER_TEMPO),
    ] {
        let (starts, length) = score(id);
        let pace = spec(id).pace;
        let last = spec(id).static_index();
        assert_eq!(starts.len(), spec(id).frames.len());
        assert_eq!(starts[0], Duration::ZERO);
        assert_eq!(length, note_time(end, tempo));
        let ends = starts[1..].iter().chain([&length]);
        for (index, (start, end)) in starts.iter().zip(ends).enumerate() {
            assert!(*end - *start >= FRAME_STEP, "{id:?} frame {index}");
        }
        let count = starts.len();
        let just_before = length - Duration::from_millis(1);
        assert_eq!(pace.frame_at(count, just_before, false), (last, false));
        assert_eq!(pace.frame_at(count, length, false), (last, true));
        assert_eq!(pace.frame_at(count, Duration::ZERO, true), (last, true));
        assert_eq!(pace.next_change(Duration::ZERO), Some(starts[1]));
        assert_eq!(pace.next_change(starts[last]), Some(length));
        assert_eq!(pace.next_change(length), None);
    }
    assert_eq!(FRAME_STEP, INTERFACE_TICK);
}

#[test]
fn a_ring_of_petals_opens_with_each_bar_and_the_rose_with_the_second_stroke() {
    let petals = |frame: &CelebrationFrame| {
        let rose = |lines: &'static [&'static str]| -> usize {
            let cells = lines[..5].iter().flat_map(|line| line.chars().take(15));
            cells.filter(|mark| *mark != ' ').count()
        };
        (rose(frame.unicode), rose(frame.ascii))
    };
    for moment in [
        rose::FIRST_RING,
        rose::SECOND_RING,
        rose::THIRD_RING,
        rose::PETALS_SPREAD,
        rose::ROSE_OPEN,
    ] {
        let old = petals(before(CelebrationId::StreetLight, moment, ROSE_TEMPO));
        let new = petals(beginning_at(CelebrationId::StreetLight, moment, ROSE_TEMPO));
        assert!(old.0 < new.0, "unicode at {moment}: {old:?} {new:?}");
        assert!(old.1 <= new.1, "ascii at {moment}: {old:?} {new:?}");
    }
}

#[test]
fn the_light_and_then_two_people_come_with_the_bell() {
    let at = |moment| (moment, ROSE_TEMPO);
    let guests = |count| {
        (
            move |lines: &[&str]| marks(lines, '•') == count,
            move |lines: &[&str]| marks(lines, 'o') == count,
        )
    };
    assert_begins(
        CelebrationId::StreetLight,
        at(rose::LIGHT),
        |lines| marks(lines, '▒') > 0,
        |lines| marks(lines, ':') == PANE_CELLS,
    );
    for (moment, count) in [(rose::FIRST_GUEST, 1), (rose::SECOND_GUEST, 2)] {
        let (unicode, ascii) = guests(count);
        assert_begins(CelebrationId::StreetLight, at(moment), unicode, ascii);
    }
}

#[test]
fn one_petal_leaves_the_open_rose_and_lands_on_the_sill_with_the_last_clap() {
    let id = CelebrationId::StreetLight;
    let changes = |old: &CelebrationFrame, new: &CelebrationFrame| {
        old.unicode[..3] == new.unicode[..3] && old.unicode[3] != new.unicode[3]
    };
    let falls = beginning_at(id, rose::PETAL_FALLS, ROSE_TEMPO);
    assert!(changes(before(id, rose::PETAL_FALLS, ROSE_TEMPO), falls));
    assert_begins(
        id,
        (rose::PETAL_LANDS, ROSE_TEMPO),
        |lines| lines[7].contains("▄▄"),
        |lines| lines[7].contains("()"),
    );
    let landed = beginning_at(id, rose::PETAL_LANDS, ROSE_TEMPO);
    assert_eq!(landed, spec(id).static_frame());
}

#[test]
fn the_letter_touches_the_ground_on_every_strong_beat_until_it_leaps() {
    let id = CelebrationId::ValleyPost;
    for beat in 0..=post::LEAP / STRONG_BEAT {
        let time = note_time(beat * STRONG_BEAT, LETTER_TEMPO);
        let (index, _) = spec(id).pace.frame_at(spec(id).frames.len(), time, false);
        let frame = &spec(id).frames[index];
        assert!(frame.unicode[ROW_ABOVE_GROUND].contains(LETTER_BOTTOM[0]));
        assert!(frame.ascii[ROW_ABOVE_GROUND].contains(LETTER_BOTTOM[1]));
    }
}

#[test]
fn the_letter_is_highest_with_the_highest_note_and_lands_with_the_stroke_of_the_band() {
    let id = CelebrationId::ValleyPost;
    assert_begins(
        id,
        (post::TOP_OF_LEAP, LETTER_TEMPO),
        |lines| lines[0].contains(LETTER_TOP[0]),
        |lines| lines[0].contains(LETTER_TOP[1]),
    );
    assert_begins(
        id,
        (post::WAY_DOWN, LETTER_TEMPO),
        |lines| lines[1].contains(LETTER_TOP[0]),
        |lines| lines[1].contains(LETTER_TOP[1]),
    );
    assert_begins(
        id,
        (post::LANDING, LETTER_TEMPO),
        |lines| lines[ROW_ABOVE_GROUND].contains(LETTER_BOTTOM[0]),
        |lines| lines[ROW_ABOVE_GROUND].contains(LETTER_BOTTOM[1]),
    );
}

#[test]
fn the_houses_sing_in_turn_and_then_together() {
    let id = CelebrationId::ValleyPost;
    let lit = |lines: &[&str], mark: char| -> Vec<usize> {
        let windows = lines[ROW_ABOVE_GROUND].chars().enumerate();
        windows
            .filter(|(_, cell)| *cell == mark)
            .map(|(column, _)| column)
            .collect()
    };
    for (moment, windows) in [
        (0, vec![]),
        (post::SETS_OFF, vec![2]),
        (post::ANSWER, vec![36]),
        (post::WAY_DOWN, vec![2, 36]),
    ] {
        let frame = beginning_at(id, moment, LETTER_TEMPO);
        assert_eq!(lit(frame.unicode, '■'), windows);
        assert_eq!(lit(frame.ascii, '#'), windows);
        assert_eq!(marks(frame.unicode, '♪'), windows.len());
    }
}

#[test]
fn the_picture_comes_close_and_the_postmark_falls_on_the_last_strong_beat() {
    let id = CelebrationId::ValleyPost;
    assert_begins(
        id,
        (post::CLOSE_UP, LETTER_TEMPO),
        |lines| lines[2].contains("▄█▄ ▄█▄"),
        |lines| lines[3].contains("( V )"),
    );
    assert_begins(
        id,
        (post::POSTMARK, LETTER_TEMPO),
        |lines| marks(lines, '≈') == 15,
        |lines| marks(lines, '~') == 15,
    );
    let marked = beginning_at(id, post::POSTMARK, LETTER_TEMPO);
    assert_eq!(marked, spec(id).static_frame());
}

#[test]
fn no_frame_of_valentines_day_holds_the_sign_of_a_suit() {
    for id in WINS {
        for (index, frame) in spec(id).frames.iter().enumerate() {
            for line in frame.unicode.iter().chain(frame.ascii) {
                let suit = line.chars().find(|mark| "♠♣♥♦♤♧♡♢".contains(*mark));
                assert_eq!(suit, None, "{id:?} frame {index}");
            }
        }
    }
}

#[test]
fn the_last_picture_of_the_rose() {
    let last = spec(CelebrationId::StreetLight).static_frame();
    assert_eq!(
        last.unicode,
        [
            "    ▄▄▀▀▀▀▄▄ ▄         ┌───────────────┐ ",
            "  ▄█▓▄▀▀█▓▄▀▓██        │▒▒▒▒▒▒▒▒▒▄███▄▒│ ",
            "  ▀█▄▀▄█▄▄▀▓██         │▒▄███▄▒▒▀▀▀▀▀▀▀│ ",
            "   ▀▀██▓▓█▀█▀          │▒██▀•  ▒  •▐█▌▒│ ",
            "      ▀▄█▄▀        ·   │▒██   ▒▒▒  ▐█▌▒│ ",
            "  ▄██▄  █ ▄███▀        │▄█████▄▒▄█████▄│ ",
            "   ▀▀█▄▄█▄█▀▀     ·    └───────────────┘ ",
            "     ▀█████▀        ▄▄                   ",
            "▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀",
        ]
    );
    assert_eq!(
        last.ascii,
        [
            "      .@@@@. ,         +---------------+ ",
            "   @@'.--.'@@\\         |         .###. | ",
            "  (@@( (@ )@(@@        | .@@@.  =======| ",
            "   `@@`--'@@@'         | @@ o>   <o %) | ",
            "      '\\|/'        .   | @@ -)   (- %  | ",
            "   .%%, | ,%%.         |/#####\\ /#####\\| ",
            "    '%%\\|/%%'     .    +---------------+ ",
            "     \\#####/        ()                   ",
            "=========================================",
        ]
    );
}

#[test]
fn the_last_picture_of_the_letter() {
    let last = spec(CelebrationId::ValleyPost).static_frame();
    assert_eq!(
        last.unicode,
        [
            "   ┌─────────────────────────────────┐   ",
            "   │           ▄▀▀▀▄ ≈≈≈≈≈ ┌·······┐ │   ",
            "   │           █ • █ ≈≈≈≈≈ ·▄█▄ ▄█▄· │   ",
            "   │ ▬▬▬▬▬▬▬   ▀▄▄▄▀ ≈≈≈≈≈ ·███████· │   ",
            "   │                       ·▀█████▀· │   ",
            "   │ ▬▬▬▬▬▬▬▬▬             ·  ▀█▀  · │   ",
            "   │                       └·······┘ │   ",
            "   │ ▬▬▬▬▬▬▬▬▬▬▬                     │   ",
            "   └─────────────────────────────────┘   ",
        ]
    );
    assert_eq!(
        last.ascii,
        [
            "   +---------------------------------+   ",
            "   |           .---. ~~~~~ +.......+ |   ",
            "   |           ( o ) ~~~~~ :  _ _  : |   ",
            "   | _______   '---' ~~~~~ : ( V ) : |   ",
            "   |                       :  \\ /  : |   ",
            "   | _________             :   V   : |   ",
            "   |                       +.......+ |   ",
            "   | ___________                     |   ",
            "   +---------------------------------+   ",
        ]
    );
}

#[test]
fn the_rose_and_the_light_have_the_accent_the_leaves_are_green_and_the_people_stand_out() {
    assert_colors(
        CelebrationId::StreetLight,
        [
            "    AAAAAAAA A         TTTTTTTTTTTTTTTTT ",
            "  AAAAAAAAAAAAA        TAAAAAAAAATTTTTAT ",
            "  AAAAAAAAAAAA         TATTTTTAATTTTTTTT ",
            "   AAAAAAAAAA          TATTTT  A  TTTTAT ",
            "      SSSSS        A   TATT   AAA  TTTAT ",
            "  SSSS  S SSSSS        TMMMMMMMAMMMMMMMT ",
            "   SSSSSSSSSS     A    TTTTTTTTTTTTTTTTT ",
            "     TTTTTTT        AA                   ",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
        ],
    );
}

#[test]
fn the_heart_and_the_postmark_have_the_accent_and_the_envelope_the_color_of_text() {
    assert_colors(
        CelebrationId::ValleyPost,
        [
            "   TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT   ",
            "   T           AAAAA AAAAA MMMMMMMMM T   ",
            "   T           A A A AAAAA MAAA AAAM T   ",
            "   T MMMMMMM   AAAAA AAAAA MAAAAAAAM T   ",
            "   T                       MAAAAAAAM T   ",
            "   T MMMMMMMMM             M  AAA  M T   ",
            "   T                       MMMMMMMMM T   ",
            "   T MMMMMMMMMMM                     T   ",
            "   TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT   ",
        ],
    );
}

#[test]
fn a_blank_of_a_drawing_shows_what_lies_behind_it() {
    const WALL: Drawing = Drawing {
        column: 1,
        row: 2,
        unicode: &["░░░"],
        ascii: &[":::"],
    };
    const ARCH: Drawing = Drawing {
        column: 1,
        row: 2,
        unicode: &["█ █"],
        ascii: &["# #"],
    };
    const fn pictures(unicode: bool) -> [Picture; 1] {
        [Picture::empty(unicode).with(WALL).with(ARCH)]
    }
    const FRAMES: [CelebrationFrame; 1] = frames_of!(pictures, 1);
    assert_eq!(FRAMES[0].unicode[2].trim_end(), " █░█");
    assert_eq!(FRAMES[0].ascii[2].trim_end(), " #:#");
}
