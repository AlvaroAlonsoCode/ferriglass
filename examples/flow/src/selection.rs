//! Pick photos, and what you can do with them flows out of the bar.

use backdrop::Wallpaper;
use eframe::egui::{
    Align2, Color32, FontId, Rect, RichText, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2,
    vec2,
};
use ferriglass::{GlassFlow, GlassTheme, components::button::Button};

use crate::{GAP, fill};

const HEIGHT: f32 = 44.0;
const COLUMNS: usize = 4;
const PHOTOS: usize = 16;

#[derive(Clone, Copy)]
struct Photo {
    number: usize,
    selected: bool,
    favourite: bool,
}

pub struct Selection {
    photos: Vec<Photo>,
}

impl Default for Selection {
    fn default() -> Self {
        let photo = |number| Photo {
            number,
            selected: false,
            favourite: false,
        };
        Self {
            photos: (1..=PHOTOS).map(photo).collect(),
        }
    }
}

impl Selection {
    pub fn ui(&mut self, ui: &mut Ui) {
        self.grid(ui);

        let window = ui.max_rect();
        let count = self.photos.iter().filter(|photo| photo.selected).count();
        let selecting = count > 0;
        let width = if selecting { 120.0 } else { 160.0 };
        let center = pos2(window.center().x, window.bottom() - 20.0 - HEIGHT / 2.0);
        let bar = Rect::from_center_size(center, vec2(width, HEIGHT));
        // One round button to the left of the bar, and two to the right.
        let round = |i: f32| {
            let x = center.x + i.signum() * (width - HEIGHT) / 2.0 + i * (HEIGHT + GAP);
            Rect::from_center_size(pos2(x, center.y), vec2(HEIGHT, HEIGHT))
        };
        GlassFlow::new("selection", selecting).show(ui, |flow| {
            flow.shape("bar", bar).show(|ui| {
                if selecting {
                    title(ui, &format!("{count} selected"));
                } else if self.photos.is_empty() {
                    if fill(ui, Button::new("Bring them back").ghost()) {
                        *self = Self::default();
                    }
                } else {
                    title(ui, "Pick some photos");
                }
            });
            if !selecting {
                return;
            }
            let clear = Button::icon("✖", "Clear the selection").ghost();
            if flow.shape("clear", round(-1.0)).show(|ui| fill(ui, clear)) {
                self.photos.iter_mut().for_each(|p| p.selected = false);
            }
            let favourite = Button::icon("★", "Favourite").ghost();
            let shape = flow.shape("favourite", round(1.0));
            if shape.show(|ui| fill(ui, favourite)) {
                for photo in self.photos.iter_mut().filter(|p| p.selected) {
                    photo.favourite = !photo.favourite;
                    photo.selected = false;
                }
            }
            let delete = Button::icon("🗑", "Delete").ghost();
            // Out of the bar as well, instead of the star that isn't there yet.
            let shape = flow.shape("delete", round(2.0)).from("bar");
            if shape.show(|ui| fill(ui, delete)) {
                self.photos.retain(|photo| !photo.selected);
            }
        });
    }

    fn grid(&mut self, ui: &mut Ui) {
        let window = ui.max_rect();
        let colors = GlassTheme::colors(ui);
        ui.painter().rect_filled(window, 0.0, colors.page);
        let rows = PHOTOS / COLUMNS;
        let cell = window.size() / vec2(COLUMNS as f32, rows as f32);
        for (i, photo) in self.photos.iter_mut().enumerate() {
            let at = vec2((i % COLUMNS) as f32, (i / COLUMNS) as f32);
            let rect = Rect::from_min_size(window.min + at * cell, cell).shrink(1.0);
            let label = format!("Photo {}", photo.number);
            let response = ui.interact(rect, ui.scope_id().with(photo.number), Sense::click());
            let selected = photo.selected;
            response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, selected, &label));
            if response.clicked() {
                photo.selected = !photo.selected;
            }

            let picture = Wallpaper::ALL[photo.number % 3];
            let dark = photo.number % 5 == 0;
            picture.paint(ui.painter(), rect, dark, photo.number as f32);
            let painter = ui.painter();
            if photo.favourite {
                let font = FontId::proportional(16.0);
                let at = rect.left_top() + vec2(8.0, 6.0);
                painter.text(at, Align2::LEFT_TOP, "★", font, Color32::WHITE);
            }
            if photo.selected {
                let stroke = Stroke::new(4.0, colors.accent);
                painter.rect_stroke(rect, 0.0, stroke, StrokeKind::Inside);
            }
            if response.has_focus() {
                let stroke = Stroke::new(2.0, Color32::WHITE);
                painter.rect_stroke(rect.shrink(6.0), 0.0, stroke, StrokeKind::Inside);
            }
        }
    }
}

fn title(ui: &mut Ui, text: &str) {
    // egui's own colour for labels is too faint for glass.
    let text = RichText::new(text).color(GlassTheme::colors(ui).text);
    ui.centered_and_justified(|ui| ui.label(text));
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use crate::tests::{click, harness, strip};
    use eframe::egui::Theme;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn flows() {
        strip(
            "selection",
            [400.0, 340.0],
            Selection::ui,
            Selection::default,
            "Photo 6",
        );
    }

    #[test]
    fn actions_come_with_the_first_photo_and_leave_with_the_last() {
        let state = Selection::default();
        let mut harness = harness([760.0, 560.0], Theme::Light, Selection::ui, state);
        harness.run_steps(2);
        assert!(harness.query_by_label("Delete").is_none());
        click(&mut harness, "Photo 1");
        click(&mut harness, "Photo 2");
        harness.get_by_label("2 selected");
        click(&mut harness, "Delete");
        assert_eq!(harness.state().photos.len(), PHOTOS - 2);
        assert!(harness.query_by_label("Delete").is_none());
        click(&mut harness, "Photo 3");
        click(&mut harness, "Favourite");
        assert!(harness.state().photos[0].favourite);
        harness.get_by_label("Pick some photos");
    }
}
