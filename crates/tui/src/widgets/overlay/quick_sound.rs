//! The Maximum volume, Game music and Effects rows of the quick options dialog. All three change
//! the settings at once and are saved for all games, reusing Settings' dependency and
//! unavailability rules.

use ratatui::Frame;
use ratatui::crossterm::event::{KeyEvent, MouseEvent};
use ratatui::layout::Rect;

use super::quick_options::{
    EFFECTS, EFFECTS_LABEL_KEY, GAME_MUSIC, GAME_MUSIC_LABEL_KEY, QuickOptions, SOUND,
    SOUND_LABEL_KEY, leaders, row_style,
};
use crate::action::Nav;
use crate::audio::ChannelSettings;
use crate::i18n::t;
use crate::mouse::{self, contains};
use crate::settings::SoundField;
use crate::text::width as text_width;
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::focus::marker;
use crate::widgets::sound_row::{self, KeyOutcome, RowOutcome, SoundRow};

/// Maximum volume, Game music and Effects.
pub(super) const CHANNEL_ROWS: usize = 3;
/// Rows the sound entries take in the dialog body.
pub(super) const ROWS: u16 = CHANNEL_ROWS as u16;
/// Columns of a row besides its label, leaders and value: the focus mark and the spaces around
/// them.
const ROW_CHROME_COLUMNS: usize = 4;
/// Columns the parentheses around a blocked value take.
const BLOCKED_PARENS_COLUMNS: usize = 2;

pub(super) fn is_channel_blocked(state: &QuickOptions) -> bool {
    state.audio_available
        && SoundField::GAME_MUSIC
            .blocker(state.sound.enabled, state.game_music.enabled, false)
            .is_some()
}

/// Handles a key that belongs to one of the sound rows; `false` leaves it to the rest of the
/// dialog.
pub(super) fn key(state: &mut QuickOptions, key: &KeyEvent, action: Option<Nav>) -> bool {
    if !state.audio_available
        || (matches!(state.focus, GAME_MUSIC | EFFECTS) && is_channel_blocked(state))
    {
        return false;
    }
    let target = match state.focus {
        SOUND => &mut state.sound,
        GAME_MUSIC => &mut state.game_music,
        EFFECTS => &mut state.effects,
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

/// Names the sound rows: a working one by its parts, a refused one as a whole.
#[cfg(feature = "dev")]
pub(super) fn dev_regions(
    state: &QuickOptions,
    areas: [Rect; CHANNEL_ROWS],
    regions: &mut crate::click_targets::Regions,
) {
    let channel_works = state.audio_available && !is_channel_blocked(state);
    let [sound_row, music_row, effects_row] = &state.sound_rows;
    for (id, area, row, value, label_key, works) in [
        (
            "sound",
            areas[0],
            sound_row,
            state.sound,
            SOUND_LABEL_KEY,
            state.audio_available,
        ),
        (
            "music",
            areas[1],
            music_row,
            state.game_music,
            GAME_MUSIC_LABEL_KEY,
            channel_works,
        ),
        (
            "effects",
            areas[2],
            effects_row,
            state.effects,
            EFFECTS_LABEL_KEY,
            channel_works,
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

/// Handles a click or drag on a sound row. `false` leaves the event to the rest of the dialog.
pub(super) fn mouse(
    state: &mut QuickOptions,
    areas: [Rect; CHANNEL_ROWS],
    event: &MouseEvent,
) -> bool {
    if !state.audio_available {
        if let Some(cell) = mouse::left_press(event) {
            for (focus, area) in [
                (SOUND, areas[0]),
                (GAME_MUSIC, areas[1]),
                (EFFECTS, areas[2]),
            ] {
                if contains(area, cell) {
                    state.focus = focus;
                    state.refused = true;
                    return true;
                }
            }
        }
        return false;
    }
    let blocked = is_channel_blocked(state);
    let [sound_row, music_row, effects_row] = &mut state.sound_rows;
    if handle_row(
        sound_row,
        areas[0],
        SOUND_LABEL_KEY,
        &mut state.sound,
        event,
    ) {
        state.focus = SOUND;
        return true;
    }
    if blocked {
        if let Some(cell) = mouse::left_press(event)
            && (contains(areas[1], cell) || contains(areas[2], cell))
        {
            state.focus = SOUND;
            state.refused = true;
            return true;
        }
        return false;
    }
    if handle_row(
        music_row,
        areas[1],
        GAME_MUSIC_LABEL_KEY,
        &mut state.game_music,
        event,
    ) {
        state.focus = GAME_MUSIC;
        return true;
    }
    if handle_row(
        effects_row,
        areas[2],
        EFFECTS_LABEL_KEY,
        &mut state.effects,
        event,
    ) {
        state.focus = EFFECTS;
        return true;
    }
    false
}

/// The sentence under the dialog for the sound rows; the reason when there is no working output.
pub(super) fn description(focus: usize, ctx: &ViewCtx<'_>) -> Option<String> {
    let key = match focus {
        SOUND => "board.options.sound_desc",
        GAME_MUSIC => "board.options.music_desc",
        EFFECTS => "board.options.effects_desc",
        _ => return None,
    };
    Some(t(ctx.audio_status.unavailable_reason_key().unwrap_or(key)).into_owned())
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

struct RowDrawState {
    focused: bool,
    blocked: bool,
    available: bool,
}

fn draw_one(
    frame: &mut Frame,
    area: Rect,
    label_key: &str,
    value: ChannelSettings,
    state: RowDrawState,
    ctx: &ViewCtx<'_>,
) {
    let shown_focus = !state.blocked && state.focused;
    let text = row_text(
        label_key,
        value,
        area.width,
        marker(ctx, shown_focus),
        ctx.glyphs.unicode,
        state.blocked,
    );
    let style = if state.blocked || (!state.available && !shown_focus) {
        ctx.theme.style(Token::TextMuted, Token::Surface)
    } else {
        row_style(shown_focus, ctx)
    };
    sound_row::draw(
        frame,
        area,
        &text,
        style,
        state.available && !state.blocked,
        ctx,
    );
}

pub(super) fn draw(
    frame: &mut Frame,
    areas: [Rect; CHANNEL_ROWS],
    state: &QuickOptions,
    ctx: &ViewCtx<'_>,
) {
    let available = state.audio_available && ctx.audio_status.is_ready();
    let blocked = is_channel_blocked(state);
    draw_one(
        frame,
        areas[0],
        SOUND_LABEL_KEY,
        state.sound,
        RowDrawState {
            focused: state.focus == SOUND,
            blocked: false,
            available,
        },
        ctx,
    );
    draw_one(
        frame,
        areas[1],
        GAME_MUSIC_LABEL_KEY,
        state.game_music,
        RowDrawState {
            focused: state.focus == GAME_MUSIC,
            blocked,
            available,
        },
        ctx,
    );
    draw_one(
        frame,
        areas[2],
        EFFECTS_LABEL_KEY,
        state.effects,
        RowDrawState {
            focused: state.focus == EFFECTS,
            blocked,
            available,
        },
        ctx,
    );
}
