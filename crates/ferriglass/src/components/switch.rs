use egui::{
    Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, lerp, pos2, vec2,
};

use crate::{
    GlassTheme,
    parts::{focus_ring, knob},
};

/// An on/off switch whose knob turns to glass while it is held.
#[must_use = "add it with ui.add"]
pub struct Switch<'a> {
    on: &'a mut bool,
    label: String,
}

impl<'a> Switch<'a> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            on,
            label: label.into(),
        }
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let unit = GlassTheme::get(ui.ctx()).control_height / 28.0;
        // Easier to hit than what is painted.
        let area = vec2(36.0, 22.0) * unit;
        let (area, mut response) = ui.allocate_exact_size(area, Sense::click());
        let rect = Rect::from_center_size(area.center(), vec2(36.0, 16.0) * unit);
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let on = *self.on;
        response
            .widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, &self.label));

        if ui.is_rect_visible(rect) {
            let t = ui.ctx().animate_bool_responsive(response.id, on);
            let held = ui.ctx().animate_bool(
                response.id.with("held"),
                response.is_pointer_button_down_on(),
            );
            let radius = rect.height() / 2.0;
            let track = colors.track.lerp_to_gamma(colors.accent, t);
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            // Without an edge, a switch that is off is easy to miss.
            let edge = colors.outline.lerp_to_gamma(colors.text, hover);
            let outline = Stroke::new(1.0, edge.lerp_to_gamma(track, t));
            ui.painter()
                .rect(rect, radius, track, outline, StrokeKind::Inside);

            let rest = vec2(21.0, 13.0) * unit;
            let size = rest + vec2(5.0, 5.0) * unit * held.max(0.3 * hover);
            let inset = (rect.height() - rest.y + rest.x) / 2.0;
            let x = lerp(rect.left() + inset..=rect.right() - inset, t);
            let handle = Rect::from_center_size(pos2(x, rect.center().y), size);
            knob(ui, handle, held);

            if response.has_focus() {
                focus_ring(ui, rect, radius, StrokeKind::Outside);
            }
        }
        response
    }
}
