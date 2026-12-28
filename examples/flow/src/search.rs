//! A round button that opens into a search field. The filters break off it, and so do the results.

use backdrop::Wallpaper;
use eframe::egui::{Id, Key, Rect, Ui, Vec2, pos2, vec2};
use ferriglass::{
    GlassFlow, GlassTheme,
    components::{
        button::Button,
        list::{List, ListRow},
        search_field::SearchField,
    },
};

use crate::{GAP, fill, padded};

const HEIGHT: f32 = 44.0;
const WIDTH: f32 = 340.0;
/// Results at a time.
const SHOWN: usize = 4;

const KINDS: [&str; 3] = ["All", "Places", "Photos"];
const FOUND: [(&str, &str); 9] = [
    ("Granite Ridge", "Places"),
    ("Granite at dawn", "Photos"),
    ("Crab Lagoon", "Places"),
    ("Crab on the beach", "Photos"),
    ("Pine Valley", "Places"),
    ("Pines in the rain", "Photos"),
    ("Rust Canyon", "Places"),
    ("Glass Peak", "Places"),
    ("Peak in the clouds", "Photos"),
];

#[derive(Default)]
pub struct Search {
    open: bool,
    query: String,
    kind: usize,
}

impl Search {
    pub fn ui(&mut self, ui: &mut Ui) {
        let window = ui.max_rect();
        let dark = ui.visuals().dark_mode;
        Wallpaper::Lagoon.paint(ui.painter(), window, dark, 0.0);

        let field = Id::unique("search field");
        if self.open && self.query.is_empty() && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.open = false;
        }
        // The results are a shape of their own, so they are part of the step.
        let step = (self.open, self.open && !self.query.is_empty());
        let (open, results) = step;
        // Closing clears the query, and this frame still shows what it found before.
        let found = results.then(|| self.found());

        let top = window.top() + 80.0;
        let row = Rect::from_center_size(
            pos2(window.center().x, top + HEIGHT / 2.0),
            vec2(WIDTH, HEIGHT),
        );
        GlassFlow::new("search", step)
            .material(GlassTheme::colors(ui).glass.panel)
            .show(ui, |flow| {
                if !open {
                    let round = Rect::from_center_size(row.center(), Vec2::splat(HEIGHT));
                    let search = Button::icon("🔍", "Search").ghost();
                    if flow.shape("search", round).show(|ui| fill(ui, search)) {
                        self.open = true;
                        flow.ui.memory_mut(|m| m.request_focus(field));
                    }
                    return;
                }

                let left = row.with_max_x(row.right() - HEIGHT - GAP);
                // Doesn't fade in again when the results come.
                let shape = flow.shape("search", left).content("field");
                shape.show(|ui| {
                    ui.add_space(8.0);
                    let search = SearchField::new(&mut self.query).hint("Places and photos");
                    let glass = ui.max_rect().intersect(ui.clip_rect());
                    let width = glass.width() - 16.0;
                    ui.add(search.width(width).id(field));
                });
                let right = row.with_min_x(row.right() - HEIGHT);
                let close = flow.shape("close", right).content("close");
                if close.show(|ui| fill(ui, Button::icon("✖", "Close").ghost())) {
                    *self = Self::default();
                }

                let width = (WIDTH - 2.0 * GAP) / KINDS.len() as f32;
                let filters = row.translate(vec2(0.0, HEIGHT + GAP));
                for (i, kind) in KINDS.into_iter().enumerate() {
                    let left = filters.left() + i as f32 * (width + GAP);
                    let rect = Rect::from_min_size(pos2(left, filters.top()), vec2(width, 32.0));
                    let button = if self.kind == i {
                        Button::new(kind).prominent()
                    } else {
                        Button::new(kind).ghost()
                    };
                    let filter = flow.shape(kind, rect).from("search").content(kind);
                    if filter.show(|ui| fill(ui, button)) {
                        self.kind = i;
                    }
                }

                if let Some(found) = found {
                    let rows = found.len().clamp(1, SHOWN) as f32;
                    let below = filters.top() + 32.0 + GAP;
                    let size = vec2(WIDTH, 38.0 * rows + 2.0 * GAP);
                    let rect = Rect::from_min_size(pos2(row.left(), below), size);
                    let shape = flow.shape("results", rect).from(KINDS[1]).radius(24.0);
                    shape.show(|ui| padded(ui, GAP, |ui| show(ui, &found)));
                }
            });
    }

    fn found(&self) -> Vec<(&'static str, &'static str)> {
        let query = self.query.to_lowercase();
        let matches = |(name, kind): &(&str, &str)| {
            name.to_lowercase().contains(&query) && (self.kind == 0 || *kind == KINDS[self.kind])
        };
        FOUND.into_iter().filter(matches).take(SHOWN).collect()
    }
}

fn show(ui: &mut Ui, found: &[(&str, &str)]) {
    List::new().show(ui, |list| {
        for (name, kind) in found {
            list.text(ListRow::new(*name).value(*kind));
        }
        if found.is_empty() {
            list.text("Nothing found");
        }
    });
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use crate::tests::{Only, click, harness, strip};
    use eframe::egui::{Event, Modifiers, PointerButton, Theme};
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn flows() {
        strip(
            "search",
            [400.0, 340.0],
            Search::ui,
            Search::default,
            "Search",
        );
    }

    #[test]
    fn typing_filters_what_is_found() {
        let mut harness = harness([760.0, 560.0], Theme::Light, Search::ui, Search::default());
        click(&mut harness, "Search");
        // The field has the focus at once.
        harness.event(Event::Text("crab".into()));
        harness.run_steps(60);
        harness.get_by_label("Crab Lagoon");
        assert!(harness.query_by_label("Pine Valley").is_none());
        click(&mut harness, "Photos");
        assert!(harness.query_by_label("Crab Lagoon").is_none());
        harness.get_by_label("Crab on the beach");
        click(&mut harness, "Close");
        assert!(!harness.state().open);
        harness.get_by_label("Search");
    }

    #[test]
    fn closing_starts_from_what_was_shown() {
        let state = Search {
            open: true,
            query: "crab".into(),
            kind: 0,
        };
        let mut harness = harness([760.0, 560.0], Theme::Light, Search::ui, state);
        harness.run_steps(40);
        harness.get_by_label("Crab Lagoon");
        let pos = harness.get_by_label("Close").rect().center();
        harness.hover_at(pos);
        harness.step();
        // Below the two results, where all of them would reach.
        let below = |harness: &mut Harness<'_, Only<Search>>| {
            harness.render().unwrap().get_pixel(1000, 670).0
        };
        let before = below(&mut harness);
        for pressed in [true, false] {
            // `click` would skip the frame that counts.
            harness.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            harness.step();
        }
        assert!(!harness.state().open);
        let after = below(&mut harness);
        assert!(before[0].abs_diff(after[0]) < 20, "{before:?}, {after:?}");
    }
}
