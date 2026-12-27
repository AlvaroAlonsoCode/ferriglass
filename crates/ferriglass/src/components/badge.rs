use egui::{
    Color32, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, WidgetText,
    epaint::text::TextWrapMode, vec2,
};

use crate::GlassTheme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Neutral,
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
        let font = GlassTheme::get(ui.ctx()).text.caption;
        let (fill, outline, text) = match self.variant {
            BadgeVariant::Neutral => (colors.field, colors.track, colors.text),
            BadgeVariant::Accent => (colors.accent, colors.accent, colors.on_accent),
            BadgeVariant::Destructive => (colors.destructive, colors.destructive, colors.on_accent),
            BadgeVariant::Outline => (Color32::TRANSPARENT, colors.muted, colors.text),
        };
        let galley = WidgetText::from(egui::RichText::new(&self.text).size(font).color(text))
            .into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                egui::FontId::proportional(font),
            );
        let size = vec2((galley.size().x + 18.0).max(22.0), 22.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), &self.text));
        ui.painter().rect(
            rect,
            rect.height() / 2.0,
            fill,
            Stroke::new(1.0, outline),
            StrokeKind::Inside,
        );
        let position = rect.center() - galley.size() / 2.0;
        ui.painter().galley(position, galley, Color32::PLACEHOLDER);
        response
    }
}
