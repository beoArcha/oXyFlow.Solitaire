//! The rows of the main menu and the seed pages, padded to one width so that the focus bar of
//! the chosen entry spans the whole list.

use crate::text::width as text_width;
use crate::widgets::menu_list::Row;

/// One row before it is padded to the width of the list.
pub(super) struct Item {
    label: String,
    detail: Option<String>,
    gap_after: bool,
}

impl Item {
    pub(super) fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            gap_after: false,
        }
    }

    pub(super) fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub(super) fn with_gap_after(mut self) -> Self {
        self.gap_after = true;
        self
    }

    fn width(&self) -> usize {
        let detail = self.detail.as_ref().map_or(0, |detail| text_width(detail));
        text_width(&self.label) + detail
    }
}

/// The rows of `items`, every one as wide as the widest.
pub(super) fn rows(items: Vec<Item>) -> Vec<Row> {
    let widest = items.iter().map(Item::width).max().unwrap_or(0);
    items
        .into_iter()
        .map(|item| {
            let filler = " ".repeat(widest.saturating_sub(item.width()));
            let row = match item.detail {
                Some(detail) => Row::new(item.label).with_detail(format!("{detail}{filler}")),
                None => Row::new(format!("{}{}", item.label, filler)),
            };
            if item.gap_after {
                row.with_gap_after()
            } else {
                row
            }
        })
        .collect()
}

/// A list whose rows are all labels.
pub(super) fn label_rows(labels: Vec<String>) -> Vec<Row> {
    rows(labels.into_iter().map(Item::new).collect())
}
