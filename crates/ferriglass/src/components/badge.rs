use egui::{
    Color32, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, WidgetText,
    epaint::text::TextWrapMode, vec2,
};

use crate::{Glass, GlassTheme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Glass,
    Accent,
    Destructive,
    Outline,
}

/// A small label for a status or a count.
#[must_use = "add it with ui.add"]
pub struct Badge {
    text: String,
    variant: BadgeVariant,
}

impl Badge {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            variant: BadgeVariant::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Widget for Badge {
    fn ui(self, ui: &mut Ui) -> Response {
        let colors = GlassTheme::colors(ui);
        let (tint, text) = match self.variant {
            BadgeVariant::Glass => (Some(colors.regular.tint), colors.text),
            BadgeVariant::Accent => (Some(colors.accent.gamma_multiply(0.9)), colors.on_accent),
            BadgeVariant::Destructive => (
                Some(colors.destructive.gamma_multiply(0.9)),
                colors.on_accent,
            ),
            BadgeVariant::Outline => (None, colors.text),
        };
        let galley = WidgetText::from(egui::RichText::new(&self.text).size(12.0).color(text))
            .into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Small,
            );
        let size = vec2((galley.size().x + 18.0).max(22.0), 22.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), &self.text));
        if let Some(tint) = tint {
            let mut material = colors.regular.with_tint(tint).with_shadow(0.08);
            material.shadow_blur = 4.0;
            Glass::new(material).radius(11.0).paint(ui.painter(), rect);
        } else {
            let stroke = Stroke::new(1.0, colors.muted);
            ui.painter()
                .rect_stroke(rect, 11.0, stroke, StrokeKind::Inside);
        }
        let position = rect.center() - galley.size() / 2.0;
        ui.painter().galley(position, galley, Color32::PLACEHOLDER);
        response
    }
}
