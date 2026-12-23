//! The places of a frame that take a click, collected in the order the mouse handling tries them.

use ratatui::layout::Rect;

use super::targets::{Target, TargetKind, middle_of};
use crate::mouse::contains;
use crate::widgets::footer::FooterMap;

struct Region {
    /// `None` for a place that takes the click and has nothing to name.
    name: Option<(String, TargetKind)>,
    rect: Rect,
}

/// Places in the order a click tries them, so where two overlap the cell belongs to the first.
#[derive(Default)]
pub(crate) struct Regions(Vec<Region>);

impl Regions {
    pub(crate) fn button(&mut self, id: impl Into<String>, rect: Rect) {
        self.add(id, TargetKind::Button, rect);
    }

    pub(crate) fn entry(&mut self, id: impl Into<String>, rect: Rect) {
        self.add(id, TargetKind::Entry, rect);
    }

    pub(crate) fn tab(&mut self, id: impl Into<String>, rect: Rect) {
        self.add(id, TargetKind::Tab, rect);
    }

    pub(crate) fn slider(&mut self, id: impl Into<String>, rect: Rect) {
        self.add(id, TargetKind::Slider, rect);
    }

    /// Takes the cells of `rect` that no earlier place has, without naming them.
    pub(crate) fn cover(&mut self, rect: Rect) {
        self.0.push(Region { name: None, rect });
    }

    /// The buttons of a key line, named after their actions. The prefix keeps them apart from the
    /// entries of the main menu that have the same names.
    pub(crate) fn footer(&mut self, map: &FooterMap) {
        for entry in &map.entries {
            let width = entry.col_end.saturating_sub(entry.col_start);
            self.button(
                format!("footer.{}", key_name(entry.action.label_key())),
                Rect::new(entry.col_start, map.row, width, 1),
            );
        }
    }

    fn add(&mut self, id: impl Into<String>, kind: TargetKind, rect: Rect) {
        self.0.push(Region {
            name: Some((id.into(), kind)),
            rect,
        });
    }

    /// The named places a click reaches, each with a cell that no earlier place takes.
    pub(crate) fn targets(&self) -> Vec<Target> {
        let reached = |(index, region): (usize, &Region)| {
            let (id, kind) = region.name.as_ref()?;
            let earlier = &self.0[..index];
            let cell = middle_of(region.rect, |cell| {
                !earlier.iter().any(|other| contains(other.rect, cell))
            })?;
            Some(Target::new(id.as_str(), *kind, cell))
        };
        self.0.iter().enumerate().filter_map(reached).collect()
    }
}

/// The last part of a localization key, which names a row or an action in every language.
pub(crate) fn key_name(key: &str) -> &str {
    key.rsplit('.').next().unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: Rect = Rect::new(10, 5, 21, 1);

    fn cells(regions: &Regions) -> Vec<(String, u16)> {
        let targets = regions.targets().into_iter();
        targets.map(|target| (target.id, target.x)).collect()
    }

    #[test]
    fn an_overlapped_place_is_clicked_beside_the_one_that_goes_first() {
        let mut regions = Regions::default();
        regions.button("mark", Rect::new(10, 5, 11, 1));
        regions.entry("row", ROW);

        let found = cells(&regions);

        assert_eq!(found, [("mark".to_owned(), 15), ("row".to_owned(), 25)]);
    }

    #[test]
    fn a_covered_or_empty_place_is_not_offered() {
        let mut regions = Regions::default();
        regions.cover(ROW);
        regions.entry("under", ROW);
        regions.entry("never drawn", Rect::default());

        assert_eq!(cells(&regions), []);
    }
}
