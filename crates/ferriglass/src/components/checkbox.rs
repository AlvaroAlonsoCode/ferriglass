use egui::{
    FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use crate::{Glass, GlassTheme};

/// A checkbox with its label. Clicking either one toggles it.
#[must_use = "add it with ui.add"]
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: String,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            checked,
            label: label.into(),
        }
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        const BOX: f32 = 22.0;
        let colors = GlassTheme::colors(ui);
        let galley = ui.painter().layout_no_wrap(
            self.label.clone(),
            FontId::proportional(14.0),
            colors.text,
        );
        let size = vec2(BOX + 10.0 + galley.size().x, galley.size().y.max(28.0));
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
        if response.clicked() {
            *self.checked = !*self.checked;
            response.mark_changed();
        }
        let checked = *self.checked;
        response.widget_info(|| {
            WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), checked, &self.label)
        });

        if ui.is_rect_visible(rect) {
            let t = ui.ctx().animate_bool_responsive(response.id, checked);
            let center = pos2(rect.left() + BOX / 2.0, rect.center().y);
            let square = Rect::from_center_size(center, Vec2::splat(BOX));
            let tint = colors.regular.tint.lerp_to_gamma(colors.accent, t);
            let mut material = colors.regular.with_tint(tint).with_shadow(0.1);
            material.shadow_blur = 4.0;
            Glass::new(material).radius(7.0).paint(ui.painter(), square);
            // Glass alone is hard to spot on a plain background.
            let outline = Stroke::new(1.0, colors.track.gamma_multiply(1.0 - t));
            ui.painter()
                .rect_stroke(square, 7.0, outline, StrokeKind::Inside);
            if t > 0.0 {
                let scale = 0.6 + 0.4 * t;
                let points = [vec2(-4.5, 0.5), vec2(-1.5, 3.5), vec2(4.5, -3.5)];
                let points = points.map(|p| center + p * scale).to_vec();
                let stroke = Stroke::new(2.0, colors.on_accent.gamma_multiply(t));
                ui.painter().line(points, stroke);
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    square,
                    7.0,
                    Stroke::new(2.0, colors.accent),
                    StrokeKind::Outside,
                );
            }
            let text = pos2(
                square.right() + 10.0,
                rect.center().y - galley.size().y / 2.0,
            );
            ui.painter().galley(text, galley, colors.text);
        }
        response
    }
}
