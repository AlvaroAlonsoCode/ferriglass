use egui::{
    FontId, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, pos2,
    vec2,
};

use crate::{GlassTheme, parts::focus_ring};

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
        const GAP: f32 = 8.0;
        let colors = GlassTheme::colors(ui);
        let theme = GlassTheme::get(ui.ctx());
        let radius = theme.radius.small;
        let unit = theme.control_height / 28.0;
        let side = 16.0 * unit;
        let room = (ui.available_width() - side - GAP).max(60.0);
        let galley = ui.painter().layout(
            self.label.clone(),
            FontId::proportional(theme.text.body),
            colors.text,
            room,
        );
        let line = galley.size().y / galley.rows.len().max(1) as f32;
        // The box stays next to the first line.
        let margin = (22.0 * unit - line).max(0.0) / 2.0;
        let size = vec2(side + GAP + galley.size().x, galley.size().y + 2.0 * margin);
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
            let center = pos2(rect.left() + side / 2.0, rect.top() + margin + line / 2.0);
            let square = Rect::from_center_size(center, Vec2::splat(side));
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let press = ui.ctx().animate_bool(
                response.id.with("press"),
                response.is_pointer_button_down_on(),
            );
            let square = square.shrink(press);
            let fill = colors.field.lerp_to_gamma(colors.accent, t);
            let edge = colors.outline.lerp_to_gamma(colors.accent, t);
            let outline = Stroke::new(1.0 + 0.5 * hover, edge.lerp_to_gamma(colors.text, hover));
            ui.painter()
                .rect(square, radius, fill, outline, StrokeKind::Inside);
            if t > 0.0 {
                let scale = (0.6 + 0.4 * t) * unit * 0.75;
                let points = [vec2(-4.5, 0.5), vec2(-1.5, 3.5), vec2(4.5, -3.5)];
                let points = points.map(|p| center + p * scale).to_vec();
                let stroke = Stroke::new(1.8 * unit, colors.on_accent.gamma_multiply(t));
                ui.painter().line(points, stroke);
            }
            if response.has_focus() {
                focus_ring(ui, square, radius, StrokeKind::Outside);
            }
            let text = pos2(rect.left() + side + GAP, rect.top() + margin);
            ui.painter().galley(text, galley, colors.text);
        }
        response
    }
}
