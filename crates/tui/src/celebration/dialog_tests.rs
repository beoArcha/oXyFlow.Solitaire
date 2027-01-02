use std::time::{Duration, Instant};

use oxysol_core::{DrawCount, Variant};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

use super::fireworks::FIREWORKS;
use super::{CelebrationFrame, CelebrationId, FRAME_STEP, Pace, spec};
use crate::Modal;
use crate::audio::AudioStatus;
use crate::glyphs::Glyphs;
use crate::i18n::{self, Locale, t};
use crate::layout::InterfaceSize;
use crate::settings::{GlyphMode, Settings};
use crate::test_support::TRUE_COLOR;
use crate::theme::{Theme, Token};
use crate::view::ViewCtx;
use crate::widgets::overlay::{self, BoardView, PersonalBest, WinDialog, WinState, WinSummary};

const AREA: Rect = Rect::new(0, 0, 100, 30);
pub(super) const LAST: usize = FIREWORKS.len() - 1;
const ONE_CELL: &[CelebrationFrame] = &[
    CelebrationFrame {
        unicode: &["*"],
        ascii: &["*"],
    },
    CelebrationFrame {
        unicode: &["*"],
        ascii: &["*"],
    },
];

pub(super) struct Shown {
    buffer: Buffer,
    rect: Rect,
}

impl Shown {
    pub(super) fn rows(&self) -> Vec<String> {
        (self.rect.top()..self.rect.bottom())
            .map(|y| {
                (self.rect.left()..self.rect.right())
                    .map(|x| self.buffer[(x, y)].symbol())
                    .collect()
            })
            .collect()
    }

    pub(super) fn color_at(&self, column: usize, row: usize) -> Color {
        let offset = |cells: usize| u16::try_from(cells).expect("on the screen");
        self.buffer[(self.rect.x + offset(column), self.rect.y + offset(row))].fg
    }

    /// The column and the row of the first cell of `text`.
    pub(super) fn place_of(&self, text: &str) -> (usize, usize) {
        let rows = self.rows();
        let find = |(y, row): (usize, &String)| {
            row.find(text).map(|byte| (row[..byte].chars().count(), y))
        };
        rows.iter().enumerate().find_map(find).expect("drawn text")
    }
}

pub(super) fn low_vision() -> Settings {
    Settings {
        interface_size: InterfaceSize::XL,
        ..Settings::default().with_low_vision(true, false)
    }
}

pub(super) fn show(
    celebration: CelebrationId,
    frames: &'static [CelebrationFrame],
    index: usize,
    settings: &Settings,
    unicode: bool,
    status: AudioStatus,
) -> Shown {
    let now = Instant::now();
    let mut focus = 0;
    let pace = spec(celebration).pace;
    let mut win = WinState::open(frames, now, settings, status).at_pace(pace);
    let steps = u32::try_from(index).expect("small index");
    let moment = match pace {
        Pace::Steady => FRAME_STEP * steps,
        Pace::Music { starts, .. } => starts[index],
    };
    win.tick(now + moment, &mut focus);
    let modal = Modal::Win(WinDialog {
        focus,
        summary: WinSummary {
            elapsed: Duration::from_secs(75),
            moves: 0,
            variant: Some(Variant::Klondike(DrawCount::One)),
        },
        best: PersonalBest {
            time: true,
            moves: true,
        },
        celebration,
        win,
    });
    let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR))
        .with_low_vision(settings.low_vision);
    let glyphs = Glyphs::new(if unicode {
        GlyphMode::Unicode
    } else {
        GlyphMode::Ascii
    });
    let ctx = ViewCtx {
        theme: &theme,
        glyphs: &glyphs,
        settings,
        caps: &TRUE_COLOR,
        audio_status: status,
        sound_styles: &[],
        saved: None,
        waiting_games: &[],
        pointer: None,
        now,
        font: Default::default(),
        notice: None,
        latest_achievement: None,
        playing_sample: None,
        keys_covered: false,
    };
    let mut terminal =
        Terminal::new(TestBackend::new(AREA.width, AREA.height)).expect("test terminal");
    terminal
        .draw(|frame| {
            overlay::draw(frame, AREA, &modal, &BoardView::None, &ctx);
        })
        .expect("draw");
    let buffer = terminal.backend().buffer().clone();
    let rect = dialog_rect(&buffer, unicode);
    Shown { buffer, rect }
}

