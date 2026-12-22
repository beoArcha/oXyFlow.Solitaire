//! The key line of the settings screen.

use super::arrows::glyphs;
use super::options::{Field, SoundField};
use super::tabs::Tab;
use super::view::is_unavailable_field;
use super::{FOOTER, SettingsScreen, listen};
use crate::action::{Action, Nav};
use crate::i18n::{t, tf};
use crate::input::primary_key;
use crate::screens::ViewCtx;
use crate::widgets::footer::{KeyHint, Segment, key_segments};

const SOUND_FOOTER: [KeyHint; 3] = [
    (Action::Nav(Nav::Select), "settings.footer.toggle"),
    FOOTER[1],
    FOOTER[2],
];
const PLAYER_FOOTER: [KeyHint; 3] = [
    (Action::Nav(Nav::Select), "settings.footer.open"),
    FOOTER[1],
    FOOTER[2],
];
const SEGMENT_GAP: &str = "   ";

impl SettingsScreen {
    pub(super) fn key_line(&self, ctx: &ViewCtx<'_>) -> Vec<Segment> {
        if self.typed.is_some() {
            return joined(vec![
                vec![Segment::plain(t("settings.footer.editing"))],
                key_segments(&FOOTER[2..]),
            ]);
        }
        let focus = self.focused_field();
        let inert = focus.is_some_and(|field| is_unavailable_field(field, ctx));
        let is_sound_row = focus.is_some_and(Field::is_sound_row);
        let has_arrows = !inert && !focus.is_some_and(Field::is_action);
        let hints = if is_sound_row {
            SOUND_FOOTER
        } else if focus == Some(Field::Sound(SoundField::Player)) {
            PLAYER_FOOTER
        } else {
            FOOTER
        };
        let mut groups = Vec::new();
        if has_arrows && is_sound_row {
            groups.push(vec![arrows(ctx)]);
        }
        groups.push(vec![tabs()]);
        if !inert {
            let mut select = key_segments(&hints[..1]);
            if has_arrows && !is_sound_row {
                select.insert(0, arrows_before_select(ctx));
            }
            groups.push(select);
        }
        if self.tab == Tab::Sound
            && let Some(segment) = listen::segment(ctx, focus)
        {
            groups.push(vec![segment]);
        }
        groups.push(key_segments(&hints[1..]));
        joined(groups)
    }
}

/// The arrows in front of the select key, for a row where both change the value: one word names
/// what they do.
fn arrows_before_select(ctx: &ViewCtx<'_>) -> Segment {
    let (left, right) = glyphs(ctx);
    Segment::plain(format!("{left} {right} / "))
}

fn arrows(ctx: &ViewCtx<'_>) -> Segment {
    let (left, right) = glyphs(ctx);
    Segment::plain(tf(
        "settings.footer.arrows",
        &[("arrows", &format!("{left} {right}"))],
    ))
}

fn tabs() -> Segment {
    let prev = primary_key(Nav::FocusPrevious).unwrap_or_default();
    let next = primary_key(Nav::FocusNext).unwrap_or_default();
    Segment::plain(tf(
        "settings.footer.tabs",
        &[("prev", &prev), ("next", &next)],
    ))
}

fn joined(groups: Vec<Vec<Segment>>) -> Vec<Segment> {
    groups
        .into_iter()
        .reduce(|mut line, group| {
            line.push(Segment::plain(SEGMENT_GAP));
            line.extend(group);
            line
        })
        .unwrap_or_default()
}
