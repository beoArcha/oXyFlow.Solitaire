use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering, fence};

use crate::library::{MAX_SOUNDS, MAX_TAGS, Mix, Tag};

const NO_STYLE: u32 = u32::MAX;
const NO_SCENE_TAG: u16 = u16::MAX;
const SCENE_TAG_MASK: u64 = 0xFFFF;
const SCENE_SEQ_SHIFT: u32 = 16;
const BITS_PER_WORD: usize = 64;
const ENABLED_WORDS: usize = MAX_SOUNDS / BITS_PER_WORD;

pub(super) struct Mailbox {
    latest_seq: AtomicU64,
    configure_version: AtomicU64,
    configure_seq: AtomicU64,
    configure_style: AtomicU32,
    configure_master: AtomicU32,
    configure_fades_on_win: AtomicBool,
    configure_gains: [AtomicU32; MAX_SOUNDS],
    configure_enabled: [AtomicU64; ENABLED_WORDS],
    scene: AtomicU64,
    stops: [AtomicU64; MAX_TAGS],
}

impl Mailbox {
    pub(super) fn new() -> Self {
        Self {
            latest_seq: AtomicU64::new(0),
            configure_version: AtomicU64::new(0),
            configure_seq: AtomicU64::new(0),
            configure_style: AtomicU32::new(NO_STYLE),
            configure_master: AtomicU32::new(0),
            configure_fades_on_win: AtomicBool::new(true),
            configure_gains: std::array::from_fn(|_| AtomicU32::new(0)),
            configure_enabled: std::array::from_fn(|_| AtomicU64::new(0)),
            scene: AtomicU64::new(0),
            stops: std::array::from_fn(|_| AtomicU64::new(0)),
        }
    }

    pub(super) fn latest_seq(&self) -> u64 {
        self.latest_seq.load(Ordering::Acquire)
    }

    pub(super) fn configure_seq(&self) -> u64 {
        self.configure_seq.load(Ordering::Acquire)
    }

    pub(super) fn store_configure(&self, seq: u64, mix: &Mix) {
        self.configure_version.fetch_add(1, Ordering::Release);
        self.configure_seq.store(seq, Ordering::Relaxed);
        let style = mix.raw_style().map_or(NO_STYLE, u32::from);
        self.configure_style.store(style, Ordering::Relaxed);
        self.configure_master
            .store(mix.master().to_bits(), Ordering::Relaxed);
        self.configure_fades_on_win
            .store(mix.fades_on_win(), Ordering::Relaxed);
        for (slot, gain) in self.configure_gains.iter().zip(mix.raw_gains().iter()) {
            slot.store(gain.to_bits(), Ordering::Relaxed);
        }
        for (word_idx, word) in self.configure_enabled.iter().enumerate() {
            let base = word_idx * BITS_PER_WORD;
            let mut bits = 0u64;
            for bit in 0..BITS_PER_WORD {
                if mix.raw_enabled()[base + bit] {
                    bits |= 1u64 << bit;
                }
            }
            word.store(bits, Ordering::Relaxed);
        }
        self.configure_version.fetch_add(1, Ordering::Release);
        self.bump_latest(seq);
    }

    pub(super) fn store_scene(&self, seq: u64, tag: Option<Tag>) {
        let tag_word = tag.map_or(NO_SCENE_TAG, |t| u16::from(t.0));
        let packed = (seq << SCENE_SEQ_SHIFT) | u64::from(tag_word);
        self.scene.store(packed, Ordering::Release);
        self.bump_latest(seq);
    }

    pub(super) fn store_stop(&self, seq: u64, tag: Tag) {
        if let Some(slot) = self.stops.get(usize::from(tag.0)) {
            slot.store(seq, Ordering::Release);
            self.bump_latest(seq);
        }
    }

    fn bump_latest(&self, seq: u64) {
        self.latest_seq.fetch_max(seq, Ordering::Release);
    }

    pub(super) fn try_load_configure(&self, after_seq: u64) -> Option<(u64, Mix)> {
        let v1 = self.configure_version.load(Ordering::Acquire);
        if v1 & 1 != 0 {
            return None;
        }
        let seq = self.configure_seq.load(Ordering::Relaxed);
        if seq == 0 || seq <= after_seq {
            return None;
        }
        let style_raw = self.configure_style.load(Ordering::Relaxed);
        let style = (style_raw != NO_STYLE)
            .then(|| u16::try_from(style_raw).ok())
            .flatten();
        let master = f32::from_bits(self.configure_master.load(Ordering::Relaxed));
        let fades_on_win = self.configure_fades_on_win.load(Ordering::Relaxed);
        let gains = std::array::from_fn(|idx| {
            f32::from_bits(self.configure_gains[idx].load(Ordering::Relaxed))
        });
        let enabled = std::array::from_fn(|idx| {
            let word = self.configure_enabled[idx / BITS_PER_WORD].load(Ordering::Relaxed);
            (word & (1u64 << (idx % BITS_PER_WORD))) != 0
        });
        fence(Ordering::Acquire);
        if self.configure_version.load(Ordering::Relaxed) != v1 {
            return None;
        }
        Some((
            seq,
            Mix::from_parts(style, master, fades_on_win, gains, enabled),
        ))
    }

    pub(super) fn load_scene(&self, after_seq: u64) -> Option<(u64, Option<Tag>)> {
        let packed = self.scene.load(Ordering::Acquire);
        let seq = packed >> SCENE_SEQ_SHIFT;
        if seq == 0 || seq <= after_seq {
            return None;
        }
        let tag_word = (packed & SCENE_TAG_MASK) as u16;
        let tag = (tag_word != NO_SCENE_TAG)
            .then(|| u8::try_from(tag_word).ok())
            .flatten()
            .map(Tag);
        Some((seq, tag))
    }

    pub(super) fn next_stop(
        &self,
        applied: &[u64; MAX_TAGS],
        before_seq: u64,
    ) -> Option<(u64, usize)> {
        let mut best: Option<(u64, usize)> = None;
        for (idx, slot) in self.stops.iter().enumerate() {
            let seq = slot.load(Ordering::Acquire);
            if seq == 0 || seq <= applied[idx] || seq >= before_seq {
                continue;
            }
            if best.is_none_or(|(best_seq, _)| seq < best_seq) {
                best = Some((seq, idx));
            }
        }
        best
    }
}
