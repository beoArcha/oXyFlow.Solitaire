//! The board-aid rows of the quick options dialog: drawing, blocking under Quick move, stepping,
//! and mouse clicks, using the same aid definitions and dependency rules as Settings.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use super::quick_options::{AID_START, QuickOptions, leaders, row_style};
use crate::i18n::t;
use crate::settings::{Aid, Aids, AuraStyle};
use crate::theme::Token;
use crate::view::ViewCtx;
use crate::widgets::focus::marker;

pub(super) fn aid_at(index: usize) -> Option<Aid> {
    index
        .checked_sub(AID_START)
        .and_then(|offset| Aid::ALL.get(offset).copied())
}

pub(super) fn index_of(aid: Aid) -> Option<usize> {
    Aid::ALL
        .iter()
        .position(|candidate| *candidate == aid)
        .map(|offset| AID_START + offset)
}

pub(super) fn blocking_index(aids: &Aids, index: usize) -> Option<usize> {
    aid_at(index)
        .and_then(|aid| aid.blocking_aid(aids))
        .and_then(index_of)
}

pub(super) fn is_blocked(aids: &Aids, aura_style: AuraStyle, index: usize) -> bool {
    aid_at(index)
        .and_then(|aid| aid.blocker(aura_style, aids.quick_move, aids.hint_mode))
        .is_some()
}

pub(super) fn step(state: &mut QuickOptions, index: usize, forward: bool) {
    if is_blocked(&state.aids, state.aura_style, index) {
        state.refused = true;
        return;
    }
    if let Some(aid) = aid_at(index) {
        state.aids = aid.stepped(&state.aids, forward);
    }
}

pub(super) fn click(state: &mut QuickOptions, index: usize) {
    if is_blocked(&state.aids, state.aura_style, index) {
        if let Some(blocker) = blocking_index(&state.aids, index) {
            state.focus = blocker;
        }
        state.refused = true;
        return;
    }
    state.focus = index;
    step(state, index, true);
}

fn row_text(
    aid: Aid,
    state: &QuickOptions,
    focused: bool,
    blocked: bool,
    columns: u16,
    ctx: &ViewCtx<'_>,
) -> String {
    let name = t(aid.label_key()).into_owned();
    let leaders = leaders(&name);
    let value = aid.value_for_size(&state.aids, columns, ctx.settings.interface_size);
    let shown = if blocked { format!("({value})") } else { value };
    format!("{} {name} {leaders} {shown}", marker(ctx, focused))
}

pub(super) fn draw(
    frame: &mut Frame,
    rows: &[Rect],
    state: &QuickOptions,
    columns: u16,
    ctx: &ViewCtx<'_>,
) {
    for (offset, (aid, row)) in Aid::ALL.iter().zip(rows.iter().skip(AID_START)).enumerate() {
        let index = AID_START + offset;
        let blocked = aid
            .blocker(
                state.aura_style,
                state.aids.quick_move,
                state.aids.hint_mode,
            )
            .is_some();
        let focused = !blocked && index == state.focus;
        let text = row_text(*aid, state, focused, blocked, columns, ctx);
        let style = if blocked {
            ctx.theme.style(Token::TextMuted, Token::Surface)
        } else {
            row_style(focused, ctx)
        };
        frame.render_widget(Paragraph::new(Line::styled(text, style)), *row);
    }
}
