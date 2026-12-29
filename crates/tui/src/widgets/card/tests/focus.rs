use oxysol_core::{Rank, Suit};
use ratatui::style::Color;

use super::*;
use crate::caps::ColorDepth;
use crate::settings::{AuraStyle, CardFaceTint, ColorVision};
use crate::widgets::aura::{Role, side_symbol};

const FOCUS_SIZES: [(u16, u16); 5] = [(13, 11), (11, 9), (9, 7), (7, 6), (7, 5)];

fn focused() -> Mark {
    Mark {
        focus: true,
        ..Mark::default()
    }
}

fn carried() -> Mark {
    Mark {
        selected: true,
        ..Mark::default()
    }
}

fn target() -> Mark {
    Mark {
        target: true,
        ..Mark::default()
    }
}

fn hinted() -> Mark {
    Mark {
        hint: Some(Hint::Source),
        ..Mark::default()
    }
}

fn felt_cells(buf: &Buffer, area: Rect, felt: Color) -> Vec<(u16, u16)> {
    (area.top()..area.bottom())
        .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
        .filter(|(x, y)| buf[(*x, *y)].bg == felt)
        .collect()
}

fn all_cells_have_bg(buf: &Buffer, area: Rect, expected: Color) -> Vec<(u16, u16, Color)> {
    (area.top()..area.bottom())
        .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
        .filter(|(x, y)| buf[(*x, *y)].bg != expected)
        .map(|(x, y)| (x, y, buf[(x, y)].bg))
        .collect()
}

#[test]
fn focused_card_shows_no_felt_inside_its_rectangle() {
    for mode in MODES {
        let fixture = Fixture::new(mode);
        let Some(felt) = fixture.theme.style(Token::TableText, Token::Table).bg else {
            unreachable!("the theme paints the felt")
        };
        for size in FOCUS_SIZES {
            for (kind, face) in [
                ("up", Face::Up(card(Rank::Nine, Suit::Hearts))),
                ("down", Face::Down),
            ] {
                let (buf, area) = padded_face(mode, size, (face, focused(), None));
                let leaked = felt_cells(&buf, area, felt);
                assert!(
                    leaked.is_empty(),
                    "{mode:?} {size:?} focused {kind}: felt inside the card at {leaked:?}"
                );
            }
        }
    }
}

fn assert_slot_keeps_felt(fixture: &Fixture, id: ThemeId, mode: GlyphMode, felt: Color) {
    let marks = [
        ("focus", focused()),
        ("carried", carried()),
        ("target", target()),
        ("hint", hinted()),
    ];
    for placeholder in [Placeholder::None, Placeholder::Ace] {
        for size in FOCUS_SIZES {
            for (name, mark) in marks {
                let area = Rect::new(0, 0, size.0, size.1);
                let mut buf = Buffer::empty(area);
                draw(
                    &mut buf,
                    area,
                    Face::Slot(placeholder),
                    mark,
                    None,
                    &fixture.ctx(),
                );
                let wrong = all_cells_have_bg(&buf, area, felt);
                assert!(
                    wrong.is_empty(),
                    "{id:?} {mode:?} {placeholder:?} {size:?} {name}: slot cell not felt: {wrong:?}"
                );
            }
        }
    }
}

#[test]
fn focused_empty_slot_keeps_the_felt_behind_its_frame_and_interior() {
    for id in ThemeId::ALL {
        for mode in MODES {
            let fixture = Fixture {
                theme: Theme::new(id, TRUE_COLOR.color),
                glyphs: Glyphs::new(mode),
                settings: Settings::default(),
            };
            let felt = fixture.theme.color(Token::Table);
            assert_slot_keeps_felt(&fixture, id, mode, felt);
        }
    }
}

#[test]
fn focused_carried_and_target_empty_slots_stay_distinct_without_color() {
    let states = [
        ("focus", focused()),
        ("carried", carried()),
        ("target", target()),
    ];
    for mode in MODES {
        let fixture = Fixture {
            theme: Theme::new(ThemeId::Dracula, ColorDepth::TrueColor)
                .with_color_vision(ColorVision::Monochrome),
            glyphs: Glyphs::new(mode),
            settings: Settings {
                color_vision: ColorVision::Monochrome,
                ..Settings::default()
            },
        };
        let rendered: Vec<_> = states
            .into_iter()
            .map(|(name, mark)| {
                let area = Rect::new(0, 0, 9, 7);
                let mut buf = Buffer::empty(area);
                draw(
                    &mut buf,
                    area,
                    Face::Slot(Placeholder::Ace),
                    mark,
                    None,
                    &fixture.ctx(),
                );
                (name, rows(&buf, area))
            })
            .collect();
        let focus_top = &rendered[0].1[0];
        let (corner, mark) = if mode == GlyphMode::Unicode {
            ("╔", "►")
        } else {
            ("@", ">")
        };
        assert!(focus_top.starts_with(corner) && focus_top.contains(mark));
        for (i, (first, first_grid)) in rendered.iter().enumerate() {
            for (second, second_grid) in &rendered[i + 1..] {
                assert_ne!(first_grid, second_grid, "{mode:?}: {first} == {second}");
            }
        }
    }
}

