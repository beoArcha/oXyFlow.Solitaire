use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};

use thiserror::Error;

use crate::PlaylistState;
use crate::library::MAX_TAGS;

/// Maximum byte length stored for a fatal backend error message.
const MAX_FATAL_MESSAGE_BYTES: usize = 160;
/// Atomic state machine values for `fatal_state`: clear, writer active, or message ready.
const FATAL_CLEAR: u8 = 0;
const FATAL_WRITING: u8 = 1;
const FATAL_READY: u8 = 2;

/// Classification of an output stream notice reported by the audio backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NoticeKind {
    #[error("audio device configuration changed")]
    DeviceChanged,
    #[error("audio buffer underrun or overrun")]
    Xrun,
    #[error("real-time audio priority was denied")]
    RealtimeDenied,
    #[error("audio output device is busy")]
    DeviceBusy,
    #[error("audio output device is not available")]
    DeviceNotAvailable,
    #[error("audio host is not available")]
    HostUnavailable,
    #[error("invalid audio input argument")]
    InvalidInput,
    #[error("permission to open audio output was denied")]
    PermissionDenied,
    #[error("audio backend resources exhausted")]
    ResourceExhausted,
    #[error("audio output stream was invalidated")]
    StreamInvalidated,
    #[error("audio output configuration is not supported")]
    UnsupportedConfig,
    #[error("audio stream operation is not supported")]
    UnsupportedOperation,
    #[error("audio backend error")]
    BackendError,
    #[error("unknown audio output error")]
    Other,
}

impl NoticeKind {
    /// True when the backend notice is transient and the stream remains usable.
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
    fatal_state: AtomicU8,
    fatal_kind: AtomicU8,
    fatal_msg_len: AtomicU8,
    fatal_msg: [AtomicU8; MAX_FATAL_MESSAGE_BYTES],
    transient_count: AtomicU32,
    transient_kind: AtomicU8,
    silent: AtomicBool,
    finished_audition: AtomicU32,
    playlist_rng: AtomicU64,
    playlist_last: [AtomicU32; MAX_TAGS],
}

impl CallbackShared {
    pub fn new(initial: PlaylistState) -> Self {
        let playlist_last = std::array::from_fn(|idx| {
            let encoded = encode_last_entry(initial.last_by_tag.get(idx).copied().flatten());
            AtomicU32::new(encoded)
        });
        Self {
            fatal_state: AtomicU8::new(FATAL_CLEAR),
            fatal_kind: AtomicU8::new(0),
            fatal_msg_len: AtomicU8::new(0),
            fatal_msg: std::array::from_fn(|_| AtomicU8::new(0)),
            transient_count: AtomicU32::new(0),
            transient_kind: AtomicU8::new(0),
            silent: AtomicBool::new(true),
            finished_audition: AtomicU32::new(0),
            playlist_rng: AtomicU64::new(initial.rng_state),
            playlist_last,
        }
    }

    /// Records a stream error notice without allocating, locking, or logging.
    pub fn record_notice(&self, kind: NoticeKind, message: Option<&str>) {
        if kind.keeps_stream() {
            self.transient_kind.store(kind.to_u8(), Ordering::Relaxed);
            self.transient_count.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if self
            .fatal_state
            .compare_exchange(
                FATAL_CLEAR,
                FATAL_WRITING,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_err()
        {
            return;
        }
        self.fatal_kind.store(kind.to_u8(), Ordering::Relaxed);
        let bytes = message.unwrap_or("").as_bytes();
        let copy_len = valid_utf8_prefix(bytes, MAX_FATAL_MESSAGE_BYTES);
        for (slot, &byte) in self.fatal_msg.iter().zip(bytes[..copy_len].iter()) {
            slot.store(byte, Ordering::Relaxed);
        }
        self.fatal_msg_len.store(copy_len as u8, Ordering::Relaxed);
        self.fatal_state.store(FATAL_READY, Ordering::Release);
    }

    pub fn is_failed(&self) -> bool {
        self.fatal_state.load(Ordering::Acquire) == FATAL_READY
    }

    #[cfg(test)]
    pub(crate) fn fatal_kind(&self) -> Option<NoticeKind> {
        if !self.is_failed() {
            return None;
        }
        NoticeKind::from_u8(self.fatal_kind.load(Ordering::Relaxed))
    }

    pub(crate) fn fatal_error(&self) -> (NoticeKind, String) {
        if !self.is_failed() {
            return (NoticeKind::Other, NoticeKind::Other.to_string());
        }
        let kind = NoticeKind::from_u8(self.fatal_kind.load(Ordering::Relaxed))
            .unwrap_or(NoticeKind::Other);
        let len =
            usize::from(self.fatal_msg_len.load(Ordering::Relaxed)).min(MAX_FATAL_MESSAGE_BYTES);
        let mut buf = [0_u8; MAX_FATAL_MESSAGE_BYTES];
        for (dst, src) in buf[..len].iter_mut().zip(self.fatal_msg[..len].iter()) {
            *dst = src.load(Ordering::Relaxed);
        }
        let msg = std::str::from_utf8(&buf[..len])
            .ok()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map_or_else(|| kind.to_string(), str::to_owned);
        (kind, msg)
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

    pub(super) fn finished_audition(&self) -> u32 {
        self.finished_audition.load(Ordering::Acquire)
    }

    pub(super) fn set_finished_audition(&self, id: u32) {
        self.finished_audition.store(id, Ordering::Release);
    }

    pub(super) fn sync_playlist(&self, state: PlaylistState) {
        self.playlist_rng.store(state.rng_state, Ordering::Relaxed);
        for (slot, &entry) in self.playlist_last.iter().zip(state.last_by_tag.iter()) {
            slot.store(encode_last_entry(entry), Ordering::Relaxed);
        }
    }

    pub(super) fn playlist_state(&self) -> PlaylistState {
        let rng_state = self.playlist_rng.load(Ordering::Relaxed);
        let last_by_tag = std::array::from_fn(|idx| {
            decode_last_entry(self.playlist_last[idx].load(Ordering::Relaxed))
        });
        PlaylistState {
            rng_state,
            last_by_tag,
        }
    }
}

fn encode_last_entry(entry: Option<u16>) -> u32 {
    entry.map_or(0, |id| u32::from(id) + 1)
}

fn decode_last_entry(encoded: u32) -> Option<u16> {
    u16::try_from(encoded.checked_sub(1)?).ok()
}

fn valid_utf8_prefix(bytes: &[u8], limit: usize) -> usize {
    let mut len = bytes.len().min(limit);
    while len > 0 && std::str::from_utf8(&bytes[..len]).is_err() {
        len -= 1;
    }
    len
}
