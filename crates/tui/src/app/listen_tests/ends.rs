use super::*;

/// A harness on the Music row of the Sound tab with its sample playing.
fn listening() -> (Harness, Rc<RefCell<Spy>>) {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    focus(&mut h, Field::Sound(SoundField::GAME_MUSIC));
    press_listen(&mut h);
    assert!(spy.borrow().playing.is_some());
    (h, spy)
}

fn click_row(h: &mut Harness, field: Field) {
    let label = format!("{} .", t(field.label_key()));
    click_text(h, &label);
}

fn wheel_down(h: &mut Harness) {
    h.send(Input::Mouse(MouseEvent {
        kind: MouseEventKind::ScrollDown,
        column: 50,
        row: 12,
        modifiers: KeyModifiers::NONE,
    }));
}

#[test]
fn every_way_out_of_the_row_ends_the_sample_once() {
    type Way = (&'static str, fn(&mut Harness));
    let ways: [Way; 12] = [
        ("p again", press_listen),
        ("the button again", |h| click_text(h, &stop_button())),
        ("another row by key", |h| h.press(KeyCode::Down)),
        ("another row by mouse", |h| {
            click_row(h, Field::Sound(SoundField::Style))
        }),
        ("another row by wheel", wheel_down),
        ("another tab by key", |h| h.press(KeyCode::Tab)),
        ("another tab by mouse", |h| {
            click_text(h, &t(Tab::Cards.label_key()));
        }),
        ("leaving", |h| h.press(KeyCode::Esc)),
        ("a dialog", |h| {
            h.press(KeyCode::F(1));
            assert!(matches!(h.app.modal(), Some(Modal::Help { .. })));
        }),
        ("a window that is too small", |h| h.resize(20, 5)),
        ("the sound switched off by mouse", |h| {
            let label = format!("{} .", t(Field::Sound(SoundField::MASTER).label_key()));
            let (_, row) = h.find(&label).expect("master row");
            let line = h.lines()[usize::from(row)].clone();
            let on = line.find("On").expect("switch word");
            h.click(u16::try_from(on).unwrap_or_default(), row);
            assert!(!h.app.settings().audio.enabled);
        }),
        ("quitting", |h| {
            h.send(Input::Key(KeyEvent::new(
                KeyCode::Char('c'),
                KeyModifiers::CONTROL,
            )));
            assert!(!h.app.should_quit());
            h.send(Input::Key(KeyEvent::new(
                KeyCode::Char('c'),
                KeyModifiers::CONTROL,
            )));
            assert!(h.app.should_quit());
        }),
    ];
    for (name, way) in ways {
        let (mut h, spy) = listening();
        way(&mut h);
        assert_eq!(spy.borrow().playing, None, "{name}");
        assert_eq!(spy.borrow().stopped, 1, "{name}");
        assert_eq!(h.app.view.sample, None, "{name}");
        h.send(Input::Tick);
        assert_eq!(spy.borrow().started.len(), 1, "{name}");
    }
}

#[test]
fn stepping_the_music_level_to_zero_ends_the_sample() {
    let (mut h, spy) = listening();
    h.type_char('0');
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.game_music.level, 0);
    assert_eq!(spy.borrow().playing, None);
    assert_eq!(spy.borrow().stopped, 1);
    assert_eq!(h.app.view.sample, None);
    assert!(h.text().contains(&*t("settings.audio.level_zero")));
}

#[test]
fn setting_the_master_level_to_zero_by_mouse_ends_the_sample() {
    let (mut h, spy) = listening();
    let label = format!("{} .", t(Field::Sound(SoundField::MASTER).label_key()));
    let (_, row) = h
        .find(&label)
        .unwrap_or_else(|| panic!("{label} is not drawn"));
    let line = h.lines()[usize::from(row)].clone();
    let open = line.chars().position(|symbol| symbol == '[');
    let track = u16::try_from(open.unwrap_or_default()).unwrap_or_default() + 1;
    h.click(track, row);
    assert_eq!(h.app.settings().audio.master, 0);
    assert_eq!(spy.borrow().playing, None);
    assert_eq!(spy.borrow().stopped, 1);
    assert_eq!(h.app.view.sample, None);
    h.send(Input::Tick);
    assert_eq!(spy.borrow().started.len(), 1);
}

