use super::device::{PlayerError, StreamOpError};
use super::shared::NoticeKind;

const CHANNEL_CLOSED: &str = "audio command channel closed";

fn error_chain_text(error: &(dyn std::error::Error + 'static)) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        current = cause.source();
    }
    text
}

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

    fn from_player_error(error: &PlayerError) -> Self {
        Self {
            kind: Some(error.notice_kind()),
            message: error_chain_text(error),
        }
    }
}

/// The error policy of every stream operation: a transient notice keeps the stream and the caller
/// tries again later, anything else loses it.
pub(super) fn fatal_loss(action: &str, error: &StreamOpError) -> Option<Loss> {
    let kind = error.notice_kind();
    if kind.keeps_stream() {
        tracing::debug!(
            error = error as &dyn std::error::Error,
            action,
            "transient stream operation notice"
        );
        return None;
    }
    Some(Loss {
        kind: Some(kind),
        message: format!("{action}: {error}"),
    })
}

/// A device that opens and fails at once must not repeat the same WARN, INFO or DEBUG on every reopen.
#[derive(Default)]
pub(super) struct LossLog {
    last: Option<Loss>,
    last_reopen_error: Option<Loss>,
    reopen_logged: bool,
}

impl LossLog {
    pub(super) fn lost(&mut self, loss: Loss) {
        if self.last.as_ref() == Some(&loss) {
            tracing::debug!(error = %loss.message, kind = ?loss.kind, "audio output stopped again");
            return;
        }
        tracing::warn!(kind = ?loss.kind, "audio output stopped");
        tracing::debug!(error = %loss.message, kind = ?loss.kind, "audio output stopped");
        self.last = Some(loss);
        self.reopen_logged = false;
    }

    pub(super) fn reopen_failed(&mut self, error: &PlayerError) {
        if !tracing::enabled!(tracing::Level::DEBUG) {
            return;
        }
        let loss = Loss::from_player_error(error);
        if self.last_reopen_error.as_ref() == Some(&loss) {
            return;
        }
        tracing::debug!(
            kind = ?loss.kind,
            error = error as &dyn std::error::Error,
            "sound output reopen failed"
        );
        self.last_reopen_error = Some(loss);
    }

    pub(super) fn reopened(&mut self, sample_rate: u32) {
        self.last_reopen_error = None;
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