fn dialog_rect(buffer: &Buffer, unicode: bool) -> Rect {
    let (first, last) = if unicode { ("╔", "╝") } else { ("+", "+") };
    let cells = buffer.content();
    let start = cells.iter().position(|cell| cell.symbol() == first);
    let end = cells.iter().rposition(|cell| cell.symbol() == last);
    let (left, top) = buffer.pos_of(start.expect("top left corner"));
    let (right, bottom) = buffer.pos_of(end.expect("bottom right corner"));
    Rect::new(left, top, right - left + 1, bottom - top + 1)
}

#[test]
fn reduced_motion_opens_on_the_final_frame() {
    i18n::set_locale(Locale::EnUs);
    let settings = Settings {
        reduced_motion: true,
        ..Settings::default()
    };
    for id in CelebrationId::ALL {
        let text = show(id, spec(id).frames, 0, &settings, true, AudioStatus::Ready)
            .rows()
            .join("\n");
        for line in spec(id).static_frame().unicode {
            assert!(text.contains(line), "{id:?}: {line:?} missing in\n{text}");
        }
    }
}

#[test]
fn every_frame_keeps_the_dialog_and_the_picture_in_place() {
    i18n::set_locale(Locale::EnUs);
    for id in CelebrationId::ALL {
        for settings in [Settings::default(), low_vision()] {
            for unicode in [true, false] {
                assert_frames_stay_in_place(id, &settings, unicode);
            }
        }
    }
}

fn assert_frames_stay_in_place(id: CelebrationId, settings: &Settings, unicode: bool) {
    let frames = spec(id).frames;
    let show_at = |index| show(id, frames, index, settings, unicode, AudioStatus::Ready);
    let expected = show_at(frames.len() - 1);
    let (left, top) = expected.place_of(spec(id).static_frame().lines(unicode)[0]);
    let caption = t(spec(id).caption_key);
    let caption_place = expected.place_of(&caption);
    for (index, frame) in frames.iter().enumerate() {
        let shown = show_at(index);
        assert_eq!(shown.rect, expected.rect, "{id:?} frame {index}");
        assert_eq!(
            shown.place_of(&caption),
            caption_place,
            "{id:?} frame {index}"
        );
        for (line, row) in frame.lines(unicode).iter().zip(&shown.rows()[top..]) {
            let drawn: String = row.chars().skip(left).take(line.chars().count()).collect();
            assert_eq!(drawn, *line, "{id:?} frame {index}");
        }
    }
}

#[test]
fn every_picture_fits_every_locale_size_and_sound_state_and_widens_the_dialog_only_to_its_own_width()
 {
    for locale in Locale::offered() {
        i18n::set_locale(locale);
        for size in InterfaceSize::ALL {
            for status in [
                AudioStatus::Ready,
                AudioStatus::NoDevice,
                AudioStatus::NotBuilt,
            ] {
                for id in CelebrationId::ALL {
                    assert_picture_fits(id, size, status, locale);
                }
            }
        }
    }
    i18n::set_locale(Locale::EnUs);
}

fn assert_picture_fits(
    id: CelebrationId,
    size: InterfaceSize,
    status: AudioStatus,
    locale: Locale,
) {
    let settings = Settings {
        interface_size: size,
        ..low_vision()
    };
    let case = format!("{id:?} {locale:?} {size:?} {status:?}");
    let picture = spec(id).frames[0].unicode;
    let columns = u16::try_from(picture[0].chars().count()).expect("a narrow picture");
    let shown = show(id, spec(id).frames, 0, &settings, true, status);
    let narrow = show(id, ONE_CELL, 0, &settings, true, status);
    assert_eq!(
        shown.rect.width,
        narrow
            .rect
            .width
            .max(columns + size.scale().dialog.chrome_columns),
        "{case}"
    );
    let extra_rows = u16::try_from(picture.len() - 1).expect("few rows");
    assert_eq!(shown.rect.height, narrow.rect.height + extra_rows, "{case}");
    assert!(shown.rect.height < AREA.height, "{case}");
}

#[test]
fn picture_uses_the_accent_of_the_theme() {
    i18n::set_locale(Locale::EnUs);
    let settings = Settings::default();
    let shown = show(
        CelebrationId::DrumRoll1,
        &FIREWORKS,
        LAST,
        &settings,
        true,
        AudioStatus::Ready,
    );
    let theme = Theme::for_settings(settings.theme, None, settings.color_depth(&TRUE_COLOR));
    let star = shown
        .buffer
        .content()
        .iter()
        .find(|cell| cell.symbol() == "*")
        .expect("star of a burst");
    assert_eq!(star.fg, theme.color(Token::Accent));
    assert_eq!(star.bg, theme.color(Token::Surface));
}
