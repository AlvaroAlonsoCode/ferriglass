use egui::{
    FontId, Rect, RectAlign, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    WidgetText, pos2, vec2,
};

use super::dropdown_menu::DropdownMenu;
use crate::{
    GlassTheme,
    parts::{Plate, focus_ring},
};

/// Between the value and the arrow.
const GAP: f32 = 8.0;

/// A button that picks one value from a list.
#[must_use = "call show"]
pub struct Select<'a, T> {
    selected: &'a mut T,
    label: String,
    placeholder: String,
    options: Vec<(T, String)>,
    width: f32,
    inline: bool,
}

impl<'a, T: PartialEq + Clone> Select<'a, T> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new(selected: &'a mut T, label: impl Into<String>) -> Self {
        Self {
            selected,
            label: label.into(),
            placeholder: "Select…".into(),
            options: Vec::new(),
            width: 200.0,
            inline: false,
        }
    }

    pub fn option(mut self, value: T, text: impl Into<String>) -> Self {
        self.options.push((value, text.into()));
        self
    }

    /// Shown while the value isn't one of the options.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Only the value and a small arrow, as wide as they need, for the end of a row of a list. The width
    /// is the most it takes.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    /// The response is marked as changed when another option is picked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let height = theme.control_height;
        let current = self.options.iter().find(|(v, _)| v == self.selected);
        let (text, color) = match current {
            Some((_, text)) => (text.clone(), colors.text),
            None => (self.placeholder, colors.muted),
        };
        // The arrow sits on a disc of its own when the rest has no background.
        let (start, disc) = if self.inline {
            (0.0, height * 5.0 / 7.0)
        } else {
            (14.0, height)
        };
        let galley = WidgetText::from(egui::RichText::new(&text).color(color)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            self.width - start - GAP - disc,
            FontId::proportional(theme.text.body),
        );
        let width = if self.inline {
            galley.size().x + GAP + disc
        } else {
            self.width
        };
        let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &self.label);
            info.current_text_value = Some(text.clone());
            info
        });

        if ui.is_rect_visible(rect) {
            let center = pos2(rect.right() - disc / 2.0, rect.center().y);
            let background = if self.inline {
                Rect::from_center_size(center, Vec2::splat(disc))
            } else {
                rect
            };
            Plate::control(ui)
                .response(&response)
                .paint(ui.painter(), background);
            if response.has_focus() {
                focus_ring(
                    ui,
                    background,
                    background.height() / 2.0,
                    StrokeKind::Inside,
                );
            }
            let position = pos2(rect.left() + start, center.y - galley.size().y / 2.0);
            ui.painter().galley(position, galley, color);
            for direction in [-1.0, 1.0] {
                let points = [vec2(-3.0, 2.0), vec2(0.0, 5.0), vec2(3.0, 2.0)];
                let points = points.map(|p| center + vec2(p.x, p.y * direction)).to_vec();
                ui.painter().line(points, Stroke::new(1.5, colors.text));
            }
        }

        let selected = self.selected;
        let menu = if self.inline {
            DropdownMenu::new(&response).align(RectAlign::BOTTOM_END)
        } else {
            DropdownMenu::new(&response).min_width(self.width)
        };
        let picked = menu.show(|menu| {
            let mut picked = None;
            for (value, text) in self.options {
                if menu.option(value == *selected, text).clicked() {
                    picked = Some(value);
                }
            }
            picked
        });
        if let Some(value) = picked.and_then(|menu| menu.inner)
            && value != *selected
        {
            *selected = value;
            response.mark_changed();
        }
        response
    }
}
