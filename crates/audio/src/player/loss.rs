use super::device::StreamOpError;
use super::shared::NoticeKind;

const CHANNEL_CLOSED: &str = "audio command channel closed";

/// Why a working output stopped. Two equal values are the same error repeating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Loss {
    pub kind: Option<NoticeKind>,
    pub message: String,
}

impl Loss {
    pub(super) fn channel_closed() -> Self {
        Self {
            kind: None,
            message: CHANNEL_CLOSED.to_owned(),
        }
    }
}

/// The error policy of every stream operation: a transient notice keeps the stream and the caller
/// tries again later, anything else loses it.
pub(super) fn fatal_loss(action: &str, error: &StreamOpError) -> Option<Loss> {
    let kind = error.notice_kind();
    if kind.keeps_stream() {
        tracing::debug!(%error, action, "transient stream operation notice");
        return None;
    }
    Some(Loss {
        kind: Some(kind),
        message: format!("{action}: {error}"),
    })
}

/// A device that opens and fails at once must not repeat the same ERROR and INFO on every reopen.
#[derive(Default)]
pub(super) struct LossLog {
    last: Option<Loss>,
    reopen_logged: bool,
}

impl LossLog {
    pub(super) fn lost(&mut self, loss: Loss) {
        if self.last.as_ref() == Some(&loss) {
            tracing::debug!(error = %loss.message, kind = ?loss.kind, "audio output stopped again");
            return;
        }
        tracing::error!(kind = ?loss.kind, "audio output stopped");
        tracing::debug!(error = %loss.message, kind = ?loss.kind, "audio output stopped");
        self.last = Some(loss);
        self.reopen_logged = false;
    }

    pub(super) fn reopened(&mut self, sample_rate: u32) {
        if self.reopen_logged {
            tracing::debug!(sample_rate, "sound output reopened");
            return;
        }
        tracing::info!(sample_rate, "sound output reopened");
        self.reopen_logged = self.last.is_some();
    }

    pub(super) fn recovered(&mut self) {
        *self = Self::default();
    }
}
