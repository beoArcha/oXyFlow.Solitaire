use ratatui::layout::Position;

use super::winter_tests::assert_colors;
use super::{CelebrationId, CelebrationSpec, spec};
use crate::theme::Token;

const DRUM: &str = "◊◊◊";
const DRUM_ROW: usize = 7;
const FLOAT_ROW: usize = 5;
/// The float comes in when the ribbon is gone.
const FLOAT_ENTERS: usize = 4;

/// The token of the topmost area over a cell of the frame at `index`.
fn token_at(scene: &CelebrationSpec, index: usize, column: usize, row: usize) -> Token {
    let cell = |cells: usize| u16::try_from(cells).expect("inside the picture");
    let place = Position::new(cell(column), cell(row));
    let covering = |area: &&super::SceneArea| area.covers(index) && area.cells.contains(place);
    let areas = scene.areas.iter();
    areas
        .rev()
        .find(covering)
        .map_or(Token::Accent, |area| area.token)
}

fn assert_color_in_every_frame(id: CelebrationId, marks: &[char], expected: Token) {
    let scene = spec(id);
    let mut seen = 0;
    for (index, frame) in scene.frames.iter().enumerate() {
        for (row, cells) in frame.unicode.iter().enumerate() {
            for (column, mark) in cells.chars().enumerate() {
                if marks.contains(&mark) {
                    let token = token_at(scene, index, column, row);
                    assert_eq!(token, expected, "frame {index}, row {row}, column {column}");
                    seen += 1;
                }
            }
        }
    }
    assert!(seen > 0, "no {marks:?} in {id:?}");
}

#[test]
fn the_line_of_marigold_avenue_grows_from_one_to_five_drummers() {
    let drummers: Vec<usize> = spec(CelebrationId::MarigoldAvenue)
        .frames
        .iter()
        .map(|frame| frame.unicode[DRUM_ROW].matches(DRUM).count())
        .collect();
    assert!(drummers.is_sorted());
    let mut steps = drummers;
    steps.dedup();
    assert_eq!(steps, [1, 3, 5]);
}

#[test]
fn marigold_avenue_colors_the_dancers_and_the_hills_apart() {
    assert_colors(
        CelebrationId::MarigoldAvenue,
        [
            " A A A        A           A        A A A ",
            " A A A  A       MMM             A  A A A ",
            " A A A   A     MMMMM   MMM     A   A A A ",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
            "  T T T   T T T   T T T   T T T   T T T  ",
            "   TTT     TTT     TTT     TTT     TTT   ",
            "  AAAAA   AAAAA   AAAAA   AAAAA   AAAAA  ",
            "  AAAAA   AAAAA   AAAAA   AAAAA   AAAAA  ",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
        ],
    );
}

#[test]
fn the_float_of_make_room_has_the_color_of_text_at_each_of_its_places() {
    let scene = spec(CelebrationId::MakeRoom);
    for (index, frame) in scene.frames.iter().enumerate().skip(FLOAT_ENTERS) {
        let marks = frame.unicode[FLOAT_ROW].chars().enumerate();
        let places: Vec<usize> = marks
            .filter(|(_, mark)| matches!(mark, '▄' | '█'))
            .map(|(column, _)| column)
            .collect();
        assert!(!places.is_empty(), "frame {index}");
        for column in places {
            let token = token_at(scene, index, column, FLOAT_ROW);
            assert_eq!(token, Token::Text, "frame {index}, column {column}");
        }
    }
}

#[test]
fn the_float_of_make_room_never_colors_the_crowd_beside_it() {
    assert_color_in_every_frame(CelebrationId::MakeRoom, &['▒'], Token::TextMuted);
}

#[test]
fn make_room_colors_the_float_the_crowd_and_the_feathers_apart() {
    assert_colors(
        CelebrationId::MakeRoom,
        [
            "A A A A A A A A A A A A A A A A A A A A A",
            "  A A A  A     A  A A A  A     A  A A A  ",
            "  A A A       A A AAAAA A A       A A A  ",
            "  A A A A     AAAAAAAAAAAAA     A A A A  ",
            "                 AA A AA                 ",
            "             TTTTTTTTTTTTTTT             ",
            " M M        TT T T T T T T TT        M M ",
            " MMM        TTTTTTTTTTTTTTTTT        MMM ",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
        ],
    );
}

