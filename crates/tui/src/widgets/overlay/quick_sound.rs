//! The sound rows of the quick options dialog: the all-sound switch and the master volume slider.
//! Both change the settings at once and are saved for every game, unlike the aids, which are
//! choices of the running game.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::quick_options::{QuickOptions, SOUND, VOLUME, leaders, row_style};
use crate::action::Action;
use crate::audio::AudioStatus;
use crate::i18n::t;
use crate::mouse;
use crate::screens::ViewCtx;
use crate::screens::focus::marker;
use crate::widgets::slider;

/// Rows the two sound entries take in the dialog body.
pub(super) const ROWS: u16 = 2;

/// Switches the sound off and remembers its level, or back on at the remembered level. The slider
/// never changes the remembered level, so the steps on its way down to 0 are not remembered.
pub(super) fn toggle(state: &mut QuickOptions) {
    if state.volume == 0 {
        state.volume = state.restore;
    } else {
        state.restore = state.volume;
        state.volume = 0;
    }
}

/// Handles a key that belongs to the sound rows; `false` leaves it to the rest of the dialog.
pub(super) fn key(state: &mut QuickOptions, key: &KeyEvent, action: Option<Action>) -> bool {
    match state.focus {
        SOUND => match action {
            Some(Action::Left | Action::Right | Action::Select) => {
                toggle(state);
                true
            }
            _ => false,
        },
        VOLUME => {
            if let Some(value) = slider::key_value(key, state.volume) {
                state.volume = value;
                return true;
            }
            matches!(action, Some(Action::Select))
        }
        _ => false,
    }
}

/// Handles a click or drag on the volume track and a click on either sound row. `false` leaves the
/// event to the rest of the dialog.
pub(super) fn mouse(
    state: &mut QuickOptions,
    sound: Rect,
    volume: Rect,
    event: &MouseEvent,
) -> bool {
    let text = volume_row(state, volume.width, " ", true);
    state.slider.record_track(&text, volume);
    if let Some(value) = state.slider.mouse_value(event) {
        state.volume = value;
        state.focus = VOLUME;
        return true;
    }
    let Some(cell) = mouse::left_press(event) else {
        return false;
    };
    if mouse::contains(sound, cell) {
        state.focus = SOUND;
        toggle(state);
        return true;
    }
    if mouse::contains(volume, cell) {
        state.focus = VOLUME;
        return true;
    }
    false
}

/// The sentence under the dialog for the sound rows; the reason when there is no working output.
pub(super) fn description(focus: usize, ctx: &ViewCtx<'_>) -> Option<String> {
    let key = match focus {
        SOUND => "board.options.sound_desc",
        VOLUME => "board.options.volume_desc",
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

fn sound_row(state: &QuickOptions, mark: &str) -> String {
    let name = t("board.options.sound");
    let leaders = leaders(&name);
    let value = t(if state.volume == 0 {
        "settings.value.off"
    } else {
        "settings.value.on"
    });
    format!("{mark} {name} {leaders} {value}")
}

fn volume_row(state: &QuickOptions, width: u16, mark: &str, unicode: bool) -> String {
    let name = t("settings.row.master");
    let leaders = leaders(&name);
    let used = name.chars().count() + leaders.chars().count() + 4;
    let used = u16::try_from(used).unwrap_or(u16::MAX);
    let content_width = width.saturating_sub(used).max(1);
    let content = slider::content_text(content_width, state.volume, unicode);
    format!("{mark} {name} {leaders} {content}")
}

pub(super) fn draw(
    frame: &mut Frame,
    sound: Rect,
    volume: Rect,
    state: &QuickOptions,
    ctx: &ViewCtx<'_>,
) {
    let focused = state.focus == SOUND;
    let text = sound_row(state, marker(ctx, focused));
    frame.render_widget(
        Paragraph::new(Line::styled(text, row_style(focused, ctx))),
        sound,
    );
    let focused = state.focus == VOLUME;
    let text = volume_row(
        state,
        volume.width,
        marker(ctx, focused),
        ctx.glyphs.unicode,
    );
    frame.render_widget(
        Paragraph::new(Line::styled(text, row_style(focused, ctx))),
        volume,
    );
}
