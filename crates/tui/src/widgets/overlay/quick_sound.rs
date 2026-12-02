//! The Sound and Music rows of the quick options dialog. Both change the settings at once and are
//! saved for every game, unlike the aids, which are choices of the running game.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use super::quick_options::{MUSIC, QuickOptions, SOUND, leaders, row_style};
use crate::action::Action;
use crate::audio::{AudioStatus, ChannelSettings};
use crate::i18n::t;
use crate::screens::ViewCtx;
use crate::screens::focus::marker;
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome, SoundRow};

/// Rows the two sound entries take in the dialog body.
pub(super) const ROWS: u16 = 2;

/// Handles a key that belongs to the Sound or Music row; `false` leaves it to the rest of the
/// dialog.
pub(super) fn key(state: &mut QuickOptions, key: &KeyEvent, action: Option<Action>) -> bool {
    let target = match state.focus {
        SOUND => &mut state.sound,
        MUSIC => &mut state.music,
        _ => return false,
    };
    match sound_row::handle_key(key, action, *target, false) {
        KeyOutcome::Changed(next) => {
            *target = next;
            true
        }
        KeyOutcome::Consumed => true,
        KeyOutcome::Ignored | KeyOutcome::StartTyping(_) => false,
    }
}

fn handle_row(
    row: &mut SoundRow,
    area: Rect,
    label_key: &str,
    value: &mut ChannelSettings,
    event: &MouseEvent,
) -> bool {
    let text = row_text(label_key, *value, area.width, " ", true);
    row.record(&text, area);
    match row.handle_mouse(event, *value, false) {
        RowOutcome::Handled { changed, .. } => {
            if let Some(next) = changed {
                *value = next;
            }
            true
        }
        RowOutcome::Ignored => false,
    }
}

/// Handles a click or drag on the Sound or Music row. `false` leaves the event to the rest of the
/// dialog.
pub(super) fn mouse(
    state: &mut QuickOptions,
    sound: Rect,
    music: Rect,
    event: &MouseEvent,
) -> bool {
    let [sound_row, music_row] = &mut state.sound_rows;
    if handle_row(
        sound_row,
        sound,
        "board.options.sound",
        &mut state.sound,
        event,
    ) {
        state.focus = SOUND;
        return true;
    }
    if handle_row(
        music_row,
        music,
        "settings.row.music_enabled",
        &mut state.music,
        event,
    ) {
        state.focus = MUSIC;
        return true;
    }
    false
}

/// The sentence under the dialog for the sound rows; the reason when there is no working output.
pub(super) fn description(focus: usize, ctx: &ViewCtx<'_>) -> Option<String> {
    let key = match focus {
        SOUND => "board.options.sound_desc",
        MUSIC => "board.options.music_desc",
        _ => return None,
    };
    Some(t(unavailable_reason(ctx.audio_status).unwrap_or(key)).into_owned())
}

const fn unavailable_reason(status: AudioStatus) -> Option<&'static str> {
    match status {
        AudioStatus::Ready => None,
        AudioStatus::RemoteSession => Some("settings.audio.remote"),
        AudioStatus::NotBuilt => Some("settings.audio.not_built"),
        AudioStatus::NoDevice => Some("settings.audio.no_device"),
        AudioStatus::StyleFailed => Some("settings.audio.style_failed"),
    }
}

fn row_text(
    label_key: &str,
    value: ChannelSettings,
    width: u16,
    mark: &str,
    unicode: bool,
) -> String {
    let name = t(label_key);
    let leaders = leaders(&name);
    let used = name.chars().count() + leaders.chars().count() + 4;
    let used = u16::try_from(used).unwrap_or(u16::MAX);
    let track_width = sound_row::track_width_for(width.saturating_sub(used));
    let content = sound_row::value_text(value, track_width, unicode, None);
    format!("{mark} {name} {leaders} {content}")
}

pub(super) fn draw(
    frame: &mut Frame,
    sound: Rect,
    music: Rect,
    state: &QuickOptions,
    ctx: &ViewCtx<'_>,
) {
    let mut draw_one = |area: Rect, label_key: &str, value: ChannelSettings, focused: bool| {
        let text = row_text(
            label_key,
            value,
            area.width,
            marker(ctx, focused),
            ctx.glyphs.unicode,
        );
        sound_row::draw(frame, area, &text, row_style(focused, ctx));
    };
    draw_one(
        sound,
        "board.options.sound",
        state.sound,
        state.focus == SOUND,
    );
    draw_one(
        music,
        "settings.row.music_enabled",
        state.music,
        state.focus == MUSIC,
    );
}
