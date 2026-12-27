use egui::{Response, Sense, Ui, Vec2, Widget};

use crate::GlassTheme;

/// A pulsing placeholder for content that is still loading.
#[must_use = "add it with ui.add"]
pub struct Skeleton {
    size: Vec2,
    radius: Option<f32>,
}

impl Skeleton {
    pub fn new(size: impl Into<Vec2>) -> Self {
        Self {
            size: size.into(),
            radius: None,
        }
    }

    /// A round placeholder, for an avatar.
    pub fn circle(diameter: f32) -> Self {
        Self::new(Vec2::splat(diameter)).radius(diameter / 2.0)
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }
}

impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if ui.is_rect_visible(rect) {
            // An app that turns animations off gets a still placeholder.
            let pulse = if ui.style().animation_time > 0.0 {
                ui.ctx().request_repaint();
                let time = ui.input(|i| i.time);
                0.75 + 0.25 * (time * 3.0).sin() as f32
            } else {
                1.0
            };
            let color = GlassTheme::colors(ui).track.gamma_multiply(pulse);
            let radius = self
                .radius
                .unwrap_or(GlassTheme::get(ui.ctx()).radius.small);
            ui.painter().rect_filled(rect, radius, color);
        }
        response
    }
}
