use egui::{Response, Sense, Ui, Widget, vec2};

use crate::GlassTheme;

/// A thin line between groups of content.
#[must_use = "add it with ui.add"]
pub struct Separator {
    vertical: bool,
    length: Option<f32>,
}

impl Separator {
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            length: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            vertical: true,
            length: None,
        }
    }

    /// Defaults to the available width, or to the height of a control when vertical.
    pub fn length(mut self, length: f32) -> Self {
        self.length = Some(length);
        self
    }
}

impl Widget for Separator {
    fn ui(self, ui: &mut Ui) -> Response {
        let color = GlassTheme::colors(ui).separator;
        let size = if self.vertical {
            let height = GlassTheme::get(ui.ctx()).control_height * 0.6;
            vec2(9.0, self.length.unwrap_or(height))
        } else if ui.is_sizing_pass() {
            // Asking for all the width here would stretch a popup to the whole window.
            vec2(self.length.unwrap_or(0.0), 9.0)
        } else {
            vec2(self.length.unwrap_or(ui.available_width()), 9.0)
        };
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let line = if self.vertical {
            rect.shrink2(vec2(4.0, 0.0))
        } else {
            rect.shrink2(vec2(0.0, 4.0))
        };
        ui.painter().rect_filled(line, 0.0, color);
        response
    }
}
