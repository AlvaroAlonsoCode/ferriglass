use egui::{InnerResponse, Margin, Ui, vec2};

use crate::{Glass, GlassTheme};

/// A glass capsule that holds a row of controls, usually ghost buttons.
#[derive(Default)]
#[must_use = "call show"]
pub struct Toolbar;

impl Toolbar {
    pub fn new() -> Self {
        Self
    }

    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let colors = GlassTheme::colors(ui);
        Glass::new(colors.regular)
            .radius(f32::INFINITY)
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                ui.horizontal(content).inner
            })
    }
}
