//! The Sound and Music rows of the quick options dialog. Both change the settings at once and are
//! saved for all games, reusing Settings' dependency and unavailability rules.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use super::quick_options::{
    MUSIC, MUSIC_LABEL_KEY, QuickOptions, SOUND, SOUND_LABEL_KEY, leaders, row_style,
};
use crate::action::Nav;
use crate::app::FontFacts;
use crate::audio::ChannelSettings;
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::screens::ViewCtx;
use crate::screens::focus::marker;
use crate::screens::settings::dependencies::blocking_switch_parts;
use crate::screens::settings::options::{Field, SoundField};
use crate::screens::settings::unavailable_reason_key;
use crate::settings::AuraStyle;
use crate::theme::Token;
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome, SoundRow};
use crate::widgets::text::width as text_width;

/// One row for Sound and one for Music.
pub(super) const CHANNEL_ROWS: usize = 2;
/// Rows the two sound entries take in the dialog body.
pub(super) const ROWS: u16 = CHANNEL_ROWS as u16;
/// Columns of a row besides its label, leaders and value: the focus mark and the spaces around
/// them.
const ROW_CHROME_COLUMNS: usize = 4;
/// Columns the parentheses around a blocked value take.
const BLOCKED_PARENS_COLUMNS: usize = 2;

pub(super) fn is_music_blocked(state: &QuickOptions) -> bool {
    blocking_switch_parts(
        Field::Sound(SoundField::MUSIC),
        (
            state.sound.enabled,
            state.music.enabled,
            AuraStyle::Halo,
            true,
        ),
        state.audio_available,
        FontFacts::default(),
    )
    .is_some()
}

/// Handles a key that belongs to the Sound or Music row; `false` leaves it to the rest of the
/// dialog.
pub(super) fn key(state: &mut QuickOptions, key: &KeyEvent, action: Option<Nav>) -> bool {
    if !state.audio_available || (state.focus == MUSIC && is_music_blocked(state)) {
        return false;
    }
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

/// Places the parts of a row on `area`, as [`draw`] shows them there.
fn record_row(row: &mut SoundRow, area: Rect, label_key: &str, value: ChannelSettings) {
    row.record(
        &row_text(label_key, value, area.width, " ", true, false),
        area,
    );
}

/// Names the Sound and Music rows: a working one by its parts, a refused one as a whole.
#[cfg(feature = "dev")]
pub(super) fn dev_regions(
    state: &QuickOptions,
    sound: Rect,
    music: Rect,
    regions: &mut crate::headless::regions::Regions,
) {
    let music_works = state.audio_available && !is_music_blocked(state);
    let [sound_row, music_row] = &state.sound_rows;
    for (id, area, row, value, label_key, works) in [
        (
            "sound",
            sound,
            sound_row,
            state.sound,
            SOUND_LABEL_KEY,
            state.audio_available,
        ),
        (
            "music",
            music,
            music_row,
            state.music,
            MUSIC_LABEL_KEY,
            music_works,
        ),
    ] {
        if works {
            let mut row = row.clone();
            record_row(&mut row, area, label_key, value);
            row.dev_regions(id, false, regions);
        } else {
            regions.entry(id, area);
        }
    }
}

fn handle_row(
    row: &mut SoundRow,
    area: Rect,
    label_key: &str,
    value: &mut ChannelSettings,
    event: &MouseEvent,
) -> bool {
    record_row(row, area, label_key, *value);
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
    if !state.audio_available {
        if let Some(cell) = mouse::left_press(event) {
            if contains(sound, cell) {
                state.focus = SOUND;
                state.refused = true;
                return true;
            }
            if contains(music, cell) {
                state.focus = MUSIC;
                state.refused = true;
                return true;
            }
        }
        return false;
    }
    let blocked = is_music_blocked(state);
    let [sound_row, music_row] = &mut state.sound_rows;
    if handle_row(sound_row, sound, SOUND_LABEL_KEY, &mut state.sound, event) {
        state.focus = SOUND;
        return true;
    }
    if blocked {
        if let Some(cell) = mouse::left_press(event)
            && contains(music, cell)
        {
            state.focus = SOUND;
            state.refused = true;
            return true;
        }
        return false;
    }
    if handle_row(music_row, music, MUSIC_LABEL_KEY, &mut state.music, event) {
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
    Some(t(unavailable_reason_key(ctx.audio_status).unwrap_or(key)).into_owned())
}

fn row_text(
    label_key: &str,
    value: ChannelSettings,
    width: u16,
    mark: &str,
    unicode: bool,
    blocked: bool,
) -> String {
    let name = t(label_key);
    let leaders = leaders(&name);
    let extra = if blocked { BLOCKED_PARENS_COLUMNS } else { 0 };
    let used = text_width(&name) + text_width(&leaders) + ROW_CHROME_COLUMNS + extra;
    let used = u16::try_from(used).unwrap_or(u16::MAX);
    let track_width = sound_row::track_width_for(width.saturating_sub(used));
    let content = sound_row::value_text(value, track_width, unicode, None);
    let shown = if blocked {
        format!("({content})")
    } else {
        content
    };
    format!("{mark} {name} {leaders} {shown}")
}

pub(super) fn draw(
    frame: &mut Frame,
    sound: Rect,
    music: Rect,
    state: &QuickOptions,
    ctx: &ViewCtx<'_>,
) {
    let available = state.audio_available && ctx.audio_status.is_ready();
    let sound_focused = state.focus == SOUND;
    let sound_text = row_text(
        SOUND_LABEL_KEY,
        state.sound,
        sound.width,
        marker(ctx, sound_focused),
        ctx.glyphs.unicode,
        false,
    );
    let sound_style = if !available && !sound_focused {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    } else {
        row_style(sound_focused, ctx)
    };
    let sound_filled = if available || sound_focused {
        ctx.theme.style(Token::Accent, Token::Surface)
    } else {
        sound_style
    };
    sound_row::draw(frame, sound, &sound_text, sound_style, sound_filled);
    let blocked = is_music_blocked(state);
    let music_focused = !blocked && state.focus == MUSIC;
    let music_text = row_text(
        MUSIC_LABEL_KEY,
        state.music,
        music.width,
        marker(ctx, music_focused),
        ctx.glyphs.unicode,
        blocked,
    );
    let music_style = if blocked || (!available && !music_focused) {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    } else {
        row_style(music_focused, ctx)
    };
    let music_filled = if !blocked && (available || music_focused) {
        ctx.theme.style(Token::Accent, Token::Surface)
    } else {
        music_style
    };
    sound_row::draw(frame, music, &music_text, music_style, music_filled);
}
