use super::rows::{self, FocusItem, Heading, items};
use super::{Focus, GameSelect};
use crate::effect::Effect;
use crate::settings::Settings;
use crate::view::ViewCtx;
use oxysol_core::Variant;

impl GameSelect {
    pub(super) fn toggle_fold(&mut self, heading: Heading, ctx: &ViewCtx<'_>) -> Effect {
        let group = heading.group();
        let mut folded_families = ctx.settings.folded_families.clone();
        if let Some(pos) = folded_families.iter().position(|saved| *saved == group) {
            folded_families.remove(pos);
        } else {
            folded_families.push(group);
            self.list.set_focus_item(FocusItem::Heading(heading));
        }
        let rows = rows::build(
            self.catalog,
            &ctx.settings.favourites,
            &folded_families,
            self.query(),
        );
        self.list
            .keep_resolved_in_view(&rows, &ctx.settings.favourites);
        Effect::Apply(Settings {
            folded_families,
            ..ctx.settings.clone()
        })
    }

    pub(super) fn toggle_favourite(&mut self, variant: Variant, ctx: &ViewCtx<'_>) -> Effect {
        let mut favourites = ctx.settings.favourites.clone();
        match favourites.iter().position(|saved| *saved == variant) {
            Some(position) => {
                favourites.remove(position);
            }
            None => favourites.push(variant),
        }
        let rows = rows::build(
            self.catalog,
            &favourites,
            &ctx.settings.folded_families,
            self.query(),
        );
        if items(&rows).contains(&variant) {
            self.list.set_focus_item(FocusItem::Variant(variant));
        } else {
            self.list
                .set_focus_item(FocusItem::Heading(Heading::Favourites));
        }
        self.list.keep_resolved_in_view(&rows, &favourites);
        Effect::Apply(Settings {
            favourites,
            ..ctx.settings.clone()
        })
    }

    pub(super) fn toggle_focused_favourite(&mut self, ctx: &ViewCtx<'_>) -> Effect {
        if self.focus != Focus::List {
            return Effect::None;
        }
        let rows = self.rows(ctx);
        match self.list.focused_item(&rows, &ctx.settings.favourites) {
            Some(FocusItem::Variant(variant)) => self.toggle_favourite(variant, ctx),
            Some(FocusItem::Heading(_)) | None => Effect::None,
        }
    }
}
