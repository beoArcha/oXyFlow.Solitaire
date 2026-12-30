use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use super::*;
use crate::audio::{AudioOptions, ChannelSettings, EqualizerOptions, EqualizerPreset};
use crate::widgets::overlay::player_window::{NowPlaying, PieceRow, PlayerSound, PlayerWindow};
use std::time::Duration;

fn sample_window(preset: EqualizerPreset, available: bool) -> PlayerWindow {
    let mut window = PlayerWindow::default();
    let rows = (0..12)
        .map(|i| PieceRow {
            id: format!("p{i}"),
            title: format!("Piece {i}"),
            group_key: Some("audio.genre.calm"),
            place_key: "settings.player.in_game",
            not_picked: None,
            length: Duration::from_secs(90),
            silence: None,
        })
        .collect();
    window.refresh(
        rows,
        Some(NowPlaying {
            id: "p0".to_owned(),
            position: Duration::from_secs(12),
        }),
        None,
        PlayerSound {
            timbre: "Soft".to_owned(),
            sound: ChannelSettings::FULL,
            equalizer: EqualizerOptions {
                preset,
                bands: [0; EQ_BANDS],
            },
            available,
        },
    );
    window
}

fn mouse(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn db_labels_keep_constant_width() {
    for db in EQ_MIN_DB..=EQ_MAX_DB {
        assert_eq!(format_db(db).len(), DB_VALUE_WIDTH, "db={db}");
    }
    assert_eq!(format_db(0), "  0 dB");
    assert_eq!(format_db(6), " +6 dB");
    assert_eq!(format_db(-12), "-12 dB");
}

#[test]
fn bipolar_track_shows_center_boost_cut_and_off_in_unicode_and_ascii() {
    let u0 = band_track_text(0, true, true);
    let a0 = band_track_text(0, true, false);
    assert!(u0.contains('│'), "{u0}");
    assert!(a0.contains('|'), "{a0}");
    assert_eq!(u0.chars().count(), EQ_TRACK_WIDTH + 2);
    assert_eq!(a0.chars().count(), EQ_TRACK_WIDTH + 2);

    let up = band_track_text(6, true, false);
    let dn = band_track_text(-6, true, false);
    assert_ne!(up, dn);
    assert!(up.ends_with("------]"), "{up}");
    assert!(dn.starts_with("[------"), "{dn}");
    assert!(band_track_text(0, false, true).contains('░'));
    assert!(band_track_text(0, false, false).contains(':'));
}

#[test]
fn preset_row_cycles_by_key_and_mouse_and_refuses_when_unavailable() {
    let mut window = sample_window(EqualizerPreset::Flat, true);
    window.focus = Focus::Equalizer;
    assert!(window.eq_key(Nav::Right));
    assert_eq!(window.equalizer.preset, EqualizerPreset::Bass);
    assert_eq!(
        window.take_request(),
        Some(PlayerRequest::Equalizer(EqualizerOptions {
            preset: EqualizerPreset::Bass,
            bands: [0; EQ_BANDS],
        }))
    );
    assert!(window.eq_key(Nav::Left));
    assert_eq!(window.equalizer.preset, EqualizerPreset::Flat);
    assert!(window.eq_key(Nav::Select));
    assert_eq!(window.equalizer.preset, EqualizerPreset::Bass);

    let eq_area = Rect::new(0, 5, 80, 1);
    let bands = vec![];
    assert!(window.eq_mouse(
        eq_area,
        &bands,
        &mouse(
            MouseEventKind::Down(MouseButton::Left),
            eq_area.x + 40,
            eq_area.y
        )
    ));
    assert_eq!(window.equalizer.preset, EqualizerPreset::Treble);
    let prefix_w = text_width(&rows::row_line(" ", &eq_label(), "")) as u16;
    assert!(window.eq_mouse(
        eq_area,
        &bands,
        &mouse(MouseEventKind::Down(MouseButton::Left), prefix_w, eq_area.y)
    ));
    assert_eq!(window.equalizer.preset, EqualizerPreset::Soft);

    let mut off = sample_window(EqualizerPreset::Flat, false);
    off.step_equalizer(Step::Next);
    assert!(off.refused);
    assert_eq!(off.equalizer.preset, EqualizerPreset::Flat);
    assert_eq!(off.take_request(), None);
}

#[test]
fn band_slider_reaches_every_db_value_by_key_and_by_mouse_drag() {
    let mut window = sample_window(EqualizerPreset::Custom, true);
    assert!(window.band_key(0, Nav::Right));
    assert_eq!(window.equalizer.bands[0], 1);
    assert!(window.band_key(0, Nav::Home));
    assert_eq!(window.equalizer.bands[0], EQ_MIN_DB);
    assert!(window.band_key(0, Nav::Left));
    assert_eq!(window.equalizer.bands[0], EQ_MIN_DB);
    assert!(window.band_key(0, Nav::End));
    assert_eq!(window.equalizer.bands[0], EQ_MAX_DB);
    assert!(window.band_key(0, Nav::Right));
    assert_eq!(window.equalizer.bands[0], EQ_MAX_DB);

    let area = Rect::new(2, 10, 80, 1);
    let text = band_line(" ", 0, 0, true, true);
    let track = track_rect(&text, area);
    assert_eq!(track.width as usize, EQ_TRACK_WIDTH);

    let reached: Vec<i8> = (0..track.width)
        .map(|dx| {
            let col = track.x + dx;
            let _ = window.eq_mouse(
                Rect::new(2, 9, 80, 1),
                &[area],
                &mouse(MouseEventKind::Down(MouseButton::Left), col, area.y),
            );
            window.equalizer.bands[0]
        })
        .collect();
    let expected: Vec<i8> = (EQ_MIN_DB..=EQ_MAX_DB).collect();
    assert_eq!(reached, expected);

    let _ = window.eq_mouse(
        Rect::new(2, 9, 80, 1),
        &[area],
        &mouse(MouseEventKind::Down(MouseButton::Left), track.x, area.y),
    );
    assert_eq!(window.equalizer.bands[0], EQ_MIN_DB);
    let _ = window.eq_mouse(
        Rect::new(2, 9, 80, 1),
        &[area],
        &mouse(
            MouseEventKind::Drag(MouseButton::Left),
            track.x + 12,
            area.y + 4,
        ),
    );
    assert_eq!(window.equalizer.bands[0], 0);
    let _ = window.eq_mouse(
        Rect::new(2, 9, 80, 1),
        &[area],
        &mouse(
            MouseEventKind::Up(MouseButton::Left),
            track.x + 12,
            area.y + 4,
        ),
    );
    let _ = window.eq_mouse(
        Rect::new(2, 9, 80, 1),
        &[area],
        &mouse(
            MouseEventKind::Drag(MouseButton::Left),
            track.x + 24,
            area.y,
        ),
    );
    assert_eq!(window.equalizer.bands[0], 0);
}

#[test]
fn custom_window_fits_at_100_by_30_with_all_five_sliders() {
    let window = sample_window(EqualizerPreset::Custom, true);
    let area = Rect::new(0, 0, 100, 30);
    let geometry = super::super::geometry_for(area, &window, crate::layout::InterfaceSize::M);
    assert!(geometry.frame.width <= 100);
    assert!(geometry.frame.height <= 30);
    let areas = super::super::view::row_areas(geometry.body, true);
    assert_eq!(areas.bands.len(), EQ_BANDS);
    assert!(super::super::view::list_area(geometry.body, true).height >= 8);
    let _ = (KeyCode::Tab, AudioOptions::default());
}
