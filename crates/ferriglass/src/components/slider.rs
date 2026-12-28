use std::ops::RangeInclusive;

use egui::{
    Key, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, pos2, remap_clamp, vec2,
};

use crate::{
    GlassTheme,
    parts::{focus_ring, knob},
};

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
        let unit = GlassTheme::get(ui.ctx()).control_height / 28.0;
        let knob_size = vec2(20.0, 16.0) * unit;
        let width = self.width.unwrap_or(ui.spacing().slider_width.max(180.0));
        let (rect, mut response) =
            ui.allocate_exact_size(vec2(width, 22.0 * unit), Sense::click_and_drag());
        let (min, max) = (*self.range.start(), *self.range.end());
        let ends = rect.left() + knob_size.x / 2.0..=rect.right() - knob_size.x / 2.0;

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
            let track = Rect::from_center_size(rect.center(), vec2(rect.width(), 6.0 * unit));
            let radius = track.height() / 2.0;
            let outline = Stroke::new(1.0, colors.outline);
            ui.painter()
                .rect(track, radius, colors.track, outline, StrokeKind::Inside);
            let filled = track.with_max_x(x);
            ui.painter().rect_filled(filled, radius, colors.accent);

            let held = ui.ctx().animate_bool(
                response.id.with("held"),
                response.is_pointer_button_down_on(),
            );
            let hover = ui
                .ctx()
                .animate_bool(response.id.with("hover"), response.hovered());
            let handle = Rect::from_center_size(
                pos2(x, rect.center().y),
                knob_size + vec2(8.0, 6.0) * unit * held.max(0.25 * hover),
            );
            knob(ui, handle, held);

            if response.has_focus() {
                focus_ring(
                    ui,
                    handle.expand(1.0),
                    handle.height() / 2.0,
                    StrokeKind::Outside,
                );
            }
        }
        response
    }
}
