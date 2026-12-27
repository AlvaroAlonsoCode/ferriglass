use egui::{
    Color32, Rect, Response, Role, Sense, Shadow, Stroke, StrokeKind, Ui, Widget, WidgetInfo, lerp,
    pos2, vec2,
};

use crate::{Glass, GlassTheme};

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
        let (rect, mut response) = ui.allocate_exact_size(vec2(58.0, 30.0), Sense::click());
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

            let size = vec2(35.0, 25.0) + vec2(5.0, 5.0) * held.max(0.3 * hover);
            let inset = 2.5 + size.x.min(35.0) / 2.0;
            let x = lerp(rect.left() + inset..=rect.right() - inset, t);
            let knob = Rect::from_center_size(pos2(x, rect.center().y), size);
            let white = lerp(245.0..=40.0, held) as u8;
            let mut material = colors
                .clear
                .with_tint(Color32::from_rgba_unmultiplied(255, 255, 255, white));
            material.shadow_blur = 5.0;
            material.fallback = Color32::WHITE;
            // Solid at rest; only a knob that is being moved is glass.
            if held > 0.0 {
                Glass::new(material)
                    .radius(radius)
                    .paint(ui.painter(), knob);
            } else {
                let shadow = Shadow {
                    offset: [0, 1],
                    blur: 5,
                    spread: 0,
                    color: Color32::from_black_alpha(60),
                };
                ui.painter().add(shadow.as_shape(knob, knob.height() / 2.0));
                ui.painter()
                    .rect_filled(knob, knob.height() / 2.0, Color32::WHITE);
            }

            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    radius,
                    Stroke::new(2.0, colors.accent),
                    StrokeKind::Outside,
                );
            }
        }
        response
    }
}
