use std::ops::RangeInclusive;

use egui::{
    Color32, Key, Rect, Response, Sense, Shadow, Stroke, StrokeKind, Ui, Widget, WidgetInfo, lerp,
    pos2, remap_clamp, vec2,
};

use crate::{Glass, GlassTheme};

/// A slider whose knob magnifies the track while it is dragged.
#[must_use = "add it with ui.add"]
pub struct Slider<'a> {
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    label: String,
    width: Option<f32>,
}

impl<'a> Slider<'a> {
    /// `label` is what screen readers announce; it isn't painted.
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>, label: impl Into<String>) -> Self {
        Self {
            value,
            range,
            label: label.into(),
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let width = self.width.unwrap_or(ui.spacing().slider_width.max(180.0));
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(width, 30.0), Sense::click_and_drag());
        let (min, max) = (*self.range.start(), *self.range.end());
        let ends = rect.left() + 18.0..=rect.right() - 18.0;

        let mut value = *self.value;
        if let Some(pointer) = response.interact_pointer_pos() {
            value = remap_clamp(pointer.x, ends.clone(), min..=max);
        }
        if response.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let steps = ui.input(|i| {
                i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32
            });
            value = (value + steps * (max - min) / 20.0).clamp(min.min(max), max.max(min));
        }
        if value != *self.value {
            *self.value = value;
            response.mark_changed();
        }
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), value as f64, &self.label));

        if ui.is_rect_visible(rect) {
            let x = remap_clamp(value, min..=max, ends);
            let track = Rect::from_center_size(rect.center(), vec2(rect.width(), 6.0));
            let outline = Stroke::new(1.0, colors.outline);
            ui.painter()
                .rect(track, 3.0, colors.track, outline, StrokeKind::Inside);
            let filled = track.with_max_x(x);
            ui.painter().rect_filled(filled, 3.0, colors.accent);

            let held = ui.ctx().animate_bool(
                response.id.with("held"),
                response.is_pointer_button_down_on(),
            );
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let knob = Rect::from_center_size(
                pos2(x, rect.center().y),
                vec2(34.0, 22.0) + vec2(8.0, 8.0) * held.max(0.25 * hover),
            );
            let white = lerp(245.0..=30.0, held) as u8;
            let mut material = colors
                .clear
                .with_tint(Color32::from_rgba_unmultiplied(255, 255, 255, white));
            material.shadow_blur = 5.0;
            material.fallback = Color32::WHITE;
            // Solid at rest; only a knob that is being moved is glass.
            if held > 0.0 {
                Glass::new(material)
                    .radius(knob.height())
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
                    knob.expand(1.0),
                    knob.height() / 2.0,
                    Stroke::new(2.0, colors.accent),
                    StrokeKind::Outside,
                );
            }
        }
        response
    }
}
