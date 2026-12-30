use super::list::ListView;
use super::rows::{FocusItem, Heading, Row};
use super::{Focus, GameSelect};
use crate::action::Nav;
use crate::effect::Effect;
use crate::view::ViewCtx;
use oxysol_core::Variant;

impl GameSelect {
    pub(super) fn move_list(
        &mut self,
        ctx: &ViewCtx<'_>,
        step_fn: impl FnOnce(&mut ListView, &[Row], &[Variant]),
    ) {
        if self.focus == Focus::List {
            let rows = self.rows(ctx);
            step_fn(&mut self.list, &rows, &ctx.settings.favourites);
        }
    }

    pub(super) fn step_focus_vertical(&mut self, down: bool, ctx: &ViewCtx<'_>) -> Effect {
        let rows = self.rows(ctx);
        if self.focus != Focus::List {
            self.focus = Focus::List;
            if down {
                self.list.focus_first(&rows);
            } else {
                self.list.focus_last(&rows);
            }
        } else {
            let step_action = if down { Nav::Down } else { Nav::Up };
            self.list
                .step_action(step_action, &rows, &ctx.settings.favourites);
        }
        Effect::None
    }

    pub(super) fn side_action(&mut self, ctx: &ViewCtx<'_>) -> Effect {
        if self.focus != Focus::List {
            return self.press_toggle(ctx);
        }
        let rows = self.rows(ctx);
        self.fold_current(&rows, ctx)
    }

    pub(super) fn select_action(&mut self, ctx: &ViewCtx<'_>) -> Effect {
        if self.focus != Focus::List {
            return self.press_toggle(ctx);
        }
        let rows = self.rows(ctx);
        self.activate_current(&rows, ctx)
    }

    fn fold_current(&mut self, rows: &[Row], ctx: &ViewCtx<'_>) -> Effect {
        if self.filtering() {
            return Effect::None;
        }
        match self.list.focused_item(rows, &ctx.settings.favourites) {
            Some(FocusItem::Heading(heading)) => self.toggle_fold(heading, ctx),
            Some(FocusItem::Variant(variant)) => {
                let heading = Heading::of(variant, &ctx.settings.favourites);
                self.toggle_fold(heading, ctx)
            }
            None => Effect::None,
        }
    }

    fn activate_current(&mut self, rows: &[Row], ctx: &ViewCtx<'_>) -> Effect {
        match self.list.focused_item(rows, &ctx.settings.favourites) {
            Some(FocusItem::Variant(variant)) => self.start(variant, ctx),
            Some(FocusItem::Heading(heading)) if !self.filtering() => {
                self.toggle_fold(heading, ctx)
            }
            Some(FocusItem::Heading(_)) | None => Effect::None,
        }
    }
}
