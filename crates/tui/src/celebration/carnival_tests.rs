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
