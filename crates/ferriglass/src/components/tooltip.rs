use egui::{Frame, Margin, Response, WidgetText};

use crate::{Glass, GlassTheme};

/// Show `text` in a glass bubble while `response` is hovered.
pub fn tooltip(response: &Response, text: impl Into<WidgetText>) {
    let mut tooltip = egui::Tooltip::for_enabled(response);
    tooltip.popup = tooltip.popup.frame(Frame::NONE);
    tooltip.show(|ui| {
        let colors = GlassTheme::colors(ui);
        let radius = GlassTheme::get(ui.ctx()).radius.menu;
        Glass::new(colors.glass.panel)
            .radius(radius)
            .inner_margin(Margin::symmetric(12, 7))
            .show(ui, |ui| ui.label(text.into()));
    });
}