#[test]
fn the_lanterns_light_up_one_after_another_and_stay_lit() {
    const LAMP_ROWS: usize = 3;
    let frames = spec(CelebrationId::PaperLanterns).frames;
    let (_, opening) = frames.split_last().expect("frames");
    let lit: Vec<usize> = opening
        .iter()
        .map(|frame| {
            let rows = frame.unicode[..LAMP_ROWS].iter();
            rows.map(|row| row.matches('¤').count()).sum()
        })
        .collect();
    assert!(lit.is_sorted());
    let mut steps = lit;
    steps.dedup();
    assert_eq!(steps, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn paper_lanterns_colors_the_gondola_apart_from_the_bridge_and_the_water() {
    assert_colors(
        CelebrationId::PaperLanterns,
        [
            " A A A    A A A     A     A A A    A A A ",
            " A A A       A      A      A       A A A ",
            "          MMMMMMMMMMMMMMMMMMMMM          ",
            "    MMMMMMMMMMMMM       MMMMMMMMMMMMM    ",
            "MMMMMMMMMM               TTT   MMMMMMMMMM",
            "MMMMMMM     A  TT  TT     T       MMMMMMM",
            "MMMMM      TTTTTTTTTTTTTTTTTTTT     MMMMM",
            "MMMM MM  MMMTTTTTTTTTTTTTTTTTTT  MM MMMM ",
            "  MMM   MMMMM  MMM   MMM   MMMM   MMMM   ",
        ],
    );
}

#[test]
fn the_gondola_of_paper_lanterns_never_colors_the_water() {
    assert_color_in_every_frame(CelebrationId::PaperLanterns, &['≈'], Token::TextMuted);
}

#[test]
fn the_bridge_of_paper_lanterns_hides_the_gondola_and_keeps_its_color() {
    const BRIDGE_ROWS: std::ops::RangeInclusive<usize> = 2..=6;
    let scene = spec(CelebrationId::PaperLanterns);
    let empty_right_side = [
        "█▄▄▄▄          ",
        "▀▀██████▄▄▄    ",
        "     ▀▀██████▄▄",
        "        ▀██████",
        "          █████",
    ];
    for (row, side) in BRIDGE_ROWS.zip(empty_right_side) {
        let first = 41 - side.chars().count();
        for (offset, stone) in side.chars().enumerate().filter(|(_, mark)| *mark != ' ') {
            let column = first + offset;
            for (index, frame) in scene.frames.iter().enumerate() {
                let place = format!("frame {index}, row {row}, column {column}");
                let drawn = frame.unicode[row].chars().nth(column);
                assert_eq!(drawn, Some(stone), "{place}");
                let token = token_at(scene, index, column, row);
                assert_eq!(token, Token::TextMuted, "{place}");
            }
        }
    }
}

#[test]
fn the_clock_of_masks_off_strikes_twelve_before_the_great_mask_winks() {
    let frames = spec(CelebrationId::MasksOff).frames;
    let strikes = |index: usize| frames[index].unicode[0].contains("XII");
    let first = (0..frames.len()).find(|index| strikes(*index));
    assert_eq!(first, Some(3));
    let eye_row = |index: usize| frames[index].unicode[4];
    let wink = (1..frames.len()).find(|index| eye_row(*index) != eye_row(0));
    assert_eq!(wink, Some(4));
}

#[test]
fn the_thrown_masks_and_the_confetti_of_masks_off_keep_the_accent_color() {
    assert_color_in_every_frame(CelebrationId::MasksOff, &['∞', '▪', '·'], Token::Accent);
}

#[test]
fn masks_off_colors_the_guests_apart_from_the_hall() {
    assert_colors(
        CelebrationId::MasksOff,
        [
            "A A A  A   A  AAAA AAA AAAA  A   A  A A A",
            "A A A   A     AAAAAAAAAAAAA     A   A A A",
            "           A   AAAAAAAAAAA   A           ",
            "A A A   TTT      AA   AA      TTT   A A A",
            "M M M   TTT   TTT   A   TTT   TTT   M M M",
            "MMMMM    T     T         T     T    MMMMM",
            "  M      T   AAAAA  A  AAAAA   T      M  ",
            " MMM    T T AAAAAAA   AAAAAAA T T    MMM ",
            "M M M M M M M M M M M M M M M M M M M M M",
        ],
    );
}
