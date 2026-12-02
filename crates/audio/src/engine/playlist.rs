//! Deterministic playlist state and SplitMix64 RNG.

use crate::library::{Library, MAX_SOUNDS, MAX_TAGS, Mix, Tag};

#[derive(Debug, Clone, Copy)]
struct PlaylistRng {
    state: u64,
}

impl PlaylistRng {
    const INCREMENT: u64 = 0x9e37_79b9_7f4a_7c15;
    const MUL_A: u64 = 0xbf58_476d_1ce4_e5b9;
    const MUL_B: u64 = 0x94d0_49bb_1331_11eb;

    const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(Self::INCREMENT);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(Self::MUL_A);
        z = (z ^ (z >> 27)).wrapping_mul(Self::MUL_B);
        z ^ (z >> 31)
    }

    fn index(&mut self, len: usize) -> usize {
        if len <= 1 {
            return 0;
        }
        let span = u64::try_from(len).unwrap_or(u64::MAX);
        usize::try_from(self.next_u64() % span).unwrap_or(0)
    }
}

/// Snapshot of playlist progression (`Copy`) handed over across stream reopens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaylistState {
    pub(crate) rng_state: u64,
    pub(crate) last_by_tag: [Option<u16>; MAX_TAGS],
}

impl PlaylistState {
    pub const fn new(music_seed: u64) -> Self {
        Self {
            rng_state: music_seed,
            last_by_tag: [None; MAX_TAGS],
        }
    }
}

pub(super) struct Playlist {
    entries: [usize; MAX_SOUNDS],
    len: usize,
    last_by_tag: [Option<usize>; MAX_TAGS],
    rng: PlaylistRng,
    epoch: u64,
}

impl Playlist {
    pub(super) fn from_state(state: PlaylistState) -> Self {
        let mut last_by_tag = [None; MAX_TAGS];
        for (dst, src) in last_by_tag.iter_mut().zip(state.last_by_tag.iter()) {
            *dst = src.map(usize::from);
        }
        Self {
            entries: [0; MAX_SOUNDS],
            len: 0,
            last_by_tag,
            rng: PlaylistRng::new(state.rng_state),
            epoch: 0,
        }
    }

    pub(super) fn state(&self) -> PlaylistState {
        let mut last_by_tag = [None; MAX_TAGS];
        for (dst, src) in last_by_tag.iter_mut().zip(self.last_by_tag.iter()) {
            *dst = src.and_then(|idx| u16::try_from(idx).ok());
        }
        PlaylistState {
            rng_state: self.rng.state,
            last_by_tag,
        }
    }

    #[cfg(feature = "device")]
    pub(super) const fn epoch(&self) -> u64 {
        self.epoch
    }

    pub(super) const fn len(&self) -> usize {
        self.len
    }

    pub(super) const fn clear(&mut self) {
        self.len = 0;
    }

    pub(super) fn rebuild(&mut self, library: &Library, mix: &Mix, scene: Option<Tag>) {
        self.len = 0;
        let Some(scene_tag) = scene else {
            return;
        };
        for &entry in library.music_entries() {
            if mix.is_on(entry) && library.entry_has_tag(entry, scene_tag) && self.len < MAX_SOUNDS
            {
                self.entries[self.len] = entry;
                self.len += 1;
            }
        }
    }

    pub(super) fn contains(&self, entry: usize) -> bool {
        self.entries[..self.len].contains(&entry)
    }

    pub(super) fn pick_next(&mut self, scene: Option<Tag>) -> Option<usize> {
        let tag_slot = scene.map(|tag| usize::from(tag.0));
        let last = tag_slot.and_then(|slot| self.last_by_tag.get(slot).copied().flatten());
        let picked = match self.len {
            0 => None,
            1 => Some(self.entries[0]),
            len => {
                let current_pos =
                    last.and_then(|prev| self.entries[..len].iter().position(|&idx| idx == prev));
                match current_pos {
                    Some(pos) => {
                        let pick = self.rng.index(len - 1);
                        let slot = if pick >= pos { pick + 1 } else { pick };
                        Some(self.entries[slot])
                    }
                    None => Some(self.entries[self.rng.index(len)]),
                }
            }
        };
        if let (Some(slot), Some(_)) = (tag_slot, picked)
            && let Some(cell) = self.last_by_tag.get_mut(slot)
        {
            *cell = picked;
            self.epoch += 1;
        }
        picked
    }
}
