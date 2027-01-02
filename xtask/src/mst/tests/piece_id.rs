use oxysol_mst::SheetKind;

use super::super::piece_id::piece_id_problem;

#[test]
fn a_music_id_with_one_or_two_digits_shows_the_three_digit_form() {
    for (id, right) in [
        ("menu_2", "menu_002"),
        ("jazz_4", "jazz_004"),
        ("calm_02", "calm_002"),
    ] {
        let problem = piece_id_problem(id, SheetKind::Music).expect("problem");
        assert!(problem.contains(right), "{problem}");
    }
}

#[test]
fn a_music_id_with_three_digits_is_accepted() {
    for id in ["menu_001", "jazz_004", "valentine_010", "menu_999"] {
        assert_eq!(piece_id_problem(id, SheetKind::Music), None, "{id}");
    }
}

#[test]
fn a_music_id_with_four_digits_is_reported() {
    for id in ["menu_0002", "menu_1234"] {
        let problem = piece_id_problem(id, SheetKind::Music).expect("problem");
        assert!(problem.contains(id), "{problem}");
    }
    let right = piece_id_problem("menu_0002", SheetKind::Music).expect("problem");
    assert!(right.contains("menu_002"), "{right}");
}

#[test]
fn a_number_zero_is_reported() {
    let problem = piece_id_problem("menu_000", SheetKind::Music).expect("problem");

    assert!(problem.contains("001"), "{problem}");
}

#[test]
fn an_upper_case_series_is_reported_with_its_lower_case_form() {
    for (id, right) in [("Menu_002", "menu_002"), ("MENU_2", "menu_002")] {
        let problem = piece_id_problem(id, SheetKind::Music).expect("problem");
        assert!(problem.contains(right), "{problem}");
    }
}

#[test]
fn a_win_piece_with_a_digit_keeps_its_id() {
    for id in ["trumpets_1", "drum_roll_2"] {
        assert_eq!(piece_id_problem(id, SheetKind::Win), None, "{id}");
    }
}
