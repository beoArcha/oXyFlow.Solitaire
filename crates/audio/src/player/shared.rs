use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};

use crate::PlaylistState;
use crate::library::MAX_TAGS;

/// Classification of an output stream notice reported by the audio backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    DeviceChanged,
    Xrun,
    RealtimeDenied,
    DeviceBusy,
    DeviceNotAvailable,
    HostUnavailable,
    InvalidInput,
    PermissionDenied,
    ResourceExhausted,
    StreamInvalidated,
    UnsupportedConfig,
    UnsupportedOperation,
    BackendError,
    Other,
}

impl NoticeKind {
    /// True when the backend notice is transient and the stream remains usable (finding 1).
    pub const fn keeps_stream(self) -> bool {
        matches!(
            self,
            Self::DeviceChanged | Self::Xrun | Self::RealtimeDenied
        )
    }

    const fn to_u8(self) -> u8 {
        match self {
            Self::DeviceChanged => 1,
            Self::Xrun => 2,
            Self::RealtimeDenied => 3,
            Self::DeviceBusy => 4,
            Self::DeviceNotAvailable => 5,
            Self::HostUnavailable => 6,
            Self::InvalidInput => 7,
            Self::PermissionDenied => 8,
            Self::ResourceExhausted => 9,
            Self::StreamInvalidated => 10,
            Self::UnsupportedConfig => 11,
            Self::UnsupportedOperation => 12,
            Self::BackendError => 13,
            Self::Other => 14,
        }
    }

    const fn from_u8(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::DeviceChanged),
            2 => Some(Self::Xrun),
            3 => Some(Self::RealtimeDenied),
            4 => Some(Self::DeviceBusy),
            5 => Some(Self::DeviceNotAvailable),
            6 => Some(Self::HostUnavailable),
            7 => Some(Self::InvalidInput),
            8 => Some(Self::PermissionDenied),
            9 => Some(Self::ResourceExhausted),
            10 => Some(Self::StreamInvalidated),
            11 => Some(Self::UnsupportedConfig),
            12 => Some(Self::UnsupportedOperation),
            13 => Some(Self::BackendError),
            14 => Some(Self::Other),
            _ => None,
        }
    }
}

/// Lock-free state shared between the audio callback and the interface thread.
pub struct CallbackShared {
    failed: AtomicBool,
    fatal_kind: AtomicU8,
    transient_count: AtomicU32,
    transient_kind: AtomicU8,
    silent: AtomicBool,
    playlist_rng: AtomicU64,
    playlist_last: [AtomicU32; MAX_TAGS],
}

impl CallbackShared {
    pub fn new(initial: PlaylistState) -> Self {
        let playlist_last = std::array::from_fn(|idx| {
            let encoded = initial
                .last_by_tag
                .get(idx)
                .copied()
                .flatten()
                .map_or(0, |entry| u32::from(entry) + 1);
            AtomicU32::new(encoded)
        });
        Self {
            failed: AtomicBool::new(false),
            fatal_kind: AtomicU8::new(0),
            transient_count: AtomicU32::new(0),
            transient_kind: AtomicU8::new(0),
            silent: AtomicBool::new(true),
            playlist_rng: AtomicU64::new(initial.rng_state),
            playlist_last,
        }
    }

    /// Records a stream error notice without allocating, locking, or logging.
    pub fn record_notice(&self, kind: NoticeKind) {
        if kind.keeps_stream() {
            self.transient_kind.store(kind.to_u8(), Ordering::Relaxed);
            self.transient_count.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let _first_fatal = self
            .fatal_kind
            .compare_exchange(0, kind.to_u8(), Ordering::AcqRel, Ordering::Relaxed)
            .is_ok();
        self.failed.store(true, Ordering::Release);
    }

    pub fn is_failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }

    pub fn fatal_kind(&self) -> Option<NoticeKind> {
        NoticeKind::from_u8(self.fatal_kind.load(Ordering::Acquire))
    }

    pub fn transient_snapshot(&self) -> (u32, Option<NoticeKind>) {
        let count = self.transient_count.load(Ordering::Relaxed);
        let kind = NoticeKind::from_u8(self.transient_kind.load(Ordering::Relaxed));
        (count, kind)
    }

    pub fn is_silent(&self) -> bool {
        self.silent.load(Ordering::Acquire)
    }

    pub(super) fn set_silent(&self, silent: bool) {
        self.silent.store(silent, Ordering::Release);
    }

    pub(super) fn sync_playlist(&self, state: PlaylistState) {
        self.playlist_rng.store(state.rng_state, Ordering::Relaxed);
        for (slot, entry) in self.playlist_last.iter().zip(state.last_by_tag.iter()) {
            let encoded = entry.map_or(0, |idx| u32::from(idx) + 1);
            slot.store(encoded, Ordering::Relaxed);
        }
    }

    pub fn playlist_state(&self) -> PlaylistState {
        let rng_state = self.playlist_rng.load(Ordering::Relaxed);
        let last_by_tag = std::array::from_fn(|idx| {
            let encoded = self.playlist_last[idx].load(Ordering::Relaxed);
            encoded
                .checked_sub(1)
                .and_then(|val| u16::try_from(val).ok())
        });
        PlaylistState {
            rng_state,
            last_by_tag,
        }
    }
}
