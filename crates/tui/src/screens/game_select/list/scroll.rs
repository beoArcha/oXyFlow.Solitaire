use super::super::rows::Row;
use super::ListView;
use crate::widgets::scrollbar::Metrics;
use oxysol_core::Variant;

fn nearest_visible_target(
    rows: &[Row],
    scroll: usize,
    height: usize,
    current: usize,
) -> Option<usize> {
    let end = (scroll + height).min(rows.len());
    let visible = scroll..end;
    if visible.contains(&current) && rows.get(current).is_some_and(|r| r.is_focusable()) {
        return None;
    }
    visible
        .clone()
        .filter(|&i| matches!(rows[i], Row::Item(_)))
        .min_by_key(|&i| i.abs_diff(current))
        .or_else(|| {
            visible
                .filter(|&i| rows[i].is_focusable())
                .min_by_key(|&i| i.abs_diff(current))
        })
}

impl ListView {
    pub(super) fn page_size(&self) -> usize {
        self.view_height.max(1)
    }

    pub(super) fn metrics(&self, total: usize) -> Metrics {
        Metrics {
            total,
            view: self.page_size(),
            offset: self.scroll,
        }
    }

    pub(super) fn scroll_to(&mut self, offset: usize, rows: &[Row], favourites: &[Variant]) {
        let height = self.page_size();
        let max_scroll = rows.len().saturating_sub(height);
        self.scroll = offset.min(max_scroll);
        if let Some(pos) = self.focused_row(rows, favourites)
            && let Some(next) = nearest_visible_target(rows, self.scroll, height, pos)
        {
            self.focused = rows[next].focus_item();
        }
    }

    pub(super) fn scroll_by(&mut self, delta: isize, rows: &[Row], favourites: &[Variant]) {
        self.scroll_to(self.scroll.saturating_add_signed(delta), rows, favourites);
    }

    pub(in crate::screens::game_select) fn keep_resolved_in_view(
        &mut self,
        rows: &[Row],
        favourites: &[Variant],
    ) {
        if let Some(pos) = self.focused_row(rows, favourites) {
            self.keep_position_in_view(rows, pos, self.view_height);
        } else {
            self.scroll = 0;
        }
    }

    pub(super) fn keep_position_in_view(&mut self, rows: &[Row], position: usize, height: usize) {
        if height == 0 {
            return;
        }
        let top = if position > 0 && matches!(rows.get(position - 1), Some(Row::Heading { .. })) {
            position - 1
        } else {
            position
        };
        if top < self.scroll {
            self.scroll = top;
        }
        if position >= self.scroll + height {
            self.scroll = position + 1 - height;
        }
        self.scroll = self.scroll.min(rows.len().saturating_sub(height));
    }

    pub(super) fn clamp_in_view(&mut self, rows: &[Row], height: usize, favourites: &[Variant]) {
        self.scroll = self.scroll.min(rows.len().saturating_sub(height));
        if let Some(position) = self.focused_row(rows, favourites) {
            if position < self.scroll {
                self.scroll = position;
            }
            if position >= self.scroll + height {
                self.scroll = position + 1 - height;
            }
            self.scroll = self.scroll.min(rows.len().saturating_sub(height));
        }
    }
}
