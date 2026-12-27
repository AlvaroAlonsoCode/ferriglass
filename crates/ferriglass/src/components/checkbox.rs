use egui::{
    FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use crate::GlassTheme;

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
        const GAP: f32 = 10.0;
        const HEIGHT: f32 = 28.0;
        let colors = GlassTheme::colors(ui);
        let room = (ui.available_width() - BOX - GAP).max(60.0);
        let galley = ui.painter().layout(
            self.label.clone(),
            FontId::proportional(14.0),
            colors.text,
            room,
        );
        let line = galley.size().y / galley.rows.len().max(1) as f32;
        // The box stays next to the first line.
        let margin = (HEIGHT - line).max(0.0) / 2.0;
        let size = vec2(BOX + GAP + galley.size().x, galley.size().y + 2.0 * margin);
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
            let center = pos2(rect.left() + BOX / 2.0, rect.top() + margin + line / 2.0);
            let square = Rect::from_center_size(center, Vec2::splat(BOX));
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let press = ui.ctx().animate_bool(
                response.id.with("press"),
                response.is_pointer_button_down_on(),
            );
            let square = square.shrink(1.5 * press);
            let fill = colors.field.lerp_to_gamma(colors.accent, t);
            let edge = colors.outline.lerp_to_gamma(colors.accent, t);
            let outline = Stroke::new(1.0 + 0.5 * hover, edge.lerp_to_gamma(colors.text, hover));
            ui.painter()
                .rect(square, 7.0, fill, outline, StrokeKind::Inside);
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
            let text = pos2(rect.left() + BOX + GAP, rect.top() + margin);
            ui.painter().galley(text, galley, colors.text);
        }
        response
    }
}
