use egui::{InnerResponse, RichText, Ui, WidgetText};

use crate::{Glass, GlassTheme, Material, parts::Plate};

/// A panel for content, with an optional title and description. It's frosted rather than liquid
/// glass, which is best kept for controls and navigation.
#[derive(Default)]
#[must_use = "call show"]
pub struct Card {
    title: Option<String>,
    description: Option<WidgetText>,
    material: Option<Material>,
    width: Option<f32>,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<WidgetText>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// `GlassMaterials::panel` makes it liquid glass, for a panel that floats over the page.
    pub fn material(mut self, material: Material) -> Self {
        self.material = Some(material);
        self
    }

    /// Width of the content. By default the card is as wide as what's in it.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let theme = GlassTheme::get(ui.ctx());
        let colors = GlassTheme::colors(ui);
        let body = |ui: &mut Ui| {
            ui.vertical(|ui| {
                if let Some(width) = self.width {
                    ui.set_width(width);
                }
                let header = self.title.is_some() || self.description.is_some();
                if let Some(title) = self.title {
                    ui.label(
                        RichText::new(title)
                            .size(theme.text.headline)
                            .strong()
                            .color(colors.text),
                    );
                }
                if let Some(description) = self.description {
                    ui.label(description.color(colors.muted));
                }
                if header {
                    ui.add_space(8.0);
                }
                content(ui)
            })
            .inner
        };
        match self.material {
            Some(material) => Glass::new(material)
                .radius(theme.radius.card)
                .inner_margin(theme.padding)
                .show(ui, body),
            None => Plate::group(ui).inner_margin(theme.padding).show(ui, body),
        }
    }
}
