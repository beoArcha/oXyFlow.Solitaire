use std::cell::{Cell, RefCell};
use std::rc::Rc;

use oxysol_core::{DrawCount, Variant};

use super::*;
use crate::audio::{Audio, AudioChannel, AudioStatus, MusicGenre, NullAudio, SoundCue};
use crate::celebration::{CelebrationId, CelebrationPicker};
use crate::clipboard::NullClipboard;
use crate::dialog::DialogRequest;
use crate::effect::Effect;
use crate::export::NullExporter;
use crate::settings::{CelebrationFamilies, CelebrationFamily, Settings};
use crate::solver::NullSolver;
use crate::storage::memory::MemoryStorage;
use crate::test_support::{
    AudioLog, RecordingAudio, SharedStorage, TEST_VERSION, TRUE_COLOR, sound_styles,
};
use crate::theme::UserTheme;

fn app_with(
    settings: Settings,
    celebration_seed: u64,
    audio: Box<dyn Audio>,
    deal_calls: Rc<Cell<u64>>,
) -> App {
    let mut memory = MemoryStorage::new();
    memory.settings = Some(settings);
    let storage = Rc::new(RefCell::new(memory));
    App::new(
        Deps {
            storage: Box::new(SharedStorage(storage)),
            audio,
            clipboard: Box::new(NullClipboard),
            exporter: Box::new(NullExporter),
            caps: TRUE_COLOR,
            seeds: Box::new(move || {
                let next = deal_calls.get() + 1;
                deal_calls.set(next);
                next
            }),
            unix_ms: Box::new(|| 0),
            seasons_follow_date: false,
            celebration_seed,
            start_seed: None,
            start_game: None,
            start_locale: None,
            start_ascii: false,
            sound_styles: sound_styles(),
            user_theme: UserTheme::Missing,
            solver: Box::new(NullSolver::default()),
            display: DisplayDeps::none(),
            version: TEST_VERSION,
            zone: Zone::Utc,
            catalog: oxysol_core::Catalog::STANDARD,
        },
        crate::clock::Instant::now(),
    )
}

fn trigger_win(app: &mut App) -> CelebrationId {
    app.apply(Effect::Open(DialogRequest::Win));
    match app.modal() {
        Some(Modal::Win(dialog)) => dialog.celebration,
        other => panic!("expected win modal, got {other:?}"),
    }
}

#[test]
fn fixed_celebration_seed_drives_exact_sequence_independent_of_deals_and_audio() {
    let seed = 77_777;
    let mut expected_picker = CelebrationPicker::new(seed);
    let expected: Vec<CelebrationId> = (0..12)
        .map(|_| expected_picker.pick(CelebrationFamilies::CLASSIC))
        .collect();

    let deal_calls_ready = Rc::new(Cell::new(0));
    let audio_log = Rc::new(RefCell::new(AudioLog::default()));
    let mut app_ready = app_with(
        Settings::default(),
        seed,
        Box::new(RecordingAudio(Rc::clone(&audio_log))),
        Rc::clone(&deal_calls_ready),
    );

    let deal_calls_silent = Rc::new(Cell::new(1_000));
    let mut app_silent = app_with(
        Settings::default(),
        seed,
        Box::new(NullAudio::new(AudioStatus::NotBuilt)),
        Rc::clone(&deal_calls_silent),
    );

    let mut actual_ready = Vec::new();
    let mut actual_silent = Vec::new();
    for _ in 0..12 {
        actual_ready.push(trigger_win(&mut app_ready));
        actual_silent.push(trigger_win(&mut app_silent));
    }

    assert_eq!(actual_ready, expected);
    assert_eq!(actual_silent, expected);
    assert_eq!(deal_calls_ready.get(), 0);
    assert_eq!(deal_calls_silent.get(), 1_000);

    let cues = &audio_log.borrow().cues;
    assert_eq!(cues.len(), 12);
    for (cue, id) in cues.iter().zip(expected.iter()) {
        assert_eq!(*cue, SoundCue::Celebration(*id));
        assert_eq!(cue.channel(), AudioChannel::WinMusic);
    }
}