#[test]
fn a_lost_device_ends_the_sample_and_a_reopened_one_starts_none() {
    for playing_is_lost in [true, false] {
        let (mut h, spy) = listening();
        spy.borrow_mut().status = AudioStatus::NoDevice;
        if playing_is_lost {
            spy.borrow_mut().playing = None;
        }
        h.send(Input::Tick);
        assert_eq!(h.app.view.sample, None);
        spy.borrow_mut().status = AudioStatus::Ready;
        h.send(Input::Tick);
        assert_eq!(spy.borrow().playing, None);
        assert_eq!(spy.borrow().started.len(), 1);
    }
}

#[test]
fn after_a_sample_that_ended_by_itself_p_starts_the_next_one() {
    for ticked in [true, false] {
        let (mut h, spy) = listening();
        spy.borrow_mut().playing = None;
        if ticked {
            h.send(Input::Tick);
            assert_eq!(h.app.view.sample, None);
        }
        press_listen(&mut h);
        assert!(spy.borrow().playing.is_some());
        assert_eq!(spy.borrow().started.len(), 2);
        assert_eq!(spy.borrow().stopped, 0);
    }
}

#[test]
fn a_level_a_switch_and_a_timbre_change_without_a_restart() {
    let (mut h, spy) = listening();
    for code in [KeyCode::Left, KeyCode::Enter, KeyCode::Enter] {
        h.press(code);
    }
    h.type_char('5');
    h.type_char('5');
    h.press(KeyCode::Enter);
    assert_eq!(h.app.settings().audio.game_music.level, 55);
    assert_eq!(
        spy.borrow().playing,
        Some(SoundSample::Music(MusicGenres::CLASSIC))
    );
    assert_eq!(spy.borrow().stopped, 0);

    focus(&mut h, Field::Sound(SoundField::Style));
    press_listen(&mut h);
    let before = h.app.settings().sound_style.clone();
    h.press(KeyCode::Right);
    assert_ne!(h.app.settings().sound_style, before);
    h.send(Input::Tick);
    assert_eq!(spy.borrow().playing, Some(SoundSample::Overall));
    assert_eq!(spy.borrow().started.len(), 2);
    assert_eq!(spy.borrow().stopped, 1);
}

#[test]
fn a_drag_of_the_level_keeps_the_sample() {
    let (mut h, spy) = listening();
    let (column, row) = h
        .find(&format!(
            "{} .",
            t(Field::Sound(SoundField::GAME_MUSIC).label_key())
        ))
        .unwrap_or_default();
    let line = h.lines()[usize::from(row)].clone();
    let open = line.chars().position(|symbol| symbol == '[');
    let track = u16::try_from(open.unwrap_or_default()).unwrap_or_default() + 3;
    assert!(track > column);
    for (kind, column) in [
        (MouseEventKind::Down(MouseButton::Left), track),
        (MouseEventKind::Drag(MouseButton::Left), track + 4),
        (MouseEventKind::Up(MouseButton::Left), track + 4),
    ] {
        h.send(Input::Mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }));
    }
    assert!(h.app.settings().audio.game_music.level < 100);
    assert!(spy.borrow().playing.is_some());
    assert_eq!(spy.borrow().stopped, 0);
}

#[test]
fn another_win_celebration_ends_the_sample_of_the_old_one() {
    let (mut h, spy) = open_sound_tab(music_on(), AudioStatus::Ready);
    focus(&mut h, Field::Sound(SoundField::Celebration));
    press_listen(&mut h);
    h.press(KeyCode::Right);
    assert_eq!(spy.borrow().playing, None);
    press_listen(&mut h);
    assert_eq!(
        spy.borrow().playing,
        Some(SoundSample::Win(h.app.settings().celebrations))
    );
}

#[test]
fn a_music_step_during_a_sample_plays_no_cue_but_the_sample_goes_on() {
    let (mut h, spy) = listening();
    assert_eq!(spy.borrow().cues.last(), Some(&SoundCue::MenuMove));
    spy.borrow_mut().cues.clear();
    h.press(KeyCode::Left);
    assert_eq!(h.app.settings().audio.game_music.level, 95);
    assert_eq!(spy.borrow().cues, []);
    assert!(spy.borrow().playing.is_some());
    spy.borrow_mut().cues.clear();
    press_listen(&mut h);
    assert_eq!(spy.borrow().cues, []);
    assert_eq!(spy.borrow().playing, None);
}
