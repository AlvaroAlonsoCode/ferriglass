use egui::{
    FontId, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::dropdown_menu::DropdownMenu;
use crate::GlassTheme;

/// A field that picks one value from a list.
#[must_use = "call show"]
pub struct Select<'a, T> {
    selected: &'a mut T,
    label: String,
    placeholder: String,
    options: Vec<(T, String)>,
    width: f32,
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

    /// The response is marked as changed when another option is picked.
    pub fn show(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let height = GlassTheme::get(ui.ctx()).control_height;
        let (rect, mut response) = ui.allocate_exact_size(vec2(self.width, height), Sense::click());
        let current = self.options.iter().find(|(v, _)| v == self.selected);
        let (text, color) = match current {
            Some((_, text)) => (text.clone(), colors.text),
            None => (self.placeholder, colors.muted),
        };
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), &self.label);
            info.current_text_value = Some(text.clone());
            info
        });

        if ui.is_rect_visible(rect) {
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let press = ui.ctx().animate_bool(
                response.id.with("press"),
                response.is_pointer_button_down_on(),
            );
            let edge = colors.outline.lerp_to_gamma(colors.text, hover);
            let outline = Stroke::new(1.0 + 0.5 * hover, edge);
            ui.painter().rect(
                rect,
                height / 2.0,
                colors.field,
                outline,
                StrokeKind::Inside,
            );
            let pressed = colors.fill.gamma_multiply(press);
            ui.painter().rect_filled(rect, height / 2.0, pressed);
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    height / 2.0,
                    Stroke::new(2.0, colors.accent),
                    StrokeKind::Outside,
                );
            }
            let room = rect.width() - 48.0;
            let galley = WidgetText::from(egui::RichText::new(text).color(color)).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                room,
                FontId::proportional(14.0),
            );
            let position = pos2(rect.left() + 16.0, rect.center().y - galley.size().y / 2.0);
            ui.painter().galley(position, galley, color);
            let center = pos2(rect.right() - 18.0, rect.center().y);
            for direction in [-1.0, 1.0] {
                let points = [vec2(-3.5, 2.5), vec2(0.0, 6.0), vec2(3.5, 2.5)];
                let points = points.map(|p| center + vec2(p.x, p.y * direction)).to_vec();
                ui.painter().line(points, Stroke::new(1.5, colors.muted));
            }
        }

        let selected = self.selected;
        let picked = DropdownMenu::new(&response)
            .min_width(self.width)
            .show(|menu| {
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