#[test]
fn marked_face_up_cards_keep_paper_behind_frame_and_marks_in_every_theme() {
    let marks = [
        ("focus", focused()),
        ("carried", carried()),
        ("target", target()),
        ("hint", hinted()),
        (
            "focus+target",
            Mark {
                focus: true,
                target: true,
                ..Mark::default()
            },
        ),
    ];
    for id in ThemeId::ALL {
        for tint in CardFaceTint::ALL {
            for mode in MODES {
                let fixture = Fixture {
                    theme: Theme::new(id, TRUE_COLOR.color),
                    glyphs: Glyphs::new(mode),
                    settings: Settings {
                        card_face: tint,
                        ..Settings::default()
                    },
                };
                let paper = fixture
                    .theme
                    .card_face_style(tint, Token::CardBlack)
                    .bg
                    .unwrap_or(Color::Reset);
                for (name, mark) in marks {
                    let area = Rect::new(0, 0, 9, 7);
                    let mut buf = Buffer::empty(area);
                    draw(
                        &mut buf,
                        area,
                        Face::Up(card(Rank::Queen, Suit::Hearts)),
                        mark,
                        None,
                        &fixture.ctx(),
                    );
                    let wrong = all_cells_have_bg(&buf, area, paper);
                    assert!(
                        wrong.is_empty(),
                        "{id:?} {tint:?} {mode:?} {name}: non-paper cells {wrong:?}"
                    );
                }
                let fanned_area = Rect::new(0, 0, 9, 7);
                let mut fanned = Buffer::empty(fanned_area);
                draw_fanned(
                    &mut fanned,
                    fanned_area,
                    3,
                    (Face::Up(card(Rank::Jack, Suit::Spades)), carried()),
                    &fixture.ctx(),
                );
                let wrong = all_cells_have_bg(&fanned, fanned_area, paper);
                assert!(
                    wrong.is_empty(),
                    "{id:?} {tint:?} {mode:?} fanned carried: non-paper cells {wrong:?}"
                );
            }
        }
    }
}

#[test]
fn face_down_card_keeps_its_existing_frame_ground() {
    let fixture = Fixture::new(GlyphMode::Unicode);
    let surface = fixture.theme.color(Token::Surface);
    let table = fixture.theme.color(Token::Table);
    for (mark, expected) in [
        (focused(), surface),
        (carried(), table),
        (target(), table),
        (hinted(), table),
    ] {
        let area = Rect::new(0, 0, 9, 7);
        let mut buf = Buffer::empty(area);
        draw(&mut buf, area, Face::Down, mark, None, &fixture.ctx());
        assert_eq!(buf[(1, 0)].bg, expected, "{mark:?}");
        assert_eq!(buf[(0, 3)].bg, expected, "{mark:?}");
    }
}

#[test]
fn unfocused_card_keeps_its_paper_and_suit_ink_only() {
    let fixture = Fixture::new(GlyphMode::Unicode);
    let expected = fixture
        .theme
        .card_face_style(CardFaceTint::Theme, Token::CardRed);
    let area = Rect::new(0, 0, 9, 7);
    let mut buf = Buffer::empty(area);
    draw(
        &mut buf,
        area,
        Face::Up(card(Rank::Queen, Suit::Hearts)),
        Mark::default(),
        None,
        &fixture.ctx(),
    );
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &buf[(x, y)];
            assert_eq!(cell.bg, expected.bg.unwrap_or(Color::Reset));
            if cell.symbol() != " " {
                assert_eq!(cell.fg, expected.fg.unwrap_or(Color::Reset));
            }
        }
    }
}

#[test]
fn focus_carried_and_target_are_distinct_without_color_in_monochrome_and_ascii() {
    let states = [
        ("focus", focused()),
        ("carried", carried()),
        ("target", target()),
    ];
    for depth in [ColorDepth::TrueColor, ColorDepth::Ansi16] {
        for mode in MODES {
            let fixture = Fixture {
                theme: Theme::new(ThemeId::Dark, depth).with_color_vision(ColorVision::Monochrome),
                glyphs: Glyphs::new(mode),
                settings: Settings {
                    color_vision: ColorVision::Monochrome,
                    ..Settings::default()
                },
            };
            let rendered: Vec<_> = states
                .into_iter()
                .map(|(name, mark)| {
                    let area = Rect::new(0, 0, 9, 7);
                    let mut buf = Buffer::empty(area);
                    draw(
                        &mut buf,
                        area,
                        Face::Up(card(Rank::Queen, Suit::Hearts)),
                        mark,
                        None,
                        &fixture.ctx(),
                    );
                    (name, rows(&buf, area))
                })
                .collect();
            for (i, (first, first_grid)) in rendered.iter().enumerate() {
                for (second, second_grid) in &rendered[i + 1..] {
                    assert_ne!(
                        first_grid, second_grid,
                        "{depth:?} {mode:?}: {first} and {second} look identical without color"
                    );
                }
            }
            for style in [AuraStyle::Halo, AuraStyle::Frame] {
                let symbols = [Role::Focus, Role::Carry, Role::Target]
                    .map(|role| side_symbol(&fixture.glyphs, style, role));
                assert!(symbols[0].is_some() && symbols[1].is_some() && symbols[2].is_some());
                assert_ne!(symbols[0], symbols[1], "{mode:?} {style:?}");
                assert_ne!(symbols[0], symbols[2], "{mode:?} {style:?}");
                assert_ne!(symbols[1], symbols[2], "{mode:?} {style:?}");
            }
        }
    }
}
