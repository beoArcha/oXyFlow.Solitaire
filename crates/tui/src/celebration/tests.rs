use super::*;
use crate::glyphs::is_wgl4;
use crate::settings::{CelebrationFamilies, CelebrationFamily};

fn empty_families() -> CelebrationFamilies {
    CelebrationFamilies {
        fireworks: false,
        drum_roll: false,
        trumpets: false,
    }
}

fn single_family(only: CelebrationFamily) -> CelebrationFamilies {
    let mut families = empty_families();
    families.set(only, true);
    families
}

#[test]
fn registry_covers_all_seven_ids_with_valid_frames_and_keys() {
    let mut seen_ids = std::collections::HashSet::new();
    let mut seen_sounds = std::collections::HashSet::new();
    for (idx, id) in CelebrationId::ALL.into_iter().enumerate() {
        assert_eq!(id.index(), idx);
        assert_eq!(CelebrationId::from_id(id.id()), Some(id));
        assert!(seen_ids.insert(id.id()));
        assert!(seen_sounds.insert(id.sound_file()));

        let entry = spec(id);
        assert_eq!(entry.id, id);
        assert_eq!(entry.sound_file, id.sound_file());
        assert!(entry.caption_key.starts_with("common.celebration."));
        assert!(!entry.frames.is_empty());

        let frame = entry.static_frame();
        assert!(!frame.unicode.is_empty());
        assert_eq!(frame.unicode.len(), frame.ascii.len());
        for (u_line, a_line) in frame.unicode.iter().zip(frame.ascii.iter()) {
            assert_eq!(u_line.chars().count(), a_line.chars().count());
            assert!(
                u_line.chars().all(|ch| ch.is_ascii() || is_wgl4(ch)),
                "{id:?}: non-WGL4 char in {u_line:?}"
            );
            assert!(a_line.is_ascii(), "{id:?}: non-ASCII char in {a_line:?}");
        }
    }
    assert_eq!(CelebrationId::from_id("unknown"), None);
}

#[test]
fn fixed_seed_produces_a_deterministic_sequence_without_repeats() {
    let seed = 123_456_789;
    let mut first = CelebrationPicker::new(seed);
    let mut second = CelebrationPicker::new(seed);

    let seq_a: Vec<CelebrationId> = (0..32)
        .map(|_| first.pick(CelebrationFamilies::ALL))
        .collect();
    let seq_b: Vec<CelebrationId> = (0..32)
        .map(|_| second.pick(CelebrationFamilies::ALL))
        .collect();

    assert_eq!(seq_a, seq_b);
    for pair in seq_a.windows(2) {
        assert_ne!(pair[0], pair[1], "immediate repeat in {seq_a:?}");
    }
    let unique: std::collections::HashSet<_> = seq_a.iter().copied().collect();
    assert_eq!(unique.len(), CelebrationId::ALL.len());
}

#[test]
fn picker_respects_allowed_families_and_never_repeats_even_with_two_ids() {
    for family in CelebrationFamily::ALL {
        let allowed = single_family(family);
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
fn empty_celebration_families_falls_back_to_all_without_panic_or_repeat() {
    let empty = empty_families();
    assert!(empty.is_empty());

    let mut picker_empty = CelebrationPicker::new(42);
    let mut picker_all = CelebrationPicker::new(42);
    let seq_empty: Vec<CelebrationId> = (0..24).map(|_| picker_empty.pick(empty)).collect();
    let seq_all: Vec<CelebrationId> = (0..24)
        .map(|_| picker_all.pick(CelebrationFamilies::ALL))
        .collect();

    assert_eq!(seq_empty, seq_all);
    for pair in seq_empty.windows(2) {
        assert_ne!(pair[0], pair[1]);
    }
}