#[test]
fn app_respects_allowed_families_and_handles_all_off_without_panic() {
    let only_drums = Settings {
        celebrations: CelebrationFamilies::only(CelebrationFamily::DrumRoll),
        ..Settings::default()
    };
    let mut app = app_with(
        only_drums,
        5_555,
        Box::new(NullAudio::new(AudioStatus::Ready)),
        Rc::new(Cell::new(0)),
    );
    let drum_seq: Vec<CelebrationId> = (0..10).map(|_| trigger_win(&mut app)).collect();
    assert!(
        drum_seq
            .iter()
            .all(|id| id.family() == CelebrationFamily::DrumRoll)
    );
    for pair in drum_seq.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }

    let all_off = Settings {
        celebrations: CelebrationFamilies {
            drum_roll: false,
            trumpets: false,
            winter_holidays: false,
            carnival: false,
            valentines_day: false,
        },
        ..Settings::default()
    };
    let mut app_empty = app_with(
        all_off,
        5_555,
        Box::new(NullAudio::new(AudioStatus::NoDevice)),
        Rc::new(Cell::new(0)),
    );
    let fallback_seq: Vec<CelebrationId> = (0..10).map(|_| trigger_win(&mut app_empty)).collect();
    for pair in fallback_seq.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }
}

#[test]
fn no_season_win_plays_outside_a_season_even_with_its_genre_on() {
    use crate::settings::SeasonWin;
    use crate::settings::seasons::SEASONS;

    let draws = |settings: Settings| -> Vec<CelebrationFamily> {
        let audio = Box::new(NullAudio::new(AudioStatus::Ready));
        let mut app = app_with(settings, 5_555, audio, Rc::new(Cell::new(0)));
        (0..40).map(|_| trigger_win(&mut app).family()).collect()
    };

    let mut genres_on = Settings::default();
    genres_on.audio.genres.set(MusicGenre::Holiday, true);
    genres_on.audio.genres.set(MusicGenre::Carnival, true);
    let outside = draws(genres_on);
    assert!(outside.contains(&CelebrationFamily::DrumRoll));
    assert!(outside.contains(&CelebrationFamily::Trumpets));
    assert!(!outside.contains(&CelebrationFamily::WinterHolidays));
    assert!(!outside.contains(&CelebrationFamily::Carnival));

    let winter = &SEASONS[0];
    for (choice, expected) in [
        (SeasonWin::Season, vec![CelebrationFamily::WinterHolidays]),
        (
            SeasonWin::SeasonAndGeneral,
            vec![
                CelebrationFamily::DrumRoll,
                CelebrationFamily::Trumpets,
                CelebrationFamily::WinterHolidays,
            ],
        ),
        (
            SeasonWin::General,
            vec![CelebrationFamily::DrumRoll, CelebrationFamily::Trumpets],
        ),
        (SeasonWin::DrumRoll, vec![CelebrationFamily::DrumRoll]),
        (SeasonWin::Trumpets, vec![CelebrationFamily::Trumpets]),
    ] {
        let mut settings = Settings::default().with_season(winter, true);
        settings.season_win = choice;
        let drawn = draws(settings);
        for family in CelebrationFamily::ALL {
            assert_eq!(
                drawn.contains(&family),
                expected.contains(&family),
                "{choice:?}: {family:?}"
            );
        }
    }
}

#[test]
fn game_moves_do_not_trigger_win_channel_cues() {
    let mut h = crate::test_support::Harness::new();
    h.app.apply(Effect::Start {
        variant: Variant::Klondike(DrawCount::One),
        seed: Some(1),
        undo_allowed: true,
    });
    h.type_char('h');
    h.type_char('u');
    h.press(ratatui::crossterm::event::KeyCode::Enter);
    let win_cues = h
        .audio
        .borrow()
        .cues
        .iter()
        .filter(|cue| cue.channel() == AudioChannel::WinMusic)
        .count();
    assert_eq!(win_cues, 0);
}
