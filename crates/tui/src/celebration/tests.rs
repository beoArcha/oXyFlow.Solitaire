use super::*;
use crate::audio::MusicGenre;
use crate::celebration::{CelebrationFamilies, CelebrationFamily};
use crate::glyphs::is_wgl4;

#[test]
fn every_family_has_its_own_tag() {
    let tags: std::collections::BTreeSet<&str> = CelebrationFamily::ALL
        .into_iter()
        .map(CelebrationFamily::tag)
        .collect();
    assert_eq!(tags.len(), CelebrationFamily::ALL.len());
}

#[test]
fn no_family_tag_is_a_music_genre() {
    for family in CelebrationFamily::ALL {
        assert_eq!(MusicGenre::from_id(family.tag()), None, "{family:?}");
    }
}

fn empty_families() -> CelebrationFamilies {
    CelebrationFamilies {
        drum_roll: false,
        trumpets: false,
        winter_holidays: false,
        carnival: false,
        valentines_day: false,
    }
}

#[test]
fn registry_covers_every_id_with_valid_frames_and_keys() {
    let mut seen_ids = std::collections::HashSet::new();
    for (idx, id) in CelebrationId::ALL.into_iter().enumerate() {
        assert_eq!(id.index(), idx);
        assert_eq!(CelebrationId::from_id(id.id()), Some(id));
        assert!(seen_ids.insert(id.id()));

        let entry = spec(id);
        assert_eq!(entry.id, id);
        assert!(entry.caption_key.starts_with("common.celebration."));
        assert!(!entry.frames.is_empty());
    }
    assert_eq!(CelebrationId::from_id("unknown"), None);
}

#[test]
fn every_frame_has_one_size_and_only_the_characters_of_its_mode() {
    for id in CelebrationId::ALL {
        let frames = spec(id).frames;
        let height = frames[0].unicode.len();
        let width = frames[0].unicode[0].chars().count();
        for (index, frame) in frames.iter().enumerate() {
            for unicode in [true, false] {
                let lines = frame.lines(unicode);
                assert_eq!(lines.len(), height, "{id:?} frame {index}");
                for line in lines {
                    assert_eq!(
                        line.chars().count(),
                        width,
                        "{id:?} frame {index}: {line:?}"
                    );
                    assert!(
                        line.chars()
                            .all(|ch| ch.is_ascii() || (unicode && is_wgl4(ch))),
                        "{id:?} frame {index}: {line:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn neighbouring_frames_differ_and_playback_is_not_squeezed() {
    for id in CelebrationId::ALL {
        let frames = spec(id).frames;
        for (index, pair) in frames.windows(2).enumerate() {
            assert_ne!(pair[0].unicode, pair[1].unicode, "{id:?} frame {index}");
            assert_ne!(pair[0].ascii, pair[1].ascii, "{id:?} frame {index}");
        }
        if spec(id).pace == Pace::Steady {
            let steps = u32::try_from(frames.len() - 1).expect("few frames");
            assert!(FRAME_STEP * steps <= MAX_DURATION, "{id:?}");
        }
    }
}

#[test]
fn final_burst_is_the_fullest_firework_frame() {
    let ink = |frame: &CelebrationFrame| {
        let chars = frame.unicode.iter().flat_map(|line| line.chars());
        chars.filter(|ch| *ch != ' ').count()
    };
    let fullest = FIREWORKS.iter().map(ink).max();
    assert_eq!(Some(ink(&fireworks::FULL_BURST)), fullest);
}

#[test]
fn fixed_seed_produces_a_deterministic_sequence_without_repeats() {
    let seed = 123_456_789;
    let mut first = CelebrationPicker::new(seed);
    let mut second = CelebrationPicker::new(seed);

    let seq_a: Vec<CelebrationId> = (0..32)
        .map(|_| first.pick(CelebrationFamilies::CLASSIC))
        .collect();
    let seq_b: Vec<CelebrationId> = (0..32)
        .map(|_| second.pick(CelebrationFamilies::CLASSIC))
        .collect();

    assert_eq!(seq_a, seq_b);
    for pair in seq_a.windows(2) {
        assert_ne!(pair[0], pair[1], "immediate repeat in {seq_a:?}");
    }
    let unique: std::collections::HashSet<_> = seq_a.iter().copied().collect();
    let classic = CelebrationId::ALL
        .into_iter()
        .filter(|id| CelebrationFamilies::CLASSIC.contains(id.family()));
    assert_eq!(unique, classic.collect());
}

#[test]
fn picker_respects_allowed_families_and_never_repeats_even_with_two_ids() {
    for family in CelebrationFamily::ALL {
        let allowed = CelebrationFamilies::only(family);
        let mut picker = CelebrationPicker::new(9_876);
        let picks: Vec<CelebrationId> = (0..20).map(|_| picker.pick(allowed)).collect();
        for id in &picks {
            assert_eq!(id.family(), family, "picked {id:?} outside {family:?}");
        }
        for pair in picks.windows(2) {
            assert_ne!(
                pair[0], pair[1],
                "immediate repeat in single family {family:?}: {picks:?}"
            );
        }
    }
}

#[test]
fn empty_celebration_families_fall_back_to_those_of_every_season_without_panic_or_repeat() {
    let empty = empty_families();
    assert!(empty.is_empty());

    let mut picker_empty = CelebrationPicker::new(42);
    let mut picker_all = CelebrationPicker::new(42);
    let seq_empty: Vec<CelebrationId> = (0..24).map(|_| picker_empty.pick(empty)).collect();
    let seq_all: Vec<CelebrationId> = (0..24)
        .map(|_| picker_all.pick(CelebrationFamilies::CLASSIC))
        .collect();

    assert_eq!(seq_empty, seq_all);
    for pair in seq_empty.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }
}
